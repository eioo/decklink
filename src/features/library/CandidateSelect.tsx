import { Icon } from "../../components/Icon";
import { libraryStatusMeta } from "../../lib/libraryPresentation";
import { isSelectable } from "./libraryFilters";
import type { Candidate } from "../../types/library";

type CandidateSelectProps = {
  candidate: Candidate;
  selected: boolean;
  onToggle: (candidate: Candidate) => void;
  className?: string;
};

export function CandidateSelect({
  candidate,
  selected,
  onToggle,
  className = "",
}: CandidateSelectProps) {
  const selectable = isSelectable(candidate);

  return (
    <label
      className={`relative flex size-10 items-center justify-center ${className}`}
      title={
        selectable
          ? undefined
          : `${candidate.title} is not importable: ${libraryStatusMeta[candidate.status].label}`
      }
    >
      <input
        type="checkbox"
        checked={selected}
        disabled={!selectable}
        onChange={() => onToggle(candidate)}
        aria-label={`Select ${candidate.title}`}
        className="peer size-7 appearance-none rounded-md border border-fg/35 bg-window/85 shadow-sm checked:border-accent checked:bg-accent disabled:cursor-not-allowed disabled:opacity-40"
      />
      <Icon
        name="check"
        className="pointer-events-none absolute top-1/2 left-1/2 size-[18px] -translate-x-1/2 -translate-y-1/2 text-fg opacity-0 peer-checked:opacity-100"
        strokeWidth={2.8}
      />
    </label>
  );
}
