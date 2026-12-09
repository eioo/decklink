import { GameCover } from "../../components/GameCover";
import { Icon } from "../../components/Icon";
import { Select } from "../../components/Select";
import { StatusBadge } from "../../components/StatusBadge";
import type { Candidate } from "../../types/library";
import type { CandidateArtwork } from "../../types/artwork";
import { CandidateSelect } from "./CandidateSelect";
import { engineLabel, isSelectable, kindLabel } from "./libraryFilters";
import { groupTargetLabel } from "./libraryGroups";

type LibraryCardProps = {
  candidate: Candidate;
  targets?: Candidate[];
  artwork?: CandidateArtwork | null;
  selected: boolean;
  onToggle: (candidate: Candidate) => void;
  onTargetChange?: (candidateId: string) => void;
  onEdit: (candidate: Candidate) => void;
};

export function LibraryCard({
  candidate,
  targets = [candidate],
  artwork = null,
  selected,
  onToggle,
  onTargetChange,
  onEdit,
}: LibraryCardProps) {
  const selectable = isSelectable(candidate);

  return (
    <article
      aria-label={candidate.title}
      className="group min-w-0"
      onClick={(event) => {
        if (!selectable) return;
        if (window.getSelection()?.toString()) return;
        const target = event.target as HTMLElement;
        if (target.closest("button, a, input, label, select")) return;
        onToggle(candidate);
      }}
    >
      <div
        className={`relative overflow-hidden rounded-md border bg-sunken transition-colors ${
          selected ? "border-accent" : "border-line hover:border-line-hover"
        }`}
      >
        <GameCover candidate={candidate} artwork={artwork} />
        <div className="absolute top-0 left-0">
          <CandidateSelect
            candidate={candidate}
            selected={selected}
            onToggle={onToggle}
          />
        </div>
        {/* Paired control: centered 20px glyph on the selection control's ground */}
        <button
          type="button"
          onClick={() => onEdit(candidate)}
          aria-label={`Edit ${candidate.title}`}
          title={`Edit ${candidate.title}`}
          className="absolute top-0 right-0 flex size-10 items-center justify-center rounded-md bg-sunken/90 text-fg-muted transition-colors hover:bg-raised hover:text-fg"
        >
          <Icon name="pencil" className="size-5" />
        </button>
      </div>

      <div className="px-0.5 pt-2">
        <h2 className="truncate text-[13px] font-semibold text-fg">
          {candidate.title}
        </h2>
        <p className="mt-0.5 flex min-w-0 flex-wrap items-center gap-x-1.5 gap-y-0.5 text-[11px] text-fg-muted">
          <StatusBadge status={candidate.status} />
          {candidate.engine && candidate.engine !== "unknown" ? (
            <span>{engineLabel[candidate.engine]}</span>
          ) : null}
          {candidate.recommended ? (
            <span className="text-accent">Recommended</span>
          ) : null}
        </p>
        <p className="sr-only">
          {kindLabel[candidate.kind]}
          {candidate.manual ? ", Manual" : ""}
        </p>
        {targets.length > 1 && onTargetChange ? (
          <div className="mt-1.5">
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
      </div>
    </article>
  );
}
