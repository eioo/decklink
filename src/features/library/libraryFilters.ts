import type {
  Candidate,
  CandidateStatus,
  Engine,
  ExecutableRole,
} from "../../types/library";

export type LibraryFilter = "all" | "new" | "in-steam" | "attention";

export const libraryFilters: ReadonlyArray<{
  id: LibraryFilter;
  label: string;
}> = [
  { id: "all", label: "All" },
  { id: "new", label: "New" },
  { id: "in-steam", label: "In Steam" },
  { id: "attention", label: "Needs attention" },
];

export function isSelectable(candidate: Candidate): boolean {
  return candidate.status === "discovered";
}

export function filterCandidates(
  candidates: readonly Candidate[],
  query: string,
  filter: LibraryFilter,
): Candidate[] {
  const needle = query.trim().toLocaleLowerCase();

  return candidates.filter((candidate) => {
    if (filter === "new" && candidate.status !== "discovered") {
      return false;
    }
    if (filter === "in-steam" && candidate.status !== "in-steam") {
      return false;
    }
    if (
      filter === "attention" &&
      candidate.status !== "conflict" &&
      candidate.status !== "unavailable"
    ) {
      return false;
    }
    if (needle.length === 0) {
      return true;
    }

    return (
      candidate.title.toLocaleLowerCase().includes(needle) ||
      candidate.executable.toLocaleLowerCase().includes(needle) ||
      candidate.workingDirectory.toLocaleLowerCase().includes(needle)
    );
  });
}

export function toggleSelection(
  selected: ReadonlySet<string>,
  candidate: Candidate,
): Set<string> {
  const next = new Set(selected);
  if (!isSelectable(candidate)) {
    return next;
  }
  if (next.has(candidate.id)) {
    next.delete(candidate.id);
  } else {
    next.add(candidate.id);
  }
  return next;
}

export const statusMeta: Record<
  CandidateStatus,
  { label: string; description: string; tone: string }
> = {
  discovered: {
    label: "New",
    description: "Ready to review for import",
    tone: "text-accent",
  },
  "in-steam": {
    label: "In Steam",
    description: "Already exists as a non-Steam shortcut",
    tone: "text-success",
  },
  conflict: {
    label: "Needs review",
    description:
      "A Steam shortcut already uses this display name; choose another title or update the existing shortcut",
    tone: "text-warning",
  },
  unavailable: {
    label: "Unavailable",
    description: "The executable or its working directory is not currently readable",
    tone: "text-danger",
  },
};

export const kindLabel: Record<Candidate["kind"], string> = {
  "windows-pe": "Windows",
  "linux-elf": "Linux",
  appimage: "AppImage",
  script: "Script",
};

export const engineLabel: Record<Engine, string> = {
  unity: "Unity",
  unreal: "Unreal",
  godot: "Godot",
  "game-maker": "GameMaker",
  "rpg-maker": "RPG Maker",
  "ren-py": "Ren'Py",
  source: "Source",
  "mono-game": "MonoGame",
  java: "Java",
  native: "Native",
  unknown: "Unknown engine",
};

export const roleLabel: Record<ExecutableRole, string> = {
  "game-binary": "Game binary",
  "bootstrap-launcher": "Bootstrap",
  "game-launcher": "Launcher",
  "alternative-edition": "Alternative",
  "configuration-tool": "Configuration",
  editor: "Editor",
  "modding-tool": "Modding tool",
  runtime: "Runtime",
  installer: "Installer",
  uninstaller: "Uninstaller",
  "crash-reporter": "Crash reporter",
  updater: "Updater",
  "dedicated-server": "Server",
  unknown: "Unknown role",
};
