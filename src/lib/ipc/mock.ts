import { executableKey, titleKey } from "../identity";
import type {
  AppInfo,
  Candidate,
  CandidateEdit,
  InstallationEdit,
  LibrarySnapshot,
  SteamIdentityRequest,
  SteamIdentityValidation,
} from "../../types/library";
import type {
  ArtworkAsset,
  ArtworkCategory,
  ArtworkGame,
  ArtworkKeyStatus,
  ArtworkPreferences,
  CandidateArtwork,
  OfficialArtworkOutcome,
  OfficialArtworkSource,
} from "../../types/artwork";
import { artworkCategoryLabels } from "../../types/artwork";
import type {
  DiscoverySnapshot,
  ScanJob,
  ScanProgress,
  ScanRoot,
} from "../../types/discovery";
import type {
  CompatibilityTool,
  ImportBackupList,
  ImportBackupSummary,
  LiveArtworkResult,
  LiveShortcut,
  LiveShortcutList,
  LiveShortcutUpdate,
  LiveShortcutWriteResult,
  OfflineImportOutcome,
  OfflineImportPlan,
  PlannedShortcut,
  ShortcutDraft,
  SkipReason,
  SteamCatalogStatus,
  SteamCapabilities,
  SteamLifecycleOutcome,
  SteamLiveStatus,
  SteamOverview,
  SteamResolution,
  SteamTargetSelection,
} from "../../types/steam";
import type { DeckLinkApi } from "./contract";
import {
  mockArtworkAssets,
  mockArtworkGames,
  mockOfficialArtwork,
} from "./mockArtwork";
import { mockLibrary } from "./mockLibrary";
import { mockCompatibilityTools, mockSteamOverview } from "./mockSteam";

const MOCK_LATENCY_MS = 220;
const MOCK_SCAN_DURATION_MS = 900;

const initialRoots: ScanRoot[] = [
  { id: "/home/deck/Games", path: "/home/deck/Games" },
];

const emptyProgress: ScanProgress = {
  directoriesVisited: 0,
  entriesVisited: 0,
  filesInspected: 0,
  candidatesFound: 0,
  elapsedMs: 0,
};

type MockScan = {
  jobId: string;
  startedAt: number;
  cancelRequested: boolean;
  rootIds: string[];
};

function delay(ms: number): Promise<void> {
  return new Promise((resolve) => {
    window.setTimeout(resolve, ms);
  });
}

function snapshotFor(
  rootIds: string[],
  cancelled: boolean,
  candidates: Candidate[],
): DiscoverySnapshot {
  return {
    scannedAt: new Date().toISOString(),
    rootIds,
    candidates,
    warnings: [
      "Preview discovery data: no local folders or executables were read.",
    ],
    truncated: false,
    cancelled,
    stats: {
      directoriesVisited: 8,
      entriesVisited: 42,
      filesInspected: 18,
      candidatesFound: candidates.length,
      elapsedMs: MOCK_SCAN_DURATION_MS,
    },
  };
}

function kindForPath(path: string): Candidate["kind"] {
  return path.toLocaleLowerCase().endsWith(".exe")
    ? "windows-pe"
    : "linux-elf";
}

function existingDuplicateReason(
  existing: readonly LiveShortcut[],
  planned: PlannedShortcut,
): SkipReason | null {
  const executable = executableKey(planned.executable);
  if (
    existing.some(
      (shortcut) => executableKey(shortcut.executable) === executable,
    )
  ) {
    return "already_in_steam";
  }
  if (
    existing.some(
      (shortcut) => titleKey(shortcut.appName) === titleKey(planned.name),
    )
  ) {
    return "name_conflict";
  }
  if (existing.some((shortcut) => shortcut.appId === planned.appId)) {
    return "app_id_collision";
  }
  return null;
}

function planDuplicateReason(
  planned: readonly PlannedShortcut[],
  candidate: PlannedShortcut,
): SkipReason | null {
  return planned.some(
    (value) =>
      executableKey(value.storedExecutable) ===
        executableKey(candidate.storedExecutable) ||
      titleKey(value.name) === titleKey(candidate.name) ||
      value.appId === candidate.appId,
  )
    ? "duplicate_in_plan"
    : null;
}

function manualCandidate(path: string): Candidate {
  const name = path.split(/[\\/]/).pop() ?? "Manual game";
  const stem = name.replace(/\.[^.]+$/, "");
  const separator = Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\"));
  return {
    id: path,
    rootId: "manual",
    title: stem.length > 0 ? stem : name,
    executable: path,
    workingDirectory: separator > 0 ? path.slice(0, separator) : "/",
    kind: kindForPath(path),
    reasons: ["Manually selected executable"],
    status: "discovered",
    launchOptions: "",
    compatibilityTool: null,
    manual: true,
  };
}

const liveCapabilities: SteamCapabilities = {
  listShortcuts: true,
  addShortcut: true,
  updateShortcut: true,
  removeShortcut: true,
  listCompatibilityTools: true,
  readCompatibilitySettings: true,
  setCompatibilityTool: true,
  resetCompatibilityTool: true,
  setArtwork: true,
  removeArtwork: true,
};

const previewLiveStatus: SteamLiveStatus = {
  mode: "live",
  steamRunning: true,

  endpoint: "http://127.0.0.1:8080",
  targetTitle: "Steam",
  capabilities: liveCapabilities,
  warnings: [],
  message: "Steam live integration is ready.",
};

export type MockApiOptions = {
  /** Override every simulated delay. Tests pass `0`; preview keeps the default. */
  latencyMs?: number;
};

export function createMockApi(options: MockApiOptions = {}): DeckLinkApi {
  const wait = (ms: number) => delay(options.latencyMs ?? ms);
  let roots = structuredClone(initialRoots);
  let library = structuredClone(mockLibrary);
  let selectedSteamTarget = structuredClone(mockSteamOverview.selected);
  let scan: MockScan | null = null;
  let sequence = 1;
  let artworkKeyConfigured = false;
  let artworkSelections: CandidateArtwork[] = [];
  let artworkPreferences: ArtworkPreferences = { officialSource: "steam" };
  let liveShortcuts: LiveShortcut[] = [];
  let nextLiveAppId = 3_000_000_001;
  const importBackups: ImportBackupSummary[] = [];
  const confirmedSteamMatches = new Map<string, number>();
  const catalogStatus: SteamCatalogStatus = {
    ready: true,
    count: 250_000,
    hash: "preview",
    checkedAt: new Date().toISOString(),
    refreshing: false,
    phase: "ready",
    downloadedBytes: 1_600_000,
    totalBytes: 1_600_000,
    lastError: null,
  };

  function scanJob(cancelled: boolean): ScanJob {
    const elapsed = scan ? Date.now() - scan.startedAt : 0;
    const finished = cancelled || elapsed >= MOCK_SCAN_DURATION_MS;
    const ratio = Math.min(1, elapsed / MOCK_SCAN_DURATION_MS);
    const snapshot = finished
      ? snapshotFor(scan?.rootIds ?? [], cancelled, structuredClone(library.candidates))
      : null;

    return {
      jobId: scan?.jobId ?? "mock-scan",
      state: finished ? (cancelled ? "cancelled" : "completed") : "running",
      progress: {
        directoriesVisited: Math.round(8 * ratio),
        entriesVisited: Math.round(42 * ratio),
        filesInspected: Math.round(18 * ratio),
        candidatesFound: Math.round(mockLibrary.candidates.length * ratio),
        elapsedMs: elapsed,
      },
      snapshot,
      error: null,
    };
  }

  return {
    async getAppInfo(): Promise<AppInfo> {
      await wait(MOCK_LATENCY_MS);
      return {
        name: "DeckLink",
        version: "0.1.0",
        steamWritesEnabled: true,
      };
    },

    async listLibrary(): Promise<LibrarySnapshot> {
      await wait(MOCK_LATENCY_MS);
      return structuredClone(library);
    },

    async listSteamTargets(): Promise<SteamOverview> {
      await wait(MOCK_LATENCY_MS);
      return {
        ...structuredClone(mockSteamOverview),
        selected: structuredClone(selectedSteamTarget),
      };
    },

    async setSteamTarget(
      target: Pick<SteamTargetSelection, "installationId" | "accountId">,
    ): Promise<SteamOverview> {
      await wait(MOCK_LATENCY_MS);
      const installation = mockSteamOverview.installations.find(
        (value) => value.id === target.installationId,
      );
      const account = installation?.accounts.find(
        (value) => value.id === target.accountId,
      );
      if (!installation || !account) {
        throw new Error("The selected Steam target is no longer available.");
      }
      if (account.readError) {
        throw new Error(account.readError);
      }
      selectedSteamTarget = {
        installationId: installation.id,
        accountId: account.id,
        label: account.label,
      };
      library = {
        ...library,
        target: {
          ...library.target,
          installationId: installation.id,
          accountId: account.id,
          label: account.label,
          confirmed: true,
        },
      };
      return {
        ...structuredClone(mockSteamOverview),
        selected: structuredClone(selectedSteamTarget),
      };
    },

    async getSteamLiveStatus(): Promise<SteamLiveStatus> {
      await wait(60);
      return structuredClone(previewLiveStatus);
    },

    async closeSteam(confirm: boolean): Promise<SteamLifecycleOutcome> {
      await wait(MOCK_LATENCY_MS);
      if (!confirm) {
        throw {
          code: "steam_close_confirmation",
          message: "Closing Steam requires explicit confirmation.",
          retryable: false,
        };
      }
      return { wasRunning: previewLiveStatus.steamRunning };
    },

    async launchSteam(confirm: boolean): Promise<void> {
      await wait(MOCK_LATENCY_MS);
      if (!confirm) {
        throw {
          code: "steam_launch_confirmation",
          message: "Starting Steam requires explicit confirmation.",
          retryable: false,
        };
      }
    },

    async listLiveShortcuts(): Promise<LiveShortcutList> {
      await wait(60);
      return {
        endpoint: previewLiveStatus.endpoint ?? "",
        targetTitle: previewLiveStatus.targetTitle ?? "",
        shortcuts: structuredClone(liveShortcuts),
        warnings: [],
      };
    },

    async createLiveShortcut(
      draft: ShortcutDraft,
      confirm: boolean,
    ): Promise<LiveShortcutWriteResult> {
      await wait(MOCK_LATENCY_MS);
      if (!confirm) {
        throw {
          code: "steam_shortcut_confirmation",
          message: "Creating a Steam shortcut requires explicit confirmation.",
          retryable: false,
        };
      }
      const duplicate = liveShortcuts.find(
        (shortcut) =>
          titleKey(shortcut.appName) === titleKey(draft.name) &&
          executableKey(shortcut.executable) ===
            executableKey(draft.executable),
      );
      if (duplicate) {
        throw {
          code: "steam_shortcut_duplicate",
          message:
            "That executable is already in Steam with the same display name.",
          retryable: false,
        };
      }

      const appId = nextLiveAppId++;
      const shortcut: LiveShortcut = {
        appId,
        appName: draft.name.trim(),
        executable: draft.executable.trim(),
        storedExecutable: `"${draft.executable.trim()}"`,
        startDir: draft.startDir.trim(),
        launchOptions: draft.launchOptions.trim(),
        shortcutPath: "",
      };
      liveShortcuts = [...liveShortcuts, shortcut];
      library = {
        ...library,
        candidates: library.candidates.map((candidate) =>
          executableKey(candidate.executable) ===
          executableKey(shortcut.executable)
            ? { ...candidate, status: "in-steam" as const }
            : candidate,
        ),
      };
      return {
        appId,
        verified: true,
        shortcut: structuredClone(shortcut),
        warnings: [],
      };
    },

    async updateLiveShortcut(
      update: LiveShortcutUpdate,
      confirm: boolean,
    ): Promise<LiveShortcutWriteResult> {
      await wait(MOCK_LATENCY_MS);
      if (!confirm) {
        throw {
          code: "steam_shortcut_confirmation",
          message: "Updating a Steam shortcut requires explicit confirmation.",
          retryable: false,
        };
      }
      const current = liveShortcuts.find(
        (shortcut) => shortcut.appId === update.appId,
      );
      if (!current) {
        throw {
          code: "steam_shortcut_missing",
          message: "The Steam shortcut is no longer available.",
          retryable: false,
        };
      }
      if (current.appName !== update.expectedName) {
        throw {
          code: "steam_shortcut_changed",
          message:
            "That shortcut changed since it was loaded. Refresh the list before updating it.",
          retryable: false,
        };
      }
      const duplicate = liveShortcuts.find(
        (shortcut) =>
          shortcut.appId !== update.appId &&
          titleKey(shortcut.appName) === titleKey(update.name) &&
          executableKey(shortcut.executable) ===
            executableKey(update.executable),
      );
      if (duplicate) {
        throw {
          code: "steam_shortcut_duplicate",
          message:
            "That executable is already in Steam with the same display name.",
          retryable: false,
        };
      }

      const shortcut: LiveShortcut = {
        ...current,
        appName: update.name.trim(),
        executable: update.executable.trim(),
        storedExecutable: `"${update.executable.trim()}"`,
        startDir: update.startDir.trim(),
        launchOptions: update.launchOptions.trim(),
      };
      liveShortcuts = liveShortcuts.map((value) =>
        value.appId === update.appId ? shortcut : value,
      );
      return {
        appId: shortcut.appId,
        verified: true,
        shortcut: structuredClone(shortcut),
        warnings: [],
      };
    },

    async applyLiveArtwork(
      candidateId: string,
      appId: number,
      confirm: boolean,
    ): Promise<LiveArtworkResult> {
      await wait(MOCK_LATENCY_MS);
      if (!confirm) {
        throw {
          code: "steam_artwork_confirmation",
          message: "Applying Steam artwork requires explicit confirmation.",
          retryable: false,
        };
      }
      const artwork = artworkSelections.find(
        (value) => value.candidateId === candidateId,
      );
      if (!artwork || artwork.choices.length === 0) {
        throw {
          code: "steam_artwork_missing",
          message: "No artwork is selected for this game.",
          retryable: false,
        };
      }
      return {
        appId,
        applied: artwork.choices.map(
          (choice) => artworkCategoryLabels[choice.category],
        ),
        failed: [],
        verified: true,
        warnings: [],
      };
    },

    async planOfflineImport(
      drafts: ShortcutDraft[],
    ): Promise<OfflineImportPlan> {
      await wait(60);
      const shortcuts: OfflineImportPlan["shortcuts"] = [];
      const updates: OfflineImportPlan["updates"] = [];
      const skipped: OfflineImportPlan["skipped"] = [];
      for (const [index, draft] of drafts.entries()) {
        const executable = draft.executable.trim();
        const name = draft.name.trim();
        const planned: PlannedShortcut = {
          name,
          executable,
          startDir: draft.startDir.trim(),
          launchOptions: draft.launchOptions.trim(),
          storedExecutable: `"${executable}"`,
          appId: nextLiveAppId + index,
          candidateId: draft.candidateId ?? "",
        };
        const existingIndex = liveShortcuts.findIndex(
          (shortcut) =>
            executableKey(shortcut.executable) === executableKey(executable),
        );
        if (existingIndex >= 0) {
          const existing = liveShortcuts[existingIndex];
          if (!existing) {
            continue;
          }
          if (
            liveShortcuts.some(
              (shortcut, shortcutIndex) =>
                shortcutIndex !== existingIndex &&
                titleKey(shortcut.appName) === titleKey(name),
            )
          ) {
            skipped.push({ name, executable, reason: "name_conflict" });
            continue;
          }
          const needsUpdate =
            draft.updateExisting === true ||
            existing.appName.trim() !== name ||
            executableKey(existing.executable) !==
              executableKey(planned.executable) ||
            existing.startDir.trim().replace(/[\\/]+$/, "") !==
              planned.startDir.replace(/[\\/]+$/, "") ||
            existing.launchOptions.trim() !== planned.launchOptions;
          if (!needsUpdate) {
            skipped.push({ name, executable, reason: "already_in_steam" });
            continue;
          }
          if (
            updates.some(
              (update) =>
                update.appId === existing.appId ||
                titleKey(update.name) === titleKey(name),
            )
          ) {
            skipped.push({ name, executable, reason: "duplicate_in_plan" });
            continue;
          }
          updates.push({
            order: String(existingIndex),
            appId: existing.appId,
            expectedName: existing.appName,
            name,
            executable,
            startDir: planned.startDir,
            launchOptions: planned.launchOptions,
            storedExecutable: planned.storedExecutable,
            candidateId: draft.candidateId ?? "",
          });
          continue;
        }
        const reason =
          existingDuplicateReason(liveShortcuts, planned) ??
          planDuplicateReason(shortcuts, planned);
        if (reason) {
          skipped.push({ name, executable, reason });
          continue;
        }
        shortcuts.push(planned);
      }
      return {
        targetPath: "/preview/steam/userdata/1/config/shortcuts.vdf",
        expectedFingerprint: "preview",
        shortcuts,
        updates,
        skipped,
        warnings: [],
      };
    },

    async applyOfflineImport(
      plan: OfflineImportPlan,
      confirm: boolean,
    ): Promise<OfflineImportOutcome> {
      await wait(MOCK_LATENCY_MS);
      if (!confirm) {
        throw {
          code: "offline_import_confirmation",
          message: "Offline import requires explicit confirmation.",
          retryable: false,
        };
      }
      const added: OfflineImportOutcome["added"] = [];
      const updated: OfflineImportOutcome["updated"] = [];
      const artworkOutcomes: OfflineImportOutcome["artwork"] = [];
      const skipped: OfflineImportOutcome["skipped"] = [...plan.skipped];
      const existingShortcuts = [...liveShortcuts];
      for (const update of plan.updates) {
        const current = liveShortcuts.find(
          (shortcut) => shortcut.appId === update.appId,
        );
        if (!current || current.appName !== update.expectedName) {
          continue;
        }
        liveShortcuts = liveShortcuts.map((shortcut) =>
          shortcut.appId === update.appId
            ? {
                ...shortcut,
                appName: update.name,
                executable: update.executable,
                storedExecutable: update.storedExecutable,
                startDir: update.startDir,
                launchOptions: update.launchOptions,
              }
            : shortcut,
        );
        updated.push(update);
        const artwork = artworkSelections.find(
          (value) => value.candidateId === update.candidateId,
        );
        if (artwork && artwork.choices.length > 0) {
          artworkOutcomes.push({
            appId: update.appId,
            applied: artwork.choices.map(
              (choice) => artworkCategoryLabels[choice.category],
            ),
            failed: [],
            verified: true,
            warnings: [],
          });
        }
      }
      for (const planned of plan.shortcuts) {
        const reason =
          existingDuplicateReason(existingShortcuts, planned) ??
          planDuplicateReason(added, planned);
        if (reason) {
          skipped.push({
            name: planned.name,
            executable: planned.executable,
            reason,
          });
          continue;
        }
        const appId = nextLiveAppId++;
        liveShortcuts = [
          ...liveShortcuts,
          {
            appId,
            appName: planned.name,
            executable: planned.executable,
            storedExecutable: planned.storedExecutable,
            startDir: planned.startDir,
            launchOptions: planned.launchOptions,
            shortcutPath: "",
          },
        ];
        added.push({ ...planned, appId });
        const artwork = artworkSelections.find(
          (value) => value.candidateId === planned.candidateId,
        );
        if (artwork && artwork.choices.length > 0) {
          artworkOutcomes.push({
            appId,
            applied: artwork.choices.map(
              (choice) => artworkCategoryLabels[choice.category],
            ),
            failed: [],
            verified: true,
            warnings: [],
          });
        }
        library = {
          ...library,
          candidates: library.candidates.map((candidate) =>
            executableKey(candidate.executable) ===
            executableKey(planned.executable)
              ? { ...candidate, status: "in-steam" as const }
              : candidate,
          ),
        };
      }
      const backupId =
        added.length > 0 || updated.length > 0
          ? `preview-${Date.now().toString(36)}`
          : null;
      if (backupId) {
        importBackups.unshift({
          id: backupId,
          createdAtMs: Date.now(),
          targetPath: plan.targetPath,
          status: "committed",
          hasOriginal: true,
        });
      }
      return {
        backupId,
        targetPath: plan.targetPath,
        added,
        updated,
        skipped,
        warnings: plan.warnings,
        artwork: artworkOutcomes,
      };
    },

    async listImportBackups(): Promise<ImportBackupList> {
      await wait(60);
      return {
        backups: structuredClone(importBackups),
        unreadable: [],
      };
    },

    async restoreImportBackup(
      backupId: string,
      confirm: boolean,
    ): Promise<ImportBackupSummary> {
      await wait(MOCK_LATENCY_MS);
      if (!confirm) {
        throw {
          code: "offline_restore_confirmation",
          message: "Restoring a backup requires explicit confirmation.",
          retryable: false,
        };
      }
      const backup = importBackups.find((value) => value.id === backupId);
      if (!backup) {
        throw {
          code: "offline_backup_missing",
          message: "The import backup was not found.",
          retryable: false,
        };
      }
      backup.status = "restored";
      return structuredClone(backup);
    },

    async listCompatibilityTools(): Promise<CompatibilityTool[]> {
      await wait(MOCK_LATENCY_MS);
      return structuredClone(mockCompatibilityTools);
    },

    async steamCatalogStatus(): Promise<SteamCatalogStatus> {
      await wait(60);
      return structuredClone(catalogStatus);
    },

    async steamCatalogRefresh(): Promise<SteamCatalogStatus> {
      await wait(MOCK_LATENCY_MS);
      return structuredClone(catalogStatus);
    },

    async steamResolveGame(
      title: string,
      gameKey?: string,
    ): Promise<SteamResolution> {
      await wait(MOCK_LATENCY_MS);
      const confirmed = gameKey ? confirmedSteamMatches.get(gameKey) : undefined;
      if (confirmed) {
        return {
          kind: "matched",
          method: "override",
          candidate: {
            appId: confirmed,
            name: title,
            score: 1,
            reason: "Saved match",
          },
        };
      }
      const candidate = mockLibrary.candidates.find(
        (value) => titleKey(value.title) === titleKey(title),
      );
      return {
        kind: "matched",
        method: "normalized",
        candidate: {
          appId: candidate?.title === "Aster" ? 1145360 : 400,
          name: title.trim(),
          score: 1,
          reason: "Preview exact match",
        },
      };
    },

    async steamConfirmMatch(gameKey: string, appId: number): Promise<void> {
      await wait(60);
      confirmedSteamMatches.set(gameKey, appId);
    },

    async steamClearMatch(gameKey: string): Promise<void> {
      await wait(60);
      confirmedSteamMatches.delete(gameKey);
    },

    async chooseScanFolder(): Promise<string | null> {
      await wait(MOCK_LATENCY_MS);
      return "/home/deck/SDCard/Games";
    },

    async chooseExecutable(): Promise<string | null> {
      await wait(MOCK_LATENCY_MS);
      return "/home/deck/Games/Manual/Manual.exe";
    },

    async listScanRoots(): Promise<ScanRoot[]> {
      await wait(MOCK_LATENCY_MS);
      return structuredClone(roots);
    },

    async addScanRoot(path: string): Promise<ScanRoot[]> {
      await wait(MOCK_LATENCY_MS);
      if (!roots.some((root) => root.id === path)) {
        roots = [...roots, { id: path, path }];
      }
      return structuredClone(roots);
    },

    async removeScanRoot(id: string): Promise<ScanRoot[]> {
      await wait(MOCK_LATENCY_MS);
      roots = roots.filter((root) => root.id !== id);
      return structuredClone(roots);
    },

    async startScan(rootIds?: string[]): Promise<ScanJob> {
      const selected = rootIds ?? roots.map((root) => root.id);
      if (selected.length === 0) {
        throw new Error("Add and approve a folder before scanning.");
      }

      scan = {
        jobId: `mock-scan-${sequence++}`,
        startedAt: Date.now(),
        cancelRequested: false,
        rootIds: selected,
      };
      return {
        jobId: scan.jobId,
        state: "running",
        progress: { ...emptyProgress },
        snapshot: null,
        error: null,
      };
    },

    async getScanStatus(jobId: string): Promise<ScanJob> {
      await wait(40);
      if (!scan || scan.jobId !== jobId) {
        throw new Error("The scan job is no longer available.");
      }
      return scanJob(scan.cancelRequested);
    },

    async cancelScan(jobId: string): Promise<void> {
      if (scan?.jobId === jobId) {
        scan.cancelRequested = true;
      }
    },

    async addManualExecutable(path: string): Promise<LibrarySnapshot> {
      await wait(MOCK_LATENCY_MS);
      if (library.candidates.some((candidate) => candidate.id === path)) {
        throw new Error("This executable is already in the library.");
      }
      library = {
        ...library,
        candidates: [...library.candidates, manualCandidate(path)],
      };
      return structuredClone(library);
    },

    async updateCandidate(edit: CandidateEdit): Promise<LibrarySnapshot> {
      await wait(MOCK_LATENCY_MS);
      const candidate = library.candidates.find(
        (value) => value.id === edit.id,
      );
      if (!candidate) {
        throw new Error("The candidate is no longer in the library.");
      }
      library = {
        ...library,
        candidates: library.candidates.map((value) =>
          value.id === edit.id
            ? {
                ...value,
                title: edit.title.trim(),
                executable: edit.executable.trim(),
                workingDirectory: edit.workingDirectory.trim(),
                launchOptions: edit.launchOptions.trim(),
                compatibilityTool:
                  kindForPath(edit.executable.trim()) === "windows-pe" &&
                  edit.compatibilityTool.trim()
                    ? edit.compatibilityTool.trim()
                    : null,
                kind: kindForPath(edit.executable.trim()),
              }
            : value,
        ),
      };
      return structuredClone(library);
    },

    async updateInstallation(edit: InstallationEdit): Promise<LibrarySnapshot> {
      await wait(MOCK_LATENCY_MS);
      const installation = library.installations.find(
        (value) => value.id === edit.id,
      );
      if (!installation) {
        throw new Error("The installation is no longer in the library.");
      }
      const preferredId = edit.preferredTarget?.id ?? null;
      // Candidates are the source of truth for membership (`installationId`)
      // and recommendation (`recommended`). The installation summary below is
      // derived from them so both views stay consistent in the preview.
      const candidates = library.candidates.map((candidate) => {
        if (candidate.installationId !== edit.id) {
          return candidate;
        }
        if (candidate.id === preferredId) {
          return {
            ...candidate,
            recommended: true,
            auxiliary: false,
            ignored: false,
          };
        }
        if (edit.ignoredTargetIds.includes(candidate.id)) {
          return {
            ...candidate,
            recommended: false,
            auxiliary: true,
            ignored: true,
          };
        }
        if (edit.alternativeTargetIds.includes(candidate.id)) {
          return {
            ...candidate,
            recommended: false,
            auxiliary: false,
            ignored: false,
          };
        }
        if (preferredId !== null) {
          return {
            ...candidate,
            recommended: false,
          };
        }
        return candidate;
      });
      const targets = candidates
        .filter((candidate) => candidate.installationId === edit.id)
        .map((candidate) => candidate.id);
      const recommendedTarget =
        candidates.find(
          (candidate) =>
            candidate.installationId === edit.id && candidate.recommended,
        )?.id ?? null;
      library = {
        ...library,
        installations: library.installations.map((value) =>
          value.id === edit.id
            ? {
                ...value,
                title: edit.title?.trim() || value.title,
                recommendedTarget,
                targets,
                identity: {
                  ...value.identity,
                  appId: edit.appId,
                  appIdSource: edit.appId ? "user-confirmed" : null,
                  sgdbGameId: edit.sgdbGameId,
                  sgdbName: edit.sgdbName,
                  confidence: edit.appId ? "high" : value.identity.confidence,
                },
                identityConfidence: edit.appId
                  ? "high"
                  : value.identityConfidence,
                provisional: !edit.confirmed,
              }
            : value,
        ),
        candidates,
      };
      return structuredClone(library);
    },

    async validateSteamIdentities(
      requests: SteamIdentityRequest[],
    ): Promise<SteamIdentityValidation[]> {
      await wait(MOCK_LATENCY_MS);
      return requests.map((request) => ({
        installationId: request.installationId,
        appId: request.appId,
        validated: true,
        name: "Preview PICS product",
        appType: "Game",
        launchOptions: request.targets.map((target, index) => ({
          key: String(index),
          executable: target.relativePath.split("/").pop() ?? null,
          arguments: null,
          description: index === 0 ? "Play" : null,
          optionType: index === 0 ? "default" : null,
          default: index === 0,
          matchedTargetId: target.id,
          matchedRelativePath: target.relativePath,
        })),
        evidence: [
          "Preview PICS validation: no network request was made.",
          "PICS launch executable matched a local target.",
        ],
      }));
    },

    async removeManualCandidate(id: string): Promise<LibrarySnapshot> {
      await wait(MOCK_LATENCY_MS);
      const candidate = library.candidates.find((value) => value.id === id);
      if (!candidate?.manual) {
        throw new Error("This candidate was not selected manually.");
      }
      library = {
        ...library,
        candidates: library.candidates.filter((value) => value.id !== id),
      };
      artworkSelections = artworkSelections.filter(
        (value) => value.candidateId !== id,
      );
      return structuredClone(library);
    },

    async getArtworkPreferences(): Promise<ArtworkPreferences> {
      await wait(60);
      return structuredClone(artworkPreferences);
    },

    async setOfficialArtworkSource(
      source: OfficialArtworkSource,
    ): Promise<ArtworkPreferences> {
      await wait(MOCK_LATENCY_MS);
      artworkPreferences = { officialSource: source };
      return structuredClone(artworkPreferences);
    },

    async getArtworkKeyStatus(): Promise<ArtworkKeyStatus> {
      await wait(MOCK_LATENCY_MS);
      return { configured: artworkKeyConfigured, storage: "session" };
    },

    async setArtworkKey(key: string): Promise<ArtworkKeyStatus> {
      await wait(MOCK_LATENCY_MS);
      if (key.trim().length < 16) {
        throw new Error("Enter a longer SteamGridDB API key.");
      }
      artworkKeyConfigured = true;
      return { configured: true, storage: "session" };
    },

    async clearArtworkKey(): Promise<ArtworkKeyStatus> {
      await wait(MOCK_LATENCY_MS);
      artworkKeyConfigured = false;
      return { configured: false, storage: "session" };
    },

    async testArtworkKey(): Promise<void> {
      await wait(MOCK_LATENCY_MS);
      if (!artworkKeyConfigured) {
        throw new Error("Add a SteamGridDB API key in Settings first.");
      }
    },

    async searchArtworkGames(query: string): Promise<ArtworkGame[]> {
      await wait(MOCK_LATENCY_MS);
      if (!artworkKeyConfigured) {
        throw new Error("Add a SteamGridDB API key in Settings first.");
      }
      const term = query.trim().toLocaleLowerCase();
      if (term.length < 2) {
        return [];
      }
      return structuredClone(
        mockArtworkGames.filter((game) =>
          game.name.toLocaleLowerCase().includes(term),
        ),
      );
    },

    async listArtwork(
      gameId: number,
      category: ArtworkCategory,
    ): Promise<ArtworkAsset[]> {
      await wait(MOCK_LATENCY_MS);
      if (!artworkKeyConfigured) {
        throw new Error("Add a SteamGridDB API key in Settings first.");
      }
      return structuredClone(mockArtworkAssets(gameId, category));
    },

    async applyOfficialArtwork(
      candidateId: string,
      title: string,
      reviewMatch?: boolean,
      useSteam?: boolean,
    ): Promise<OfficialArtworkOutcome> {
      await wait(MOCK_LATENCY_MS);
      if (!library.candidates.some((value) => value.id === candidateId)) {
        throw new Error("The candidate is no longer in the library.");
      }
      if (reviewMatch && (useSteam || artworkPreferences.officialSource === "steam")) {
        const { game } = mockOfficialArtwork(candidateId, title.trim());
        return { kind: "needsMatch", candidates: [{ appId: game.id, name: game.name, score: 1, reason: "Preview match" }] };
      }
      const confirmedAppId = confirmedSteamMatches.get(candidateId);
      const artwork = mockOfficialArtwork(
        candidateId,
        title.trim(),
        confirmedAppId,
      );
      artworkSelections = [
        ...artworkSelections.filter(
          (value) => value.candidateId !== candidateId,
        ),
        artwork,
      ].sort((left, right) => left.candidateId.localeCompare(right.candidateId));
      return { kind: "applied", artworks: structuredClone(artworkSelections) };
    },

    async listCandidateArtwork(): Promise<CandidateArtwork[]> {
      await wait(MOCK_LATENCY_MS);
      return structuredClone(artworkSelections);
    },

    async saveCandidateArtwork(
      artwork: CandidateArtwork,
    ): Promise<CandidateArtwork[]> {
      await wait(MOCK_LATENCY_MS);
      if (!library.candidates.some((value) => value.id === artwork.candidateId)) {
        throw new Error("The candidate is no longer in the library.");
      }
      artworkSelections = [
        ...artworkSelections.filter(
          (value) => value.candidateId !== artwork.candidateId,
        ),
        structuredClone(artwork),
      ].sort((left, right) => left.candidateId.localeCompare(right.candidateId));
      return structuredClone(artworkSelections);
    },

    async clearCandidateArtwork(
      candidateId: string,
    ): Promise<CandidateArtwork[]> {
      await wait(MOCK_LATENCY_MS);
      artworkSelections = artworkSelections.filter(
        (value) => value.candidateId !== candidateId,
      );
      return structuredClone(artworkSelections);
    },
  };
}
