import { executableKey } from "../../lib/identity";
import type { Candidate } from "../../types/library";
import type { LiveShortcut, LiveShortcutUpdate, ShortcutDraft } from "../../types/steam";

/** Build the Steam shortcut draft for a candidate. */
export function importDraft(
  candidate: Candidate,
  updateExisting = false,
): ShortcutDraft {
  return {
    name: candidate.title,
    executable: candidate.executable,
    startDir: candidate.workingDirectory,
    launchOptions: candidate.launchOptions,
    compatibilityTool:
      candidate.kind === "windows-pe" ? (candidate.compatibilityTool ?? "") : "",
    candidateId: candidate.id,
    ...(updateExisting ? { updateExisting: true } : {}),
  };
}

/** Build an update for the existing shortcut that already uses this executable. */
export function shortcutUpdateDraft(
  candidate: Candidate,
  shortcut: LiveShortcut,
): LiveShortcutUpdate {
  const draft = importDraft(candidate);
  return {
    appId: shortcut.appId,
    expectedName: shortcut.appName,
    name: draft.name,
    executable: draft.executable,
    startDir: draft.startDir,
    launchOptions: draft.launchOptions,
    compatibilityTool: draft.compatibilityTool,
  };
}

function normalizedDirectory(value: string): string {
  return value.trim().replace(/[\\/]+$/, "");
}

/** True when the saved DeckLink details differ from the existing Steam entry. */
export function shortcutNeedsUpdate(
  candidate: Candidate,
  shortcut: LiveShortcut,
): boolean {
  return (
    candidate.title.trim() !== shortcut.appName.trim() ||
    executableKey(candidate.executable) !==
      executableKey(shortcut.executable) ||
    normalizedDirectory(candidate.workingDirectory) !==
      normalizedDirectory(shortcut.startDir) ||
    candidate.launchOptions.trim() !== shortcut.launchOptions.trim()
  );
}
