import type {
  AppInfo,
  Candidate,
  CandidateEdit,
  LibrarySnapshot,
} from "../../types/library";
import type {
  DiscoverySnapshot,
  ScanJob,
  ScanProgress,
  ScanRoot,
} from "../../types/discovery";
import type { SteamOverview } from "../../types/steam";
import type { DeckLinkApi } from "./contract";
import { mockLibrary } from "./mockLibrary";
import { mockSteamOverview } from "./mockSteam";

const MOCK_LATENCY_MS = 220;
const MOCK_SCAN_DURATION_MS = 900;

const initialRoots: ScanRoot[] = [
  { id: "/home/deck/Games", path: "/home/deck/Games" },
];

const emptyProgress: ScanProgress = {
  directoriesVisited: 0,
  entriesVisited: 0,
  filesInspected: 0,
  candidatesFound: 0,
  elapsedMs: 0,
};

type MockScan = {
  jobId: string;
  startedAt: number;
  cancelRequested: boolean;
  rootIds: string[];
};

function delay(ms: number): Promise<void> {
  return new Promise((resolve) => {
    window.setTimeout(resolve, ms);
  });
}

function snapshotFor(
  rootIds: string[],
  cancelled: boolean,
  candidates: Candidate[],
): DiscoverySnapshot {
  return {
    scannedAt: new Date().toISOString(),
    rootIds,
    candidates,
    warnings: [
      "Preview discovery data: no local folders or executables were read.",
    ],
    truncated: false,
    cancelled,
    stats: {
      directoriesVisited: 8,
      entriesVisited: 42,
      filesInspected: 18,
      candidatesFound: candidates.length,
      elapsedMs: MOCK_SCAN_DURATION_MS,
    },
  };
}

function kindForPath(path: string): Candidate["kind"] {
  return path.toLocaleLowerCase().endsWith(".exe")
    ? "windows-pe"
    : "linux-elf";
}

function manualCandidate(path: string): Candidate {
  const name = path.split(/[\\/]/).pop() ?? "Manual game";
  const stem = name.replace(/\.[^.]+$/, "");
  const separator = Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\"));
  return {
    id: path,
    rootId: "manual",
    title: stem.length > 0 ? stem : name,
    executable: path,
    workingDirectory: separator > 0 ? path.slice(0, separator) : "/",
    kind: kindForPath(path),
    confidence: "high",
    reasons: ["Manually selected executable"],
    status: "discovered",
    launchOptions: "",
    manual: true,
  };
}

export function createMockApi(): DeckLinkApi {
  let roots = structuredClone(initialRoots);
  let library = structuredClone(mockLibrary);
  let scan: MockScan | null = null;
  let sequence = 1;

  function scanJob(cancelled: boolean): ScanJob {
    const elapsed = scan ? Date.now() - scan.startedAt : 0;
    const finished = cancelled || elapsed >= MOCK_SCAN_DURATION_MS;
    const ratio = Math.min(1, elapsed / MOCK_SCAN_DURATION_MS);
    const snapshot = finished
      ? snapshotFor(scan?.rootIds ?? [], cancelled, structuredClone(library.candidates))
      : null;

    return {
      jobId: scan?.jobId ?? "mock-scan",
      state: finished ? (cancelled ? "cancelled" : "completed") : "running",
      progress: {
        directoriesVisited: Math.round(8 * ratio),
        entriesVisited: Math.round(42 * ratio),
        filesInspected: Math.round(18 * ratio),
        candidatesFound: Math.round(mockLibrary.candidates.length * ratio),
        elapsedMs: elapsed,
      },
      snapshot,
      error: null,
    };
  }

  return {
    async getAppInfo(): Promise<AppInfo> {
      await delay(MOCK_LATENCY_MS);
      return {
        name: "DeckLink",
        version: "0.1.0",
        steamWritesEnabled: false,
      };
    },

    async listLibrary(): Promise<LibrarySnapshot> {
      await delay(MOCK_LATENCY_MS);
      return structuredClone(library);
    },

    async listSteamTargets(): Promise<SteamOverview> {
      await delay(MOCK_LATENCY_MS);
      return structuredClone(mockSteamOverview);
    },

    async chooseScanFolder(): Promise<string | null> {
      await delay(MOCK_LATENCY_MS);
      return "/home/deck/SDCard/Games";
    },

    async chooseExecutable(): Promise<string | null> {
      await delay(MOCK_LATENCY_MS);
      return "/home/deck/Games/Manual/Manual.exe";
    },

    async listScanRoots(): Promise<ScanRoot[]> {
      await delay(MOCK_LATENCY_MS);
      return structuredClone(roots);
    },

    async addScanRoot(path: string): Promise<ScanRoot[]> {
      await delay(MOCK_LATENCY_MS);
      if (!roots.some((root) => root.id === path)) {
        roots = [...roots, { id: path, path }];
      }
      return structuredClone(roots);
    },

    async removeScanRoot(id: string): Promise<ScanRoot[]> {
      await delay(MOCK_LATENCY_MS);
      roots = roots.filter((root) => root.id !== id);
      return structuredClone(roots);
    },

    async startScan(rootIds?: string[]): Promise<ScanJob> {
      const selected = rootIds ?? roots.map((root) => root.id);
      if (selected.length === 0) {
        throw new Error("Add and approve a folder before scanning.");
      }

      scan = {
        jobId: `mock-scan-${sequence++}`,
        startedAt: Date.now(),
        cancelRequested: false,
        rootIds: selected,
      };
      return {
        jobId: scan.jobId,
        state: "running",
        progress: { ...emptyProgress },
        snapshot: null,
        error: null,
      };
    },

    async getScanStatus(jobId: string): Promise<ScanJob> {
      await delay(40);
      if (!scan || scan.jobId !== jobId) {
        throw new Error("The scan job is no longer available.");
      }
      return scanJob(scan.cancelRequested);
    },

    async cancelScan(jobId: string): Promise<void> {
      if (scan?.jobId === jobId) {
        scan.cancelRequested = true;
      }
    },

    async addManualExecutable(path: string): Promise<LibrarySnapshot> {
      await delay(MOCK_LATENCY_MS);
      if (library.candidates.some((candidate) => candidate.id === path)) {
        throw new Error("This executable is already in the library.");
      }
      library = {
        ...library,
        candidates: [...library.candidates, manualCandidate(path)],
      };
      return structuredClone(library);
    },

    async updateCandidate(edit: CandidateEdit): Promise<LibrarySnapshot> {
      await delay(MOCK_LATENCY_MS);
      const candidate = library.candidates.find(
        (value) => value.id === edit.id,
      );
      if (!candidate) {
        throw new Error("The candidate is no longer in the library.");
      }
      library = {
        ...library,
        candidates: library.candidates.map((value) =>
          value.id === edit.id
            ? {
                ...value,
                title: edit.title.trim(),
                executable: edit.executable.trim(),
                workingDirectory: edit.workingDirectory.trim(),
                launchOptions: edit.launchOptions.trim(),
                kind: kindForPath(edit.executable.trim()),
              }
            : value,
        ),
      };
      return structuredClone(library);
    },

    async removeManualCandidate(id: string): Promise<LibrarySnapshot> {
      await delay(MOCK_LATENCY_MS);
      const candidate = library.candidates.find((value) => value.id === id);
      if (!candidate?.manual) {
        throw new Error("This candidate was not selected manually.");
      }
      library = {
        ...library,
        candidates: library.candidates.filter((value) => value.id !== id),
      };
      return structuredClone(library);
    },
  };
}
