import type { DeckLinkApi } from "../lib/ipc/contract";
import { createMockApi } from "../lib/ipc/mock";
import { mockLibrary } from "../lib/ipc/mockLibrary";
import type { ScanJob, ScanRoot } from "../types/discovery";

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

/**
 * Start from the browser-preview implementation and override only what a test
 * needs. Tests exercise one behaviour at a time instead of maintaining a second
 * copy of the whole IPC surface.
 */
export function createTestApi(
  overrides: Partial<DeckLinkApi> = {},
): DeckLinkApi {
  return {
    ...createMockApi({ latencyMs: 0 }),
    // The preview scan advances over real time; tests need a finished job so
    // they do not depend on the clock.
    startScan: async () => completedScan,
    getScanStatus: async () => completedScan,
    cancelScan: async () => {},
    ...overrides,
  };
}
