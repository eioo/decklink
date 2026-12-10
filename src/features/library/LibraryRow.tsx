import { GameCover } from "../../components/GameCover";
import type { CandidateArtwork } from "../../types/artwork";
import type { Candidate } from "../../types/library";
import { CandidateSelect } from "./CandidateSelect";
import { LibraryStatusLine } from "./LibraryItemParts";

type LibraryRowProps = {
  candidate: Candidate;
  artwork?: CandidateArtwork | null;
  artworkLoading?: boolean;
  selected: boolean;
  active?: boolean;
  selectionMode?: boolean;
  onOpen: (candidate: Candidate) => void;
  onToggle: (candidate: Candidate) => void;
};

export function LibraryRow({
  candidate,
  artwork = null,
  artworkLoading = false,
  selected,
  active = false,
  selectionMode = false,
  onOpen,
  onToggle,
}: LibraryRowProps) {
  const label = selectionMode
    ? `${selected ? "Deselect" : "Select"} ${candidate.title}`
    : `Open details for ${candidate.title}`;

  return (
    <li
      className={`flex min-h-[64px] items-center gap-2 border-b border-line-subtle px-2 py-1.5 last:border-b-0 ${
        active
          ? "bg-accent/10"
          : selected
            ? "bg-accent/10"
            : "hover:bg-raised/40"
      }`}
    >
      {selectionMode ? (
        <CandidateSelect
          candidate={candidate}
          selected={selected}
          onToggle={onToggle}
        />
      ) : null}

      <button
        type="button"
        aria-label={label}
        aria-pressed={selectionMode ? selected : undefined}
        onClick={() => (selectionMode ? onToggle(candidate) : onOpen(candidate))}
        className={`flex min-h-[52px] min-w-0 flex-1 items-center gap-3 rounded-md px-1 text-left focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus ${
          active ? "outline outline-2 outline-offset-1 outline-accent" : ""
        }`}
      >
        <div className="w-9 shrink-0 overflow-hidden rounded border border-line bg-sunken">
          <GameCover
            candidate={candidate}
            artwork={artwork}
            compact
            loading={artworkLoading}
          />
        </div>
        <div className="min-w-0 flex-1">
          <h2 className="truncate text-[13px] font-semibold text-fg">
            {candidate.title}
          </h2>
          <div className="mt-0.5">
            <LibraryStatusLine candidate={candidate} variant="row" />
          </div>
        </div>
        <span className="hidden max-w-[40%] shrink-0 truncate font-mono text-[10px] text-fg-faint lg:block">
          {candidate.relativePath ?? candidate.executable}
        </span>
      </button>
    </li>
  );
}
