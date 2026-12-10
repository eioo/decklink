import type { DeckLinkApi } from "../../lib/ipc/contract";
import { mockLibrary } from "../../lib/ipc/mockLibrary";
import { createTestApi } from "../../test/api";
import type { Candidate, LibrarySnapshot } from "../../types/library";
import type { LiveShortcut, LiveShortcutList } from "../../types/steam";

export function apiWith(
  listLibrary: () => Promise<LibrarySnapshot> = async () => mockLibrary,
): DeckLinkApi {
  return createTestApi({ listLibrary });
}

export function mockCandidate(id: string): Candidate {
  const value = mockLibrary.candidates.find((candidate) => candidate.id === id);
  if (!value) {
    throw new Error(`Missing fixture candidate ${id}`);
  }
  return value;
}

export function candidateWith(
  overrides: Partial<Candidate> & Pick<Candidate, "id">,
): Candidate {
  return { ...mockCandidate("candidate-aster"), ...overrides };
}

export function libraryWithCandidate(
  candidate: Candidate,
  installationId = "aster",
): LibrarySnapshot {
  return {
    ...mockLibrary,
    candidates: [...mockLibrary.candidates, candidate],
    installations: mockLibrary.installations.map((installation) =>
      installation.id === installationId
        ? {
            ...installation,
            targets: [...installation.targets, candidate.id],
          }
        : installation,
    ),
  };
}

export function liveShortcut(
  overrides: Partial<LiveShortcut> = {},
): LiveShortcut {
  const executable =
    overrides.executable ?? "/home/deck/Games/Aster/Aster.exe";
  return {
    appId: 7,
    appName: "Aster",
    startDir: "/home/deck/Games/Aster",
    launchOptions: "",
    shortcutPath: "",
    ...overrides,
    executable,
    storedExecutable: overrides.storedExecutable ?? `"${executable}"`,
  };
}

export function liveShortcutList(
  shortcuts: LiveShortcut[] = [liveShortcut()],
): LiveShortcutList {
  return {
    endpoint: "http://127.0.0.1:8080",
    targetTitle: "SharedJSContext",
    shortcuts,
    warnings: [],
  };
}
