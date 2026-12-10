import type { LibrarySnapshot } from "../../types/library";

/**
 * Older preview fixtures and development snapshots can omit arrays that the
 * Rust commands always serialize. Accept that wire shape at the boundary, then
 * expose the complete `LibrarySnapshot` contract to the rest of the app.
 */
export type LibrarySnapshotWire = Omit<
  LibrarySnapshot,
  "installations" | "shortcuts" | "shortcutMatches"
> & {
  installations?: LibrarySnapshot["installations"];
  shortcuts?: LibrarySnapshot["shortcuts"];
  shortcutMatches?: LibrarySnapshot["shortcutMatches"];
};

export function normalizeLibrarySnapshot(
  snapshot: LibrarySnapshotWire,
): LibrarySnapshot {
  return {
    ...snapshot,
    installations: snapshot.installations ?? [],
    shortcuts: snapshot.shortcuts ?? [],
    shortcutMatches: snapshot.shortcutMatches ?? [],
  };
}
