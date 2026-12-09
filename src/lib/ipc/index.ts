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
  ImportBackupSummary,
  LiveArtworkResult,
  LiveShortcutDraft,
  LiveShortcutList,
  LiveShortcutWriteResult,
  OfflineImportOutcome,
  OfflineImportPlan,
  OfflineShortcutDraft,
  SteamCatalogStatus,
  SteamLiveStatus,
  SteamOverview,
  SteamResolution,
  SteamTargetSelection,
} from "../../types/steam";
import type { DeckLinkApi } from "./contract";
import { createMockApi } from "./mock";

const mockApi = createMockApi();

/**
 * Read-only desktop bridge. The browser preview uses mock data; the desktop
 * shell validates folders and discovers executables in Rust.
 */
export const api: DeckLinkApi = {
  async getAppInfo(): Promise<AppInfo> {
    if (!isTauri()) {
      return mockApi.getAppInfo();
    }
    return invoke<AppInfo>("get_app_info");
  },

  async listLibrary(): Promise<LibrarySnapshot> {
    if (!isTauri()) {
      return mockApi.listLibrary();
    }
    return invoke<LibrarySnapshot>("list_library");
  },

  async listSteamTargets(): Promise<SteamOverview> {
    if (!isTauri()) {
      return mockApi.listSteamTargets();
    }
    return invoke<SteamOverview>("list_steam_targets");
  },

  async setSteamTarget(
    target: Pick<SteamTargetSelection, "installationId" | "accountId">,
  ): Promise<SteamOverview> {
    if (!isTauri()) {
      return mockApi.setSteamTarget(target);
    }
    return invoke<SteamOverview>("set_steam_target", { target });
  },

  async getSteamLiveStatus(): Promise<SteamLiveStatus> {
    if (!isTauri()) {
      return mockApi.getSteamLiveStatus();
    }
    return invoke<SteamLiveStatus>("get_steam_live_status");
  },

  async listLiveShortcuts(): Promise<LiveShortcutList> {
    if (!isTauri()) {
      return mockApi.listLiveShortcuts();
    }
    return invoke<LiveShortcutList>("list_live_shortcuts");
  },

  async createLiveShortcut(
    draft: LiveShortcutDraft,
    confirm: boolean,
  ): Promise<LiveShortcutWriteResult> {
    if (!isTauri()) {
      return mockApi.createLiveShortcut(draft, confirm);
    }
    return invoke<LiveShortcutWriteResult>("create_live_shortcut", {
      draft: { ...draft, confirm },
    });
  },

  async applyLiveArtwork(
    candidateId: string,
    appId: number,
    confirm: boolean,
  ): Promise<LiveArtworkResult> {
    if (!isTauri()) {
      return mockApi.applyLiveArtwork(candidateId, appId, confirm);
    }
    return invoke<LiveArtworkResult>("apply_live_artwork", {
      candidateId,
      appId,
      confirm,
    });
  },

  async planOfflineImport(
    drafts: OfflineShortcutDraft[],
  ): Promise<OfflineImportPlan> {
    if (!isTauri()) {
      return mockApi.planOfflineImport(drafts);
    }
    return invoke<OfflineImportPlan>("plan_offline_import", { drafts });
  },

  async applyOfflineImport(
    plan: OfflineImportPlan,
    confirm: boolean,
  ): Promise<OfflineImportOutcome> {
    if (!isTauri()) {
      return mockApi.applyOfflineImport(plan, confirm);
    }
    return invoke<OfflineImportOutcome>("apply_offline_import", {
      plan,
      confirm,
    });
  },

  async listImportBackups(): Promise<ImportBackupSummary[]> {
    if (!isTauri()) {
      return mockApi.listImportBackups();
    }
    return invoke<ImportBackupSummary[]>("list_import_backups");
  },

  async restoreImportBackup(
    backupId: string,
    confirm: boolean,
  ): Promise<ImportBackupSummary> {
    if (!isTauri()) {
      return mockApi.restoreImportBackup(backupId, confirm);
    }
    return invoke<ImportBackupSummary>("restore_import_backup", {
      backupId,
      confirm,
    });
  },

  async listCompatibilityTools(): Promise<CompatibilityTool[]> {
    if (!isTauri()) {
      return mockApi.listCompatibilityTools();
    }
    return invoke<CompatibilityTool[]>("list_compatibility_tools");
  },

  async steamCatalogStatus(): Promise<SteamCatalogStatus> {
    if (!isTauri()) {
      return mockApi.steamCatalogStatus();
    }
    return invoke<SteamCatalogStatus>("steam_catalog_status");
  },

  async steamCatalogRefresh(force = false): Promise<SteamCatalogStatus> {
    if (!isTauri()) {
      return mockApi.steamCatalogRefresh(force);
    }
    return invoke<SteamCatalogStatus>("steam_catalog_refresh", { force });
  },

  async steamResolveGame(
    title: string,
    gameKey?: string,
  ): Promise<SteamResolution> {
    if (!isTauri()) {
      return mockApi.steamResolveGame(title, gameKey);
    }
    return invoke<SteamResolution>("steam_resolve_game", { title, gameKey });
  },

  async steamConfirmMatch(gameKey: string, appId: number): Promise<void> {
    if (!isTauri()) {
      return mockApi.steamConfirmMatch(gameKey, appId);
    }
    return invoke<void>("steam_confirm_match", { gameKey, appId });
  },

  async steamClearMatch(gameKey: string): Promise<void> {
    if (!isTauri()) {
      return mockApi.steamClearMatch(gameKey);
    }
    return invoke<void>("steam_clear_match", { gameKey });
  },

  async chooseScanFolder(): Promise<string | null> {
    if (!isTauri()) {
      return mockApi.chooseScanFolder();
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
      return mockApi.chooseExecutable();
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
      return mockApi.listScanRoots();
    }
    return invoke<ScanRoot[]>("list_scan_roots");
  },

  async addScanRoot(path: string): Promise<ScanRoot[]> {
    if (!isTauri()) {
      return mockApi.addScanRoot(path);
    }
    return invoke<ScanRoot[]>("add_scan_root", { path });
  },

  async removeScanRoot(id: string): Promise<ScanRoot[]> {
    if (!isTauri()) {
      return mockApi.removeScanRoot(id);
    }
    return invoke<ScanRoot[]>("remove_scan_root", { id });
  },

  async startScan(rootIds?: string[]): Promise<ScanJob> {
    if (!isTauri()) {
      return mockApi.startScan(rootIds);
    }
    return invoke<ScanJob>("start_scan", { rootIds: rootIds ?? null });
  },

  async getScanStatus(jobId: string): Promise<ScanJob> {
    if (!isTauri()) {
      return mockApi.getScanStatus(jobId);
    }
    return invoke<ScanJob>("get_scan_status", { jobId });
  },

  async cancelScan(jobId: string): Promise<void> {
    if (!isTauri()) {
      return mockApi.cancelScan(jobId);
    }
    return invoke<void>("cancel_scan", { jobId });
  },

  async addManualExecutable(path: string): Promise<LibrarySnapshot> {
    if (!isTauri()) {
      return mockApi.addManualExecutable(path);
    }
    return invoke<LibrarySnapshot>("add_manual_executable", { path });
  },

  async updateCandidate(edit: CandidateEdit): Promise<LibrarySnapshot> {
    if (!isTauri()) {
      return mockApi.updateCandidate(edit);
    }
    return invoke<LibrarySnapshot>("update_candidate", { edit });
  },

  async updateInstallation(edit: InstallationEdit): Promise<LibrarySnapshot> {
    if (!isTauri()) {
      return mockApi.updateInstallation(edit);
    }
    return invoke<LibrarySnapshot>("update_installation", { edit });
  },

  async validateSteamIdentities(
    requests: SteamIdentityRequest[],
  ): Promise<SteamIdentityValidation[]> {
    if (!isTauri()) {
      return mockApi.validateSteamIdentities(requests);
    }
    return invoke<SteamIdentityValidation[]>("validate_steam_identities", {
      requests,
    });
  },

  async removeManualCandidate(id: string): Promise<LibrarySnapshot> {
    if (!isTauri()) {
      return mockApi.removeManualCandidate(id);
    }
    return invoke<LibrarySnapshot>("remove_manual_candidate", { id });
  },

  async getArtworkPreferences(): Promise<ArtworkPreferences> {
    if (!isTauri()) {
      return mockApi.getArtworkPreferences();
    }
    return invoke<ArtworkPreferences>("get_artwork_preferences");
  },

  async setOfficialArtworkSource(
    source: OfficialArtworkSource,
  ): Promise<ArtworkPreferences> {
    if (!isTauri()) {
      return mockApi.setOfficialArtworkSource(source);
    }
    return invoke<ArtworkPreferences>("set_official_artwork_source", { source });
  },

  async getArtworkKeyStatus(): Promise<ArtworkKeyStatus> {
    if (!isTauri()) {
      return mockApi.getArtworkKeyStatus();
    }
    return invoke<ArtworkKeyStatus>("get_artwork_key_status");
  },

  async setArtworkKey(key: string): Promise<ArtworkKeyStatus> {
    if (!isTauri()) {
      return mockApi.setArtworkKey(key);
    }
    return invoke<ArtworkKeyStatus>("set_artwork_key", { key });
  },

  async clearArtworkKey(): Promise<ArtworkKeyStatus> {
    if (!isTauri()) {
      return mockApi.clearArtworkKey();
    }
    return invoke<ArtworkKeyStatus>("clear_artwork_key");
  },

  async testArtworkKey(): Promise<void> {
    if (!isTauri()) {
      return mockApi.testArtworkKey();
    }
    return invoke<void>("test_artwork_key");
  },

  async searchArtworkGames(query: string): Promise<ArtworkGame[]> {
    if (!isTauri()) {
      return mockApi.searchArtworkGames(query);
    }
    return invoke<ArtworkGame[]>("search_artwork_games", { query });
  },

  async listArtwork(
    gameId: number,
    category: ArtworkCategory,
  ): Promise<ArtworkAsset[]> {
    if (!isTauri()) {
      return mockApi.listArtwork(gameId, category);
    }
    return invoke<ArtworkAsset[]>("list_artwork", { gameId, category });
  },

  async applyOfficialArtwork(
    candidateId: string,
    title: string,
  ): Promise<OfficialArtworkOutcome> {
    if (!isTauri()) {
      return mockApi.applyOfficialArtwork(candidateId, title);
    }
    return invoke<OfficialArtworkOutcome>("apply_official_artwork", {
      candidateId,
      title,
    });
  },

  async listCandidateArtwork(): Promise<CandidateArtwork[]> {
    if (!isTauri()) {
      return mockApi.listCandidateArtwork();
    }
    return invoke<CandidateArtwork[]>("list_candidate_artwork");
  },

  async saveCandidateArtwork(
    artwork: CandidateArtwork,
  ): Promise<CandidateArtwork[]> {
    if (!isTauri()) {
      return mockApi.saveCandidateArtwork(artwork);
    }
    return invoke<CandidateArtwork[]>("save_candidate_artwork", { artwork });
  },

  async clearCandidateArtwork(
    candidateId: string,
  ): Promise<CandidateArtwork[]> {
    if (!isTauri()) {
      return mockApi.clearCandidateArtwork(candidateId);
    }
    return invoke<CandidateArtwork[]>("clear_candidate_artwork", { candidateId });
  },
};
