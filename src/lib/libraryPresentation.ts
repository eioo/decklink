import type {
  Candidate,
  CandidateStatus,
  Engine,
  ExecutableRole,
} from "../types/library";

/** Neutral display copy shared by Library, import and report surfaces. */
export const statusMeta: Record<
  CandidateStatus,
  { label: string; description: string; tone: string }
> = {
  discovered: {
    label: "Not imported",
    description: "Ready to review for import",
    tone: "text-fg-muted",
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

export const libraryStatusMeta: Record<
  CandidateStatus,
  { label: string; tone: string; description: string }
> = {
  discovered: {
    label: "Not imported",
    tone: "text-fg-muted",
    description: "Ready to review for Steam import",
  },
  "in-steam": {
    label: "In Steam",
    tone: "text-success",
    description: "Already exists as a non-Steam shortcut",
  },
  conflict: {
    label: "Steam name conflict",
    tone: "text-warning",
    description:
      "A Steam shortcut already uses this display name; review the title before import",
  },
  unavailable: {
    label: "Executable unavailable",
    tone: "text-danger",
    description: "The executable or its working directory is not readable",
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
