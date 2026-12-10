import { describe, expect, it } from "vitest";
import { mockLibrary } from "../../lib/ipc/mockLibrary";
import type { Candidate } from "../../types/library";
import type { LiveShortcut, OfflineSkippedShortcut } from "../../types/steam";
import { duplicateFor, offlineDuplicateFor } from "./duplicates";

function candidate(id: string, overrides: Partial<Candidate> = {}): Candidate {
  const value = mockLibrary.candidates.find((item) => item.id === id);
  if (!value) {
    throw new Error(`Missing fixture candidate ${id}`);
  }
  return { ...value, ...overrides };
}

function liveShortcut(overrides: Partial<LiveShortcut> = {}): LiveShortcut {
  return {
    appId: 7,
    appName: "Something else",
    executable: "/home/deck/Games/Other.exe",
    storedExecutable: '"/home/deck/Games/Other.exe"',
    startDir: "/home/deck/Games",
    launchOptions: "",
    shortcutPath: "",
    ...overrides,
  };
}

describe("duplicateFor", () => {
  it("finds a live executable through the shared identity key", () => {
    const aster = candidate("candidate-aster", {
      executable: "/home/deck/Games/Aster.EXE",
    });
    const shortcut = liveShortcut({
      executable: '"/home/deck/games/aster.exe"',
    });

    expect(duplicateFor(aster, [shortcut])).toEqual({
      kind: "executable",
      shortcut,
    });
  });

  it("falls back to a display-name conflict when the executable differs", () => {
    const aster = candidate("candidate-aster");
    const shortcut = liveShortcut({
      appName: `  ${aster.title.toUpperCase()} `,
    });

    expect(duplicateFor(aster, [shortcut])).toEqual({
      kind: "name",
      shortcut,
    });
  });

  it("returns null when neither key matches", () => {
    const aster = candidate("candidate-aster");

    expect(duplicateFor(aster, [liveShortcut()])).toBeNull();
  });
});

describe("offlineDuplicateFor", () => {
  const aster = candidate("candidate-aster");

  function skipped(
    reason: OfflineSkippedShortcut["reason"],
    overrides: Partial<OfflineSkippedShortcut> = {},
  ): OfflineSkippedShortcut {
    return {
      name: aster.title,
      executable: aster.executable,
      reason,
      ...overrides,
    };
  }

  it.each([
    ["already_in_steam", "executable"],
    ["name_conflict", "name"],
    ["app_id_collision", "conflict"],
    ["duplicate_in_plan", "conflict"],
  ] as const)("maps %s to a %s duplicate", (reason, kind) => {
    expect(offlineDuplicateFor(aster, [skipped(reason)])).toEqual({
      kind,
      shortcut: null,
    });
  });

  it("matches a skipped title even when the executable differs", () => {
    expect(
      offlineDuplicateFor(aster, [
        skipped("name_conflict", {
          executable: "/home/deck/Games/Different.exe",
        }),
      ]),
    ).toEqual({ kind: "name", shortcut: null });
  });

  it("returns null when no skipped shortcut matches", () => {
    expect(
      offlineDuplicateFor(aster, [
        skipped("already_in_steam", {
          name: "Other",
          executable: "/home/deck/Games/Other.exe",
        }),
      ]),
    ).toBeNull();
  });
});
