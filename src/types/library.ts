export type ExecutableKind = "windows-pe" | "linux-elf" | "appimage" | "script";

export type Confidence = "high" | "medium" | "low" | "unknown";

export type Engine =
  | "unity"
  | "unreal"
  | "godot"
  | "game-maker"
  | "rpg-maker"
  | "ren-py"
  | "source"
  | "mono-game"
  | "java"
  | "native"
  | "unknown";

export type ExecutableRole =
  | "game-binary"
  | "bootstrap-launcher"
  | "game-launcher"
  | "alternative-edition"
  | "configuration-tool"
  | "editor"
  | "modding-tool"
  | "runtime"
  | "installer"
  | "uninstaller"
  | "crash-reporter"
  | "updater"
  | "dedicated-server"
  | "unknown";

export type Evidence = {
  kind: string;
  detail: string;
  weight: number;
};

export type PicsLaunchOption = {
  key: string;
  executable: string | null;
  arguments: string | null;
  description: string | null;
  optionType: string | null;
  default: boolean;
  matchedTargetId: string | null;
  matchedRelativePath: string | null;
};

export type LocalIdentity = {
  appId: number | null;
  appIdSource: string | null;
  title: string | null;
  titleSource: string | null;
  gogId: string | null;
  manifestName: string | null;
  desktopFile: string | null;
  sgdbGameId: number | null;
  sgdbName: string | null;
  confidence: Confidence;
  picsValidated: boolean;
  picsName: string | null;
  picsAppType: string | null;
  picsLaunchOptions: PicsLaunchOption[];
  evidence: Evidence[];
};

export type Installation = {
  id: string;
  rootId: string;
  root: string;
  title: string;
  engine: Engine;
  rootConfidence: Confidence;
  identityConfidence: Confidence;
  identity: LocalIdentity;
  launchConfidence: Confidence;
  recommendedTarget: string | null;
  targets: string[];
  evidence: string[];
  provisional: boolean;
};

export type CandidateStatus =
  | "discovered"
  | "in-steam"
  | "conflict"
  | "unavailable";

export type Candidate = {
  id: string;
  rootId: string;
  title: string;
  executable: string;
  workingDirectory: string;
  relativePath?: string;
  kind: ExecutableKind;
  confidence: Confidence;
  installationId?: string;
  installationRoot?: string;
  role?: ExecutableRole;
  engine?: Engine;
  recommended?: boolean;
  auxiliary?: boolean;
  ignored?: boolean;
  rootConfidence?: Confidence;
  selectionConfidence?: Confidence;
  identityConfidence?: Confidence;
  launchConfidence?: Confidence;
  evidence?: Evidence[];
  reasons: string[];
  status: CandidateStatus;
  launchOptions: string;
  compatibilityTool: string | null;
  manual: boolean;
};

export type CandidateEdit = {
  id: string;
  title: string;
  executable: string;
  workingDirectory: string;
  launchOptions: string;
  compatibilityTool: string;
};

export type SteamTarget = {
  installationId: string;
  accountId: string;
  label: string;
  confirmed: boolean;
};

export type LibraryShortcut = {
  appId: number;
  appName: string;
  executable: string;
  startDir: string;
  launchOptions: string;
};

export type ShortcutMatchKind = "executable" | "name";

export type ShortcutMatch = {
  candidateId: string;
  kind: ShortcutMatchKind;
  appId: number;
  appName: string;
  executable: string;
  startDir: string;
};

export type LibrarySnapshot = {
  target: SteamTarget;
  candidates: Candidate[];
  installations?: Installation[];
  shortcuts?: LibraryShortcut[];
  shortcutMatches?: ShortcutMatch[];
  scannedAt: string | null;
  warnings: string[];
};

export type InstallationEdit = {
  id: string;
  title: string | null;
  preferredTarget: {
    id: string;
    executable: string;
    workingDirectory: string;
    kind: ExecutableKind;
    title: string | null;
  } | null;
  alternativeTargetIds: string[];
  ignoredTargetIds: string[];
  appId: number | null;
  sgdbGameId: number | null;
  sgdbName: string | null;
  confirmed: boolean;
};

export type SteamIdentityTarget = {
  id: string;
  relativePath: string;
};

export type SteamIdentityRequest = {
  installationId: string;
  appId: number;
  installationRoot: string;
  targets: SteamIdentityTarget[];
};

export type SteamIdentityValidation = {
  installationId: string;
  appId: number;
  validated: boolean;
  name: string | null;
  appType: string | null;
  launchOptions: PicsLaunchOption[];
  evidence: string[];
};

export type AppInfo = {
  name: string;
  version: string;
  steamWritesEnabled: boolean;
};
