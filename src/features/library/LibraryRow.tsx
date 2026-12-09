import { Button } from "../../components/Button";
import { GameCover } from "../../components/GameCover";
import { Icon } from "../../components/Icon";
import { StatusBadge } from "../../components/StatusBadge";
import type { CandidateArtwork } from "../../types/artwork";
import type { Candidate } from "../../types/library";
import { CandidateSelect } from "./CandidateSelect";
import { engineLabel, kindLabel } from "./libraryFilters";

type LibraryRowProps = {
  candidate: Candidate;
  artwork?: CandidateArtwork | null;
  selected: boolean;
  onToggle: (candidate: Candidate) => void;
  onEdit: (candidate: Candidate) => void;
};

export function LibraryRow({
  candidate,
  artwork = null,
  selected,
  onToggle,
  onEdit,
}: LibraryRowProps) {
  return (
    <li
      className={`flex items-center gap-3 border-b border-line-subtle px-3 py-2 last:border-b-0 ${
        selected ? "bg-accent/10" : "hover:bg-raised/40"
      }`}
    >
      <CandidateSelect
        candidate={candidate}
        selected={selected}
        onToggle={onToggle}
      />
      <div className="w-8 shrink-0 overflow-hidden rounded border border-line bg-sunken">
        <GameCover candidate={candidate} artwork={artwork} compact />
      </div>
      <div className="min-w-0 flex-1">
        <h2 className="truncate text-[13px] font-semibold text-fg">
          {candidate.title}
        </h2>
        <p className="mt-0.5 flex flex-wrap items-center gap-1.5 text-[11px] text-fg-muted">
          <span>{kindLabel[candidate.kind]}</span>
          {candidate.engine && candidate.engine !== "unknown" ? (
            <span>{engineLabel[candidate.engine]}</span>
          ) : null}
          <StatusBadge status={candidate.status} />
          {candidate.recommended ? (
            <span className="text-accent">Recommended</span>
          ) : null}
        </p>
      </div>
      <Button
        variant="ghost"
        iconOnly
        onClick={() => onEdit(candidate)}
        aria-label={`Edit ${candidate.title}`}
        title={`Edit ${candidate.title}`}
      >
        <Icon name="pencil" className="size-4" />
      </Button>
    </li>
  );
}
