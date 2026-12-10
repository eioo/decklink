import { Icon } from "../../components/Icon";
import { statusMeta } from "../../lib/libraryPresentation";
import { isSelectable } from "./libraryFilters";
import type { Candidate } from "../../types/library";

type CandidateSelectProps = {
  candidate: Candidate;
  selected: boolean;
  onToggle: (candidate: Candidate) => void;
};

export function CandidateSelect({
  candidate,
  selected,
  onToggle,
}: CandidateSelectProps) {
  const selectable = isSelectable(candidate);

  return (
    // Selection target: 18px box and 12px check share the 40px control's center.
    <label
      className="relative flex size-10 items-center justify-center rounded-md bg-sunken/90"
      title={
        selectable
          ? undefined
          : `${candidate.title} is not selectable: ${statusMeta[candidate.status].label}`
      }
    >
      <input
        type="checkbox"
        checked={selected}
        disabled={!selectable}
        onChange={() => onToggle(candidate)}
        aria-label={`Select ${candidate.title}`}
        className="peer size-[18px] appearance-none rounded border border-line bg-window checked:border-accent checked:bg-accent disabled:cursor-not-allowed disabled:opacity-40"
      />
      <Icon
        name="check"
        className="pointer-events-none absolute top-1/2 left-1/2 size-3 -translate-x-1/2 -translate-y-1/2 text-accent-ink opacity-0 peer-checked:opacity-100"
        strokeWidth={2.4}
      />
    </label>
  );
}
