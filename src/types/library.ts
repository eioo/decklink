export type ExecutableKind = "windows-pe" | "linux-elf" | "script";

export type Confidence = "high" | "medium" | "low";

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
};

export type LibrarySnapshot = {
  target: SteamTarget;
  candidates: Candidate[];
  scannedAt: string | null;
  warnings: string[];
};

export type AppInfo = {
  name: string;
  version: string;
  steamWritesEnabled: boolean;
};
