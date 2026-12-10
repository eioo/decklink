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

/**
 * The webview only talks to Rust through this narrow contract. Folder and
 * executable selection are user-mediated, paths are validated in Rust, and
 * every discovery operation remains read-only.
 */
export type DeckLinkApi = {
  getAppInfo(): Promise<AppInfo>;
  listLibrary(): Promise<LibrarySnapshot>;
  listSteamTargets(): Promise<SteamOverview>;
  setSteamTarget(
    target: Pick<SteamTargetSelection, "installationId" | "accountId">,
  ): Promise<SteamOverview>;
  getSteamLiveStatus(): Promise<SteamLiveStatus>;
  closeSteam(confirm: boolean): Promise<SteamLifecycleOutcome>;
  launchSteam(confirm: boolean): Promise<void>;
  listLiveShortcuts(): Promise<LiveShortcutList>;
  createLiveShortcut(
    draft: ShortcutDraft,
    confirm: boolean,
  ): Promise<LiveShortcutWriteResult>;
  updateLiveShortcut(
    update: LiveShortcutUpdate,
    confirm: boolean,
  ): Promise<LiveShortcutWriteResult>;
  applyLiveArtwork(
    candidateId: string,
    appId: number,
    confirm: boolean,
  ): Promise<LiveArtworkResult>;
  planOfflineImport(
    drafts: ShortcutDraft[],
  ): Promise<OfflineImportPlan>;
  applyOfflineImport(
    plan: OfflineImportPlan,
    confirm: boolean,
  ): Promise<OfflineImportOutcome>;
  listImportBackups(): Promise<ImportBackupList>;
  restoreImportBackup(
    backupId: string,
    confirm: boolean,
  ): Promise<ImportBackupSummary>;
  listCompatibilityTools(): Promise<CompatibilityTool[]>;
  steamCatalogStatus(): Promise<SteamCatalogStatus>;
  steamCatalogRefresh(force?: boolean): Promise<SteamCatalogStatus>;
  steamResolveGame(
    title: string,
    gameKey?: string,
  ): Promise<SteamResolution>;
  steamConfirmMatch(gameKey: string, appId: number): Promise<void>;
  steamClearMatch(gameKey: string): Promise<void>;
  chooseScanFolder(): Promise<string | null>;
  chooseExecutable(): Promise<string | null>;
  listScanRoots(): Promise<ScanRoot[]>;
  addScanRoot(path: string): Promise<ScanRoot[]>;
  removeScanRoot(id: string): Promise<ScanRoot[]>;
  startScan(rootIds?: string[]): Promise<ScanJob>;
  getScanStatus(jobId: string): Promise<ScanJob>;
  cancelScan(jobId: string): Promise<void>;
  addManualExecutable(path: string): Promise<LibrarySnapshot>;
  updateCandidate(edit: CandidateEdit): Promise<LibrarySnapshot>;
  updateInstallation(edit: InstallationEdit): Promise<LibrarySnapshot>;
  removeManualCandidate(id: string): Promise<LibrarySnapshot>;
  validateSteamIdentities(
    requests: SteamIdentityRequest[],
  ): Promise<SteamIdentityValidation[]>;
  getArtworkPreferences(): Promise<ArtworkPreferences>;
  setOfficialArtworkSource(
    source: OfficialArtworkSource,
  ): Promise<ArtworkPreferences>;
  getArtworkKeyStatus(): Promise<ArtworkKeyStatus>;
  setArtworkKey(key: string): Promise<ArtworkKeyStatus>;
  clearArtworkKey(): Promise<ArtworkKeyStatus>;
  testArtworkKey(): Promise<void>;
  searchArtworkGames(query: string): Promise<ArtworkGame[]>;
  listArtwork(
    gameId: number,
    category: ArtworkCategory,
  ): Promise<ArtworkAsset[]>;
  applyOfficialArtwork(
    candidateId: string,
    title: string,
    reviewMatch?: boolean,
    useSteam?: boolean,
  ): Promise<OfficialArtworkOutcome>;
  listCandidateArtwork(): Promise<CandidateArtwork[]>;
  saveCandidateArtwork(artwork: CandidateArtwork): Promise<CandidateArtwork[]>;
  clearCandidateArtwork(candidateId: string): Promise<CandidateArtwork[]>;
};
