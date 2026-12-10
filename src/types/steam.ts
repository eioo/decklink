export type SteamFlavor = "native" | "flatpak";

export type SteamAccount = {
  id: string;
  label: string;
  shortcutCount: number | null;
  readError: string | null;
};

export type SteamInstallation = {
  id: string;
  path: string;
  flavor: SteamFlavor;
  accounts: SteamAccount[];
};

export type SteamTargetSelection = {
  installationId: string;
  accountId: string;
  label: string;
};

export type SteamOverview = {
  installations: SteamInstallation[];
  selected: SteamTargetSelection | null;
  warnings: string[];
};

export type CompatibilityTool = {
  id: string;
  label: string;
};

export type SteamIntegrationMode =
  | "live"
  | "runningDisconnected"
  | "offline"
  | "incompatible";

export type SteamCapabilities = {
  listShortcuts: boolean;
  addShortcut: boolean;
  updateShortcut: boolean;
  removeShortcut: boolean;
  listCompatibilityTools: boolean;
  readCompatibilitySettings: boolean;
  setCompatibilityTool: boolean;
  resetCompatibilityTool: boolean;
  setArtwork: boolean;
  removeArtwork: boolean;
};

export type SteamLiveStatus = {
  mode: SteamIntegrationMode;
  steamRunning: boolean;
  endpoint: string | null;
  targetTitle: string | null;
  capabilities: SteamCapabilities | null;
  warnings: string[];
  message: string;
};

export type LiveShortcut = {
  appId: number;
  appName: string;
  executable: string;
  storedExecutable: string;
  startDir: string;
  launchOptions: string;
  shortcutPath: string;
};

export type LiveShortcutList = {
  endpoint: string;
  targetTitle: string;
  shortcuts: LiveShortcut[];
  warnings: string[];
};

export type ShortcutDraft = {
  name: string;
  executable: string;
  startDir: string;
  launchOptions: string;
  compatibilityTool: string;
  candidateId?: string;
  /** Plan an existing executable match even when its fields already agree. */
  updateExisting?: boolean;
};

export type LiveShortcutUpdate = {
  appId: number;
  /** The display name the caller last loaded. A mismatch aborts the update. */
  expectedName: string;
  name: string;
  executable: string;
  startDir: string;
  launchOptions: string;
  compatibilityTool: string;
};

export type SteamLifecycleOutcome = {
  wasRunning: boolean;
};

export type LiveShortcutWriteResult = {
  appId: number;
  verified: boolean;
  shortcut: LiveShortcut | null;
  warnings: string[];
};

export type PlannedShortcut = {
  name: string;
  executable: string;
  startDir: string;
  launchOptions: string;
  storedExecutable: string;
  appId: number;
  candidateId?: string;
};

export type PlannedShortcutUpdate = {
  order: string;
  appId: number;
  expectedName: string;
  name: string;
  executable: string;
  startDir: string;
  launchOptions: string;
  storedExecutable: string;
  candidateId: string;
};

export type SkipReason =
  | "already_in_steam"
  | "name_conflict"
  | "app_id_collision"
  | "duplicate_in_plan";

export type ImportStatus =
  | "prepared"
  | "committed"
  | "failed"
  | "needs_recovery"
  | "restored";

export type OfflineSkippedShortcut = {
  name: string;
  executable: string;
  reason: SkipReason;
};

export type OfflineImportPlan = {
  targetPath: string;
  expectedFingerprint: string;
  shortcuts: PlannedShortcut[];
  updates: PlannedShortcutUpdate[];
  skipped: OfflineSkippedShortcut[];
  warnings: string[];
};

export type OfflineArtworkOutcome = {
  appId: number;
  applied: string[];
  failed: LiveArtworkFailure[];
  verified: boolean;
  warnings: string[];
};

export type OfflineImportOutcome = {
  backupId: string | null;
  targetPath: string;
  added: PlannedShortcut[];
  updated: PlannedShortcutUpdate[];
  skipped: OfflineSkippedShortcut[];
  warnings: string[];
  artwork: OfflineArtworkOutcome[];
};

export type ImportBackupSummary = {
  id: string;
  createdAtMs: number;
  targetPath: string;
  status: ImportStatus;
  hasOriginal: boolean;
};

export type UnreadableImportBackup = {
  id: string;
  error: string;
};

export type ImportBackupList = {
  backups: ImportBackupSummary[];
  unreadable: UnreadableImportBackup[];
};

export type LiveArtworkFailure = {
  category: string;
  message: string;
};

export type LiveArtworkResult = {
  appId: number;
  applied: string[];
  failed: LiveArtworkFailure[];
  verified: boolean;
  staleMetadata?: boolean;
  warnings: string[];
};

export type SteamCatalogPhase =
  | "idle"
  | "loading"
  | "checking"
  | "downloading"
  | "preparing"
  | "ready"
  | "error";

export type SteamCatalogStatus = {
  ready: boolean;
  count: number;
  hash: string | null;
  checkedAt: string | null;
  refreshing: boolean;
  phase: SteamCatalogPhase;
  downloadedBytes: number;
  totalBytes: number | null;
  lastError: string | null;
};

export type SteamCandidate = {
  appId: number;
  name: string;
  score: number;
  reason: string;
};

export type SteamResolution =
  | {
      kind: "matched";
      candidate: SteamCandidate;
      method:
        | "explicit"
        | "override"
        | "exact"
        | "normalized"
        | "compact"
        | "relaxed"
        | "fuzzy";
    }
  | { kind: "ambiguous"; candidates: SteamCandidate[] }
  | { kind: "notFound"; candidates: SteamCandidate[] }
  | { kind: "catalogUnavailable" };
