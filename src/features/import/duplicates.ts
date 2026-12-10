import { executableKey, titleKey } from "../../lib/identity";
import type { Candidate } from "../../types/library";
import type {
  LiveShortcut,
  OfflineSkippedShortcut,
} from "../../types/steam";

export type DuplicateKind = "executable" | "name" | "conflict";

export type Duplicate = {
  kind: DuplicateKind;
  shortcut: LiveShortcut | null;
};

export function duplicateFor(
  candidate: Candidate,
  shortcuts: readonly LiveShortcut[],
): Duplicate | null {
  const executable = executableKey(candidate.executable);
  const executableMatch = shortcuts.find(
    (shortcut) => executableKey(shortcut.executable) === executable,
  );
  if (executableMatch) {
    return { kind: "executable", shortcut: executableMatch };
  }

  const name = titleKey(candidate.title);
  const nameMatch = shortcuts.find(
    (shortcut) => titleKey(shortcut.appName) === name,
  );
  return nameMatch ? { kind: "name", shortcut: nameMatch } : null;
}

export function offlineDuplicateFor(
  candidate: Candidate,
  skipped: readonly OfflineSkippedShortcut[],
): Duplicate | null {
  const executable = executableKey(candidate.executable);
  const match = skipped.find(
    (shortcut) =>
      executableKey(shortcut.executable) === executable ||
      titleKey(shortcut.name) === titleKey(candidate.title),
  );
  if (!match) {
    return null;
  }
  let kind: DuplicateKind;
  switch (match.reason) {
    case "already_in_steam":
      kind = "executable";
      break;
    case "name_conflict":
      kind = "name";
      break;
    case "app_id_collision":
    case "duplicate_in_plan":
      kind = "conflict";
      break;
  }
  return { kind, shortcut: null };
}
