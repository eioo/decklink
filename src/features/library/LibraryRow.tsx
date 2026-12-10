import { GameCover } from "../../components/GameCover";
import type { CandidateArtwork } from "../../types/artwork";
import type { Candidate } from "../../types/library";
import { CandidateSelect } from "./CandidateSelect";
import {
  LaunchTargetSelect,
  LibraryEditAction,
  LibraryItemMeta,
} from "./LibraryItemParts";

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
        <LibraryItemMeta candidate={candidate} variant="row" />
      </div>
      <LaunchTargetSelect
        candidate={candidate}
        targets={targets}
        onTargetChange={onTargetChange}
        className="w-44 shrink-0"
      />
      <LibraryEditAction candidate={candidate} onEdit={onEdit} variant="inline" />
    </li>
  );
}
