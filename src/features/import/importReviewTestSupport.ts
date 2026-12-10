import { mockLibrary } from "../../lib/ipc/mockLibrary";
import type { CandidateArtwork } from "../../types/artwork";
import type { Candidate } from "../../types/library";
import type {
  LiveShortcut,
  OfflineImportPlan,
  ShortcutDraft,
  SteamLiveStatus,
} from "../../types/steam";

export function mockCandidate(id: string): Candidate {
  const value = mockLibrary.candidates.find((candidate) => candidate.id === id);
  if (!value) {
    throw new Error(`Missing fixture candidate ${id}`);
  }
  return value;
}

export const aster = mockCandidate("candidate-aster");
export const lanternfall = mockCandidate("candidate-lanternfall");

export function artworkMap(
  entries: Array<[string, CandidateArtwork]>,
): ReadonlyMap<string, CandidateArtwork> {
  return new Map(entries);
}

export function liveShortcutFor(
  candidate: Candidate,
  overrides: Partial<LiveShortcut> = {},
): LiveShortcut {
  return {
    appId: 7,
    appName: candidate.title,
    executable: candidate.executable,
    storedExecutable: `"${candidate.executable}"`,
    startDir: candidate.workingDirectory,
    launchOptions: "",
    shortcutPath: "",
    ...overrides,
  };
}

export const offlineStatus: SteamLiveStatus = {
  mode: "offline",
  steamRunning: false,
  debuggingEnabled: false,
  endpoint: null,
  targetTitle: null,
  capabilities: null,
  warnings: [],
  message: "Steam is not running.",
};

export function offlinePlan(
  drafts: ShortcutDraft[],
  skipped: OfflineImportPlan["skipped"] = [],
): OfflineImportPlan {
  return {
    targetPath: "/home/deck/.local/share/Steam/userdata/1/config/shortcuts.vdf",
    expectedFingerprint: "offline-plan",
    shortcuts: drafts.map((draft, index) => ({
      name: draft.name,
      executable: draft.executable,
      startDir: draft.startDir,
      launchOptions: draft.launchOptions,
      storedExecutable: `"${draft.executable}"`,
      appId: 100 + index,
      candidateId: draft.candidateId ?? "",
    })),
    skipped,
    warnings: [],
  };
}
