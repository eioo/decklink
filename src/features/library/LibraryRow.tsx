import { Button } from "../../components/Button";
import { GameCover } from "../../components/GameCover";
import { Icon } from "../../components/Icon";
import { Select } from "../../components/Select";
import { StatusBadge } from "../../components/StatusBadge";
import type { CandidateArtwork } from "../../types/artwork";
import type { Candidate } from "../../types/library";
import { CandidateSelect } from "./CandidateSelect";
import { engineLabel, kindLabel } from "./libraryFilters";
import { groupTargetLabel } from "./libraryGroups";

type LibraryRowProps = {
  candidate: Candidate;
  targets?: Candidate[];
  artwork?: CandidateArtwork | null;
  selected: boolean;
  onToggle: (candidate: Candidate) => void;
  onTargetChange?: (candidateId: string) => void;
  onEdit: (candidate: Candidate) => void;
};

export function LibraryRow({
  candidate,
  targets = [candidate],
  artwork = null,
  selected,
  onToggle,
  onTargetChange,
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
      {targets.length > 1 && onTargetChange ? (
        <div className="w-44 shrink-0">
          <Select
            controlSize="sm"
            value={candidate.id}
            aria-label={`Launch target for ${candidate.title}`}
            onChange={(event) => onTargetChange(event.target.value)}
          >
            {targets.map((target) => (
              <option key={target.id} value={target.id}>
                {groupTargetLabel(target)}
              </option>
            ))}
          </Select>
        </div>
      ) : null}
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
