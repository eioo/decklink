import { describe, expect, it } from "vitest";
import type { Candidate } from "../../types/library";
import {
  filterCandidates,
  isSelectable,
  toggleSelection,
} from "./libraryFilters";

const candidates: Candidate[] = [
  {
    id: "one",
    rootId: "root",
    title: "Ünïcode Quest",
    executable: "/games/Ünïcode Quest/Spiel.exe",
    workingDirectory: "/games/Ünïcode Quest",
    kind: "windows-pe",
    confidence: "high",
    reasons: [],
    status: "discovered",
    launchOptions: "",
    compatibilityTool: null,
    manual: false,
  },
  {
    id: "two",
    rootId: "root",
    title: "Already Installed",
    executable: "/games/installed/game",
    workingDirectory: "/games/installed",
    kind: "linux-elf",
    confidence: "high",
    reasons: [],
    status: "in-steam",
    launchOptions: "",
    compatibilityTool: null,
    manual: false,
  },
  {
    id: "three",
    rootId: "root",
    title: "Needs Review",
    executable: "/games/review/Game.exe",
    workingDirectory: "/games/review",
    kind: "windows-pe",
    confidence: "low",
    reasons: [],
    status: "conflict",
    launchOptions: "",
    compatibilityTool: null,
    manual: false,
  },
];

describe("filterCandidates", () => {
  it("matches titles and paths case-insensitively, including Unicode", () => {
    expect(filterCandidates(candidates, "ünïcode", "all")).toHaveLength(1);
    expect(filterCandidates(candidates, "GAME.EXE", "all")).toHaveLength(1);
    expect(filterCandidates(candidates, "/games/installed", "all")).toHaveLength(
      1,
    );
  });

  it("filters by library status", () => {
    expect(filterCandidates(candidates, "", "new")).toEqual([candidates[0]]);
    expect(filterCandidates(candidates, "", "in-steam")).toEqual([
      candidates[1],
    ]);
    expect(filterCandidates(candidates, "", "attention")).toEqual([
      candidates[2],
    ]);
  });
});

describe("selection", () => {
  it("only selects importable candidates", () => {
    expect(isSelectable(candidates[0]!)).toBe(true);
    expect(isSelectable(candidates[1]!)).toBe(false);

    const first = toggleSelection(new Set(), candidates[0]!);
    expect(first).toEqual(new Set(["one"]));

    const ignored = toggleSelection(first, candidates[1]!);
    expect(ignored).toEqual(first);

    const removed = toggleSelection(first, candidates[0]!);
    expect(removed.size).toBe(0);
  });
});
