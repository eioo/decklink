import { describe, expect, it } from "vitest";
import type { Candidate } from "../../types/library";
import { buildLibraryGroups, filterGroups } from "./libraryGroups";
import {
  isSelectable,
  matchesCandidateQuery,
  matchesLibraryFilter,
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
    reasons: [],
    status: "conflict",
    launchOptions: "",
    compatibilityTool: null,
    manual: false,
  },
];

describe("library filtering", () => {
  it("matches titles and paths case-insensitively, including Unicode", () => {
    expect(matchesCandidateQuery(candidates[0]!, "ünïcode")).toBe(true);
    expect(matchesCandidateQuery(candidates[2]!, "game.exe")).toBe(true);
    expect(matchesCandidateQuery(candidates[1]!, "/games/installed")).toBe(true);
    expect(matchesCandidateQuery(candidates[0]!, "installed")).toBe(false);
  });

  it("classifies library status", () => {
    expect(matchesLibraryFilter(candidates[0]!, "new")).toBe(true);
    expect(matchesLibraryFilter(candidates[1]!, "in-steam")).toBe(true);
    expect(matchesLibraryFilter(candidates[2]!, "conflict")).toBe(true);
    const unavailable = { ...candidates[2]!, status: "unavailable" as const };
    expect(matchesLibraryFilter(unavailable, "all")).toBe(true);
    expect(matchesLibraryFilter(unavailable, "new")).toBe(false);
  });

  it("filters the production group view by status and query", () => {
    const groups = buildLibraryGroups([], candidates, {}, false);

    expect(filterGroups(groups, "", "new").map((group) => group.title)).toEqual([
      "Ünïcode Quest",
    ]);
    expect(
      filterGroups(groups, "", "in-steam").map((group) => group.title),
    ).toEqual(["Already Installed"]);
    expect(
      filterGroups(groups, "", "conflict").map((group) => group.title),
    ).toEqual(["Needs Review"]);
    expect(
      filterGroups(groups, "installed", "all").map((group) => group.title),
    ).toEqual(["Already Installed"]);
    expect(filterGroups(groups, "ünïcode", "all")).toHaveLength(1);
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
