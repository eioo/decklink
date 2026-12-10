import type { Candidate } from "../../types/library";
import type { LiveShortcutDraft } from "../../types/steam";

/** Build the Steam shortcut draft for a candidate. */
export function importDraft(candidate: Candidate): LiveShortcutDraft {
  return {
    name: candidate.title,
    executable: candidate.executable,
    startDir: candidate.workingDirectory,
    launchOptions: candidate.launchOptions,
    compatibilityTool:
      candidate.kind === "windows-pe" ? (candidate.compatibilityTool ?? "") : "",
  };
}
