import { invoke, isTauri } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import type {
  AppInfo,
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
import type { ScanJob, ScanRoot } from "../../types/discovery";
import type {
  CompatibilityTool,
  ImportBackupList,
  ImportBackupSummary,
  LiveArtworkResult,
  LiveShortcutList,
  LiveShortcutUpdate,
  LiveShortcutWriteResult,
  OfflineImportOutcome,
  OfflineImportPlan,
  ShortcutDraft,
  SteamCatalogStatus,
  SteamLifecycleOutcome,
  SteamLiveStatus,
  SteamOverview,
  SteamResolution,
  SteamTargetSelection,
} from "../../types/steam";
import type { DeckLinkApi } from "./contract";
import { normalizeLibrarySnapshot, type LibrarySnapshotWire } from "./normalize";

let previewApi: Promise<DeckLinkApi> | undefined;

/**
 * Load the browser preview only when it is actually used, so the desktop
 * bundle does not evaluate or include preview fixtures in its entry chunk.
 */
function preview(): Promise<DeckLinkApi> {
  previewApi ??= import("./mock").then((module) => module.createMockApi());
  return previewApi;
}

/**
 * Read-only desktop bridge. The browser preview uses mock data; the desktop
 * shell validates folders and discovers executables in Rust.
 */
export const api: DeckLinkApi = {
  async getAppInfo(): Promise<AppInfo> {
    if (!isTauri()) {
      return (await preview()).getAppInfo();
    }
    return invoke<AppInfo>("get_app_info");
  },

  async listLibrary(): Promise<LibrarySnapshot> {
    if (!isTauri()) {
      return normalizeLibrarySnapshot(await (await preview()).listLibrary());
    }
    return normalizeLibrarySnapshot(
      await invoke<LibrarySnapshotWire>("list_library"),
    );
  },

  async listSteamTargets(): Promise<SteamOverview> {
    if (!isTauri()) {
      return (await preview()).listSteamTargets();
    }
    return invoke<SteamOverview>("list_steam_targets");
  },

  async setSteamTarget(
    target: Pick<SteamTargetSelection, "installationId" | "accountId">,
  ): Promise<SteamOverview> {
    if (!isTauri()) {
      return (await preview()).setSteamTarget(target);
    }
    return invoke<SteamOverview>("set_steam_target", { target });
  },

  async getSteamLiveStatus(): Promise<SteamLiveStatus> {
    if (!isTauri()) {
      return (await preview()).getSteamLiveStatus();
    }
    return invoke<SteamLiveStatus>("get_steam_live_status");
  },

  async closeSteam(confirm: boolean): Promise<SteamLifecycleOutcome> {
    if (!isTauri()) {
      return (await preview()).closeSteam(confirm);
    }
    return invoke<SteamLifecycleOutcome>("close_steam", { confirm });
  },

  async launchSteam(confirm: boolean): Promise<void> {
    if (!isTauri()) {
      await (await preview()).launchSteam(confirm);
      return;
    }
    await invoke<void>("launch_steam", { confirm });
  },

  async listLiveShortcuts(): Promise<LiveShortcutList> {
    if (!isTauri()) {
      return (await preview()).listLiveShortcuts();
    }
    return invoke<LiveShortcutList>("list_live_shortcuts");
  },

  async createLiveShortcut(
    draft: ShortcutDraft,
    confirm: boolean,
  ): Promise<LiveShortcutWriteResult> {
    if (!isTauri()) {
      return (await preview()).createLiveShortcut(draft, confirm);
    }
    return invoke<LiveShortcutWriteResult>("create_live_shortcut", {
      draft: { ...draft, confirm },
    });
  },

  async updateLiveShortcut(
    update: LiveShortcutUpdate,
    confirm: boolean,
  ): Promise<LiveShortcutWriteResult> {
    if (!isTauri()) {
      return (await preview()).updateLiveShortcut(update, confirm);
    }
    return invoke<LiveShortcutWriteResult>("update_live_shortcut", {
      update: { ...update, confirm },
    });
  },

  async applyLiveArtwork(
    candidateId: string,
    appId: number,
    confirm: boolean,
  ): Promise<LiveArtworkResult> {
    if (!isTauri()) {
      return (await preview()).applyLiveArtwork(candidateId, appId, confirm);
    }
    return invoke<LiveArtworkResult>("apply_live_artwork", {
      candidateId,
      appId,
      confirm,
    });
  },

  async planOfflineImport(
    drafts: ShortcutDraft[],
  ): Promise<OfflineImportPlan> {
    if (!isTauri()) {
      return (await preview()).planOfflineImport(drafts);
    }
    return invoke<OfflineImportPlan>("plan_offline_import", { drafts });
  },

  async applyOfflineImport(
    plan: OfflineImportPlan,
    confirm: boolean,
  ): Promise<OfflineImportOutcome> {
    if (!isTauri()) {
      return (await preview()).applyOfflineImport(plan, confirm);
    }
    return invoke<OfflineImportOutcome>("apply_offline_import", {
      plan,
      confirm,
    });
  },

  async listImportBackups(): Promise<ImportBackupList> {
    if (!isTauri()) {
      return (await preview()).listImportBackups();
    }
    return invoke<ImportBackupList>("list_import_backups");
  },

  async restoreImportBackup(
    backupId: string,
    confirm: boolean,
  ): Promise<ImportBackupSummary> {
    if (!isTauri()) {
      return (await preview()).restoreImportBackup(backupId, confirm);
    }
    return invoke<ImportBackupSummary>("restore_import_backup", {
      backupId,
      confirm,
    });
  },

  async listCompatibilityTools(): Promise<CompatibilityTool[]> {
    if (!isTauri()) {
      return (await preview()).listCompatibilityTools();
    }
    return invoke<CompatibilityTool[]>("list_compatibility_tools");
  },

  async steamCatalogStatus(): Promise<SteamCatalogStatus> {
    if (!isTauri()) {
      return (await preview()).steamCatalogStatus();
    }
    return invoke<SteamCatalogStatus>("steam_catalog_status");
  },

  async steamCatalogRefresh(force = false): Promise<SteamCatalogStatus> {
    if (!isTauri()) {
      return (await preview()).steamCatalogRefresh(force);
    }
    return invoke<SteamCatalogStatus>("steam_catalog_refresh", { force });
  },

  async steamResolveGame(
    title: string,
    gameKey?: string,
  ): Promise<SteamResolution> {
    if (!isTauri()) {
      return (await preview()).steamResolveGame(title, gameKey);
    }
    return invoke<SteamResolution>("steam_resolve_game", { title, gameKey });
  },

  async steamConfirmMatch(gameKey: string, appId: number): Promise<void> {
    if (!isTauri()) {
      return (await preview()).steamConfirmMatch(gameKey, appId);
    }
    return invoke<void>("steam_confirm_match", { gameKey, appId });
  },

  async steamClearMatch(gameKey: string): Promise<void> {
    if (!isTauri()) {
      return (await preview()).steamClearMatch(gameKey);
    }
    return invoke<void>("steam_clear_match", { gameKey });
  },

  async chooseScanFolder(): Promise<string | null> {
    if (!isTauri()) {
      return (await preview()).chooseScanFolder();
    }

    const selected = await open({
      directory: true,
      multiple: false,
      title: "Choose a games folder",
    });
    return typeof selected === "string" ? selected : null;
  },

  async chooseExecutable(): Promise<string | null> {
    if (!isTauri()) {
      return (await preview()).chooseExecutable();
    }

    const selected = await open({
      directory: false,
      multiple: false,
      title: "Choose an executable",
    });
    return typeof selected === "string" ? selected : null;
  },

  async listScanRoots(): Promise<ScanRoot[]> {
    if (!isTauri()) {
      return (await preview()).listScanRoots();
    }
    return invoke<ScanRoot[]>("list_scan_roots");
  },

  async addScanRoot(path: string): Promise<ScanRoot[]> {
    if (!isTauri()) {
      return (await preview()).addScanRoot(path);
    }
    return invoke<ScanRoot[]>("add_scan_root", { path });
  },

  async removeScanRoot(id: string): Promise<ScanRoot[]> {
    if (!isTauri()) {
      return (await preview()).removeScanRoot(id);
    }
    return invoke<ScanRoot[]>("remove_scan_root", { id });
  },

  async startScan(rootIds?: string[]): Promise<ScanJob> {
    if (!isTauri()) {
      return (await preview()).startScan(rootIds);
    }
    return invoke<ScanJob>("start_scan", { rootIds: rootIds ?? null });
  },

  async getScanStatus(jobId: string): Promise<ScanJob> {
    if (!isTauri()) {
      return (await preview()).getScanStatus(jobId);
    }
    return invoke<ScanJob>("get_scan_status", { jobId });
  },

  async cancelScan(jobId: string): Promise<void> {
    if (!isTauri()) {
      return (await preview()).cancelScan(jobId);
    }
    return invoke<void>("cancel_scan", { jobId });
  },

  async addManualExecutable(path: string): Promise<LibrarySnapshot> {
    if (!isTauri()) {
      return normalizeLibrarySnapshot(
        await (await preview()).addManualExecutable(path),
      );
    }
    return normalizeLibrarySnapshot(
      await invoke<LibrarySnapshotWire>("add_manual_executable", { path }),
    );
  },

  async updateCandidate(edit: CandidateEdit): Promise<LibrarySnapshot> {
    if (!isTauri()) {
      return normalizeLibrarySnapshot(
        await (await preview()).updateCandidate(edit),
      );
    }
    return normalizeLibrarySnapshot(
      await invoke<LibrarySnapshotWire>("update_candidate", { edit }),
    );
  },

  async updateInstallation(edit: InstallationEdit): Promise<LibrarySnapshot> {
    if (!isTauri()) {
      return normalizeLibrarySnapshot(
        await (await preview()).updateInstallation(edit),
      );
    }
    return normalizeLibrarySnapshot(
      await invoke<LibrarySnapshotWire>("update_installation", { edit }),
    );
  },

  async validateSteamIdentities(
    requests: SteamIdentityRequest[],
  ): Promise<SteamIdentityValidation[]> {
    if (!isTauri()) {
      return (await preview()).validateSteamIdentities(requests);
    }
    return invoke<SteamIdentityValidation[]>("validate_steam_identities", {
      requests,
    });
  },

  async removeManualCandidate(id: string): Promise<LibrarySnapshot> {
    if (!isTauri()) {
      return normalizeLibrarySnapshot(
        await (await preview()).removeManualCandidate(id),
      );
    }
    return normalizeLibrarySnapshot(
      await invoke<LibrarySnapshotWire>("remove_manual_candidate", { id }),
    );
  },

  async getArtworkPreferences(): Promise<ArtworkPreferences> {
    if (!isTauri()) {
      return (await preview()).getArtworkPreferences();
    }
    return invoke<ArtworkPreferences>("get_artwork_preferences");
  },

  async setOfficialArtworkSource(
    source: OfficialArtworkSource,
  ): Promise<ArtworkPreferences> {
    if (!isTauri()) {
      return (await preview()).setOfficialArtworkSource(source);
    }
    return invoke<ArtworkPreferences>("set_official_artwork_source", { source });
  },

  async getArtworkKeyStatus(): Promise<ArtworkKeyStatus> {
    if (!isTauri()) {
      return (await preview()).getArtworkKeyStatus();
    }
    return invoke<ArtworkKeyStatus>("get_artwork_key_status");
  },

  async setArtworkKey(key: string): Promise<ArtworkKeyStatus> {
    if (!isTauri()) {
      return (await preview()).setArtworkKey(key);
    }
    return invoke<ArtworkKeyStatus>("set_artwork_key", { key });
  },

  async clearArtworkKey(): Promise<ArtworkKeyStatus> {
    if (!isTauri()) {
      return (await preview()).clearArtworkKey();
    }
    return invoke<ArtworkKeyStatus>("clear_artwork_key");
  },

  async testArtworkKey(): Promise<void> {
    if (!isTauri()) {
      return (await preview()).testArtworkKey();
    }
    return invoke<void>("test_artwork_key");
  },

  async searchArtworkGames(query: string): Promise<ArtworkGame[]> {
    if (!isTauri()) {
      return (await preview()).searchArtworkGames(query);
    }
    return invoke<ArtworkGame[]>("search_artwork_games", { query });
  },

  async listArtwork(
    gameId: number,
    category: ArtworkCategory,
  ): Promise<ArtworkAsset[]> {
    if (!isTauri()) {
      return (await preview()).listArtwork(gameId, category);
    }
    return invoke<ArtworkAsset[]>("list_artwork", { gameId, category });
  },

  async applyOfficialArtwork(
    candidateId: string,
    title: string,
    reviewMatch?: boolean,
    useSteam?: boolean,
  ): Promise<OfficialArtworkOutcome> {
    if (!isTauri()) {
      return (await preview()).applyOfficialArtwork(candidateId, title, reviewMatch, useSteam);
    }
    return invoke<OfficialArtworkOutcome>("apply_official_artwork", {
      candidateId,
      title,
      reviewMatch,
      useSteam,
    });
  },

  async listCandidateArtwork(): Promise<CandidateArtwork[]> {
    if (!isTauri()) {
      return (await preview()).listCandidateArtwork();
    }
    return invoke<CandidateArtwork[]>("list_candidate_artwork");
  },

  async saveCandidateArtwork(
    artwork: CandidateArtwork,
  ): Promise<CandidateArtwork[]> {
    if (!isTauri()) {
      return (await preview()).saveCandidateArtwork(artwork);
    }
    return invoke<CandidateArtwork[]>("save_candidate_artwork", { artwork });
  },

  async clearCandidateArtwork(
    candidateId: string,
  ): Promise<CandidateArtwork[]> {
    if (!isTauri()) {
      return (await preview()).clearCandidateArtwork(candidateId);
    }
    return invoke<CandidateArtwork[]>("clear_candidate_artwork", { candidateId });
  },
};
