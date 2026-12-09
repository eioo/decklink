import type { AppInfo, CandidateEdit, LibrarySnapshot } from "../../types/library";
import type { ScanJob, ScanRoot } from "../../types/discovery";
import type { SteamOverview } from "../../types/steam";

/**
 * The webview only talks to Rust through this narrow contract. Folder and
 * executable selection are user-mediated, paths are validated in Rust, and
 * every discovery operation remains read-only.
 */
export type DeckLinkApi = {
  getAppInfo(): Promise<AppInfo>;
  listLibrary(): Promise<LibrarySnapshot>;
  listSteamTargets(): Promise<SteamOverview>;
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
  removeManualCandidate(id: string): Promise<LibrarySnapshot>;
};
