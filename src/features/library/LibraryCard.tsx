import { GameCover } from "../../components/GameCover";
import type { Candidate } from "../../types/library";
import type { CandidateArtwork } from "../../types/artwork";
import { CandidateSelect } from "./CandidateSelect";
import { isSelectable } from "./libraryFilters";
import {
  LaunchTargetSelect,
  LibraryEditAction,
  LibraryItemMeta,
} from "./LibraryItemParts";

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
        <LibraryEditAction
          candidate={candidate}
          onEdit={onEdit}
          variant="overlay"
        />
      </div>

      <div className="px-0.5 pt-2">
        <h2 className="truncate text-[13px] font-semibold text-fg">
          {candidate.title}
        </h2>
        <LibraryItemMeta candidate={candidate} variant="card" />
        <LaunchTargetSelect
          candidate={candidate}
          targets={targets}
          onTargetChange={onTargetChange}
          className="mt-1.5"
        />
      </div>
    </article>
  );
}
