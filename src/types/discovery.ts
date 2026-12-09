import type { Candidate, Installation } from "./library";

export type ScanRoot = {
  id: string;
  path: string;
};

export type ScanProgress = {
  directoriesVisited: number;
  entriesVisited: number;
  filesInspected: number;
  candidatesFound: number;
  elapsedMs: number;
  directoriesSkipped?: number;
  metadataBytesRead?: number;
};

export type ScanStats = ScanProgress;

export type ScanJobState =
  | "running"
  | "completed"
  | "cancelled"
  | "failed";

export type DiscoverySnapshot = {
  scannedAt: string;
  rootIds: string[];
  candidates: Candidate[];
  installations?: Installation[];
  warnings: string[];
  truncated: boolean;
  cancelled: boolean;
  stats: ScanStats;
};

export type ScanJob = {
  jobId: string;
  state: ScanJobState;
  progress: ScanProgress;
  snapshot: DiscoverySnapshot | null;
  error: string | null;
};
