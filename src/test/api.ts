import type { DeckLinkApi } from "../lib/ipc/contract";
import { mockLibrary } from "../lib/ipc/mockLibrary";
import { mockSteamOverview } from "../lib/ipc/mockSteam";
import type { ScanJob, ScanRoot } from "../types/discovery";
import type { CandidateEdit, LibrarySnapshot } from "../types/library";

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
          }
        : candidate,
    ),
  };
}

export function createTestApi(
  overrides: Partial<DeckLinkApi> = {},
): DeckLinkApi {
  const api: DeckLinkApi = {
    getAppInfo: async () => ({
      name: "DeckLink",
      version: "0.1.0",
      steamWritesEnabled: false,
    }),
    listLibrary: async () => mockLibrary,
    listSteamTargets: async () => mockSteamOverview,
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
    removeManualCandidate: async () => mockLibrary,
  };

  return { ...api, ...overrides };
}
