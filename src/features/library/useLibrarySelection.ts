import { useMemo, useState } from "react";
import type { Candidate } from "../../types/library";
import { isSelectable, toggleSelection } from "./libraryFilters";
import { selectableGroupTarget, type LibraryGroup } from "./libraryGroups";

function pruneSelection(
  selected: ReadonlySet<string>,
  candidates: readonly Candidate[],
): ReadonlySet<string> {
  if (selected.size === 0) {
    return selected;
  }
  const selectableIds = new Set(
    candidates.filter(isSelectable).map((candidate) => candidate.id),
  );
  const next = new Set<string>();
  let pruned = false;
  for (const id of selected) {
    if (selectableIds.has(id)) {
      next.add(id);
    } else {
      pruned = true;
    }
  }
  return pruned ? next : selected;
}

export function useLibrarySelection(
  candidates: readonly Candidate[],
  visibleGroups: readonly LibraryGroup[],
) {
  const [selectionMode, setSelectionMode] = useState(false);
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set());
  const [selectionCandidates, setSelectionCandidates] =
    useState(candidates);

  // Drop remembered ids as soon as their candidate disappears or stops being
  // selectable, so a stale selection cannot keep Review import enabled.
  if (selectionCandidates !== candidates) {
    setSelectionCandidates(candidates);
    setSelected((previous) => pruneSelection(previous, candidates));
  }

  const selectedCandidates = useMemo(
    () =>
      candidates.filter(
        (candidate) => selected.has(candidate.id) && isSelectable(candidate),
      ),
    [candidates, selected],
  );
  const visibleSelectable = useMemo(
    () =>
      visibleGroups
        .map(selectableGroupTarget)
        .filter((candidate): candidate is Candidate => candidate !== null),
    [visibleGroups],
  );
  const visibleSelectableIds = useMemo(
    () => new Set(visibleSelectable.map((candidate) => candidate.id)),
    [visibleSelectable],
  );
  const hiddenSelectedCount = selectedCandidates.filter(
    (candidate) => !visibleSelectableIds.has(candidate.id),
  ).length;
  const allVisibleSelected =
    visibleSelectable.length > 0 &&
    visibleSelectable.every((candidate) => selected.has(candidate.id));

  function toggle(candidate: Candidate) {
    setSelected((previous) => toggleSelection(previous, candidate));
  }

  function cancelSelectionMode() {
    setSelectionMode(false);
    setSelected(new Set());
  }

  function selectVisible() {
    setSelected((previous) => {
      const next = new Set(previous);
      for (const candidate of visibleSelectable) {
        if (allVisibleSelected) {
          next.delete(candidate.id);
        } else {
          next.add(candidate.id);
        }
      }
      return next;
    });
  }

  function selectUnimported() {
    setSelected(
      new Set(
        candidates.filter(isSelectable).map((candidate) => candidate.id),
      ),
    );
  }

  return {
    selectionMode,
    setSelectionMode,
    selected,
    setSelected,
    selectedCandidates,
    visibleSelectable,
    hiddenSelectedCount,
    allVisibleSelected,
    toggle,
    cancelSelectionMode,
    selectVisible,
    selectUnimported,
    clearSelection: () => setSelected(new Set()),
  };
}
