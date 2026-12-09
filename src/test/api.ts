import type { DeckLinkApi } from "../lib/ipc/contract";
import { mockLibrary } from "../lib/ipc/mockLibrary";
import { mockCompatibilityTools, mockSteamOverview } from "../lib/ipc/mockSteam";
import type { ScanJob, ScanRoot } from "../types/discovery";
import type { CandidateEdit, LibrarySnapshot } from "../types/library";
import type {
  LiveArtworkResult,
  LiveShortcutDraft,
  LiveShortcutList,
  LiveShortcutWriteResult,
  OfflineImportOutcome,
  OfflineImportPlan,
  OfflineShortcutDraft,
  SteamLiveStatus,
} from "../types/steam";

const testRoots: ScanRoot[] = [
  { id: "/home/deck/Games", path: "/home/deck/Games" },
];

const completedScan: ScanJob = {
  jobId: "test-scan",
  state: "completed",
  progress: {
    directoriesVisited: 2,
    entriesVisited: 5,
    filesInspected: 3,
    candidatesFound: mockLibrary.candidates.length,
    elapsedMs: 12,
  },
  snapshot: {
    scannedAt: mockLibrary.scannedAt ?? new Date().toISOString(),
    rootIds: testRoots.map((root) => root.id),
    candidates: mockLibrary.candidates,
    warnings: mockLibrary.warnings,
    truncated: false,
    cancelled: false,
    stats: {
      directoriesVisited: 2,
      entriesVisited: 5,
      filesInspected: 3,
      candidatesFound: mockLibrary.candidates.length,
      elapsedMs: 12,
    },
  },
  error: null,
};

const liveStatus: SteamLiveStatus = {
  mode: "live",
  steamRunning: true,
  debuggingEnabled: true,
  endpoint: "http://127.0.0.1:8080",
  targetTitle: "SharedJSContext",
  capabilities: {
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
  },
  warnings: [],
  message: "Steam live integration is ready.",
};

const liveShortcuts: LiveShortcutList = {
  endpoint: "http://127.0.0.1:8080",
  targetTitle: "SharedJSContext",
  shortcuts: [],
  warnings: [],
};

function importedShortcut(
  draft: LiveShortcutDraft,
  appId = 3_000_000_001,
): LiveShortcutWriteResult {
  return {
    appId,
    verified: true,
    shortcut: {
      appId,
      appName: draft.name,
      executable: draft.executable,
      storedExecutable: `"${draft.executable}"`,
      startDir: draft.startDir,
      launchOptions: draft.launchOptions,
      shortcutPath: "",
    },
    warnings: [],
  };
}

function offlinePlan(drafts: OfflineShortcutDraft[]): OfflineImportPlan {
  return {
    targetPath: "/home/deck/.local/share/Steam/userdata/1/config/shortcuts.vdf",
    expectedFingerprint: "test",
    shortcuts: drafts.map((draft, index) => ({
      name: draft.name,
      executable: draft.executable,
      startDir: draft.startDir,
      launchOptions: draft.launchOptions,
      storedExecutable: `"${draft.executable}"`,
      appId: 3_000_000_001 + index,
    })),
    skipped: [],
    warnings: [],
  };
}

function libraryWithEditedCandidate(edit: CandidateEdit): LibrarySnapshot {
  return {
    ...mockLibrary,
    candidates: mockLibrary.candidates.map((candidate) =>
      candidate.id === edit.id
        ? {
            ...candidate,
            title: edit.title,
            executable: edit.executable,
            workingDirectory: edit.workingDirectory,
            launchOptions: edit.launchOptions,
            compatibilityTool:
              edit.compatibilityTool.trim().length > 0
                ? edit.compatibilityTool
                : null,
          }
        : candidate,
    ),
  };
}

function requireConfirm(confirm: boolean, action: string): void {
  if (!confirm) {
    throw new Error(`${action} requires explicit confirmation.`);
  }
}

export function createTestApi(
  overrides: Partial<DeckLinkApi> = {},
): DeckLinkApi {
  const api: DeckLinkApi = {
    getAppInfo: async () => ({
      name: "DeckLink",
      version: "0.1.0",
      steamWritesEnabled: true,
    }),
    listLibrary: async () => mockLibrary,
    listSteamTargets: async () => mockSteamOverview,
    setSteamTarget: async (target) => ({
      ...mockSteamOverview,
      selected: {
        ...target,
        label:
          mockSteamOverview.installations
            .flatMap((installation) => installation.accounts)
            .find((account) => account.id === target.accountId)?.label ??
          "Selected account",
      },
    }),
    getSteamLiveStatus: async () => liveStatus,
    listLiveShortcuts: async () => liveShortcuts,
    createLiveShortcut: async (draft, confirm) => {
      requireConfirm(confirm, "Creating a Steam shortcut");
      return importedShortcut(draft);
    },
    applyLiveArtwork: async (
      _candidateId,
      appId,
      confirm,
    ): Promise<LiveArtworkResult> => {
      requireConfirm(confirm, "Applying Steam artwork");
      return {
        appId,
        applied: [],
        failed: [],
        verified: true,
        warnings: [],
      };
    },
    planOfflineImport: async (drafts) => offlinePlan(drafts),
    applyOfflineImport: async (
      plan,
      confirm,
    ): Promise<OfflineImportOutcome> => {
      requireConfirm(confirm, "Offline import");
      return {
        backupId: plan.shortcuts.length > 0 ? "test-backup" : null,
        targetPath: plan.targetPath,
        added: plan.shortcuts,
        skipped: plan.skipped,
        warnings: plan.warnings,
      };
    },
    listImportBackups: async () => [],
    restoreImportBackup: async (backupId, confirm) => {
      requireConfirm(confirm, "Restoring an import backup");
      return {
        id: backupId,
        createdAtMs: Date.now(),
        targetPath: "/home/deck/.local/share/Steam/userdata/1/config/shortcuts.vdf",
        status: "restored",
        hasOriginal: true,
      };
    },
    listCompatibilityTools: async () => mockCompatibilityTools,
    steamCatalogStatus: async () => ({
      ready: true,
      count: 250_000,
      hash: "test",
      checkedAt: new Date().toISOString(),
      refreshing: false,
      phase: "ready",
      downloadedBytes: 1_600_000,
      totalBytes: 1_600_000,
      lastError: null,
    }),
    steamCatalogRefresh: async () => ({
      ready: true,
      count: 250_000,
      hash: "test",
      checkedAt: new Date().toISOString(),
      refreshing: false,
      phase: "ready",
      downloadedBytes: 1_600_000,
      totalBytes: 1_600_000,
      lastError: null,
    }),
    steamResolveGame: async (title) => ({
      kind: "matched",
      method: "normalized",
      candidate: {
        appId: 1145360,
        name: title,
        score: 1,
        reason: "Test match",
      },
    }),
    steamConfirmMatch: async () => {},
    steamClearMatch: async () => {},
    chooseScanFolder: async () => "/home/deck/Games",
    chooseExecutable: async () => "/home/deck/Games/Manual/Manual.exe",
    listScanRoots: async () => testRoots,
    addScanRoot: async (path) => [{ id: path, path }],
    removeScanRoot: async () => [],
    startScan: async () => completedScan,
    getScanStatus: async () => completedScan,
    cancelScan: async () => {},
    addManualExecutable: async () => mockLibrary,
    updateCandidate: async (edit) => libraryWithEditedCandidate(edit),
    updateInstallation: async () => mockLibrary,
    validateSteamIdentities: async (requests) =>
      requests.map((request) => ({
        installationId: request.installationId,
        appId: request.appId,
        validated: true,
        name: "Test PICS product",
        appType: "Game",
        launchOptions: [],
        evidence: ["Test validation"],
      })),
    removeManualCandidate: async () => mockLibrary,
    getArtworkPreferences: async () => ({ officialSource: "steam" }),
    setOfficialArtworkSource: async (source) => ({ officialSource: source }),
    getArtworkKeyStatus: async () => ({
      configured: false,
      storage: "session",
    }),
    setArtworkKey: async () => ({ configured: true, storage: "session" }),
    clearArtworkKey: async () => ({ configured: false, storage: "session" }),
    testArtworkKey: async () => {},
    searchArtworkGames: async () => [],
    listArtwork: async () => [],
    applyOfficialArtwork: async () => ({ kind: "applied", artworks: [] }),
    listCandidateArtwork: async () => [],
    saveCandidateArtwork: async (artwork) => [artwork],
    clearCandidateArtwork: async () => [],
  };

  return { ...api, ...overrides };
}
