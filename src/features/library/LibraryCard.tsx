import { GameCover } from "../../components/GameCover";
import type { Candidate } from "../../types/library";
import type { CandidateArtwork } from "../../types/artwork";
import { CandidateSelect } from "./CandidateSelect";
import { LibraryStatusLine } from "./LibraryItemParts";

type LibraryCardProps = {
  candidate: Candidate;
  artwork?: CandidateArtwork | null;
  artworkLoading?: boolean;
  selected: boolean;
  active?: boolean;
  selectionMode?: boolean;
  onOpen: (candidate: Candidate) => void;
  onToggle: (candidate: Candidate) => void;
};

export function LibraryCard({
  candidate,
  artwork = null,
  artworkLoading = false,
  selected,
  active = false,
  selectionMode = false,
  onOpen,
  onToggle,
}: LibraryCardProps) {
  const label = selectionMode
    ? `${selected ? "Deselect" : "Select"} ${candidate.title}`
    : `Open details for ${candidate.title}`;

  return (
    <article aria-label={candidate.title} className="group min-w-0">
      <div className="relative">
        <button
          type="button"
          aria-label={label}
          aria-pressed={selectionMode ? selected : undefined}
          onClick={() => (selectionMode ? onToggle(candidate) : onOpen(candidate))}
          className={`block w-full rounded-lg text-left focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus ${
            active || selected
              ? "outline outline-2 outline-offset-2 outline-accent"
              : "outline-none"
          }`}
        >
          <div
            className={`overflow-hidden rounded-lg border bg-sunken ${
              active
                ? "border-accent"
                : selected
                  ? "border-accent"
                  : "border-line group-hover:border-line-hover"
            }`}
          >
            <GameCover
              candidate={candidate}
              artwork={artwork}
              loading={artworkLoading}
            />
          </div>

          <div className="min-h-[64px] pt-2.5">
            <h2 className="line-clamp-2 text-[14px] font-semibold leading-[18px] text-fg [overflow-wrap:anywhere]">
              {candidate.title}
            </h2>
            <div className="mt-1">
              <LibraryStatusLine candidate={candidate} />
            </div>
          </div>
        </button>

        {selectionMode ? (
          <div className="absolute top-2 left-2 z-10">
            <CandidateSelect
              candidate={candidate}
              selected={selected}
              onToggle={onToggle}
            />
          </div>
        ) : null}
      </div>
    </article>
  );
}
