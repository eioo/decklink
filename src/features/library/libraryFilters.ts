import type { CandidateArtwork } from "../../types/artwork";
import type { Candidate } from "../../types/library";

export type LibraryFilter = "all" | "new" | "in-steam" | "conflict";

export const libraryFilters: ReadonlyArray<{
  id: LibraryFilter;
  label: string;
}> = [
  { id: "all", label: "All games" },
  { id: "new", label: "Not imported" },
  { id: "in-steam", label: "In Steam" },
  { id: "conflict", label: "Steam name conflict" },
];

export function hasNoSavedArtwork(artwork: CandidateArtwork | undefined): boolean {
  return !artwork?.choices.length;
}

export function isSelectable(candidate: Candidate): boolean {
  return candidate.status === "discovered";
}

export function matchesLibraryFilter(
  candidate: Candidate,
  filter: LibraryFilter,
): boolean {
  switch (filter) {
    case "all":
      return true;
    case "new":
      return isSelectable(candidate);
    default:
      return candidate.status === filter;
  }
}

/** `needle` must already be trimmed and lower-cased. */
export function matchesCandidateQuery(
  candidate: Candidate,
  needle: string,
): boolean {
  return (
    candidate.title.toLocaleLowerCase().includes(needle) ||
    candidate.executable.toLocaleLowerCase().includes(needle) ||
    candidate.workingDirectory.toLocaleLowerCase().includes(needle)
  );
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
