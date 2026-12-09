import { Icon } from "./Icon";
import { kindLabel } from "../features/library/libraryFilters";
import type { Candidate } from "../types/library";

type GameCoverProps = {
  candidate: Candidate;
  compact?: boolean;
};

export function GameCover({ candidate, compact = false }: GameCoverProps) {
  const unavailable = candidate.status === "unavailable";

  return (
    <div
      aria-hidden="true"
      className="relative aspect-[2/3] w-full overflow-hidden bg-sunken"
    >
      <div
        className={`absolute inset-0 flex items-center justify-center ${
          unavailable ? "opacity-55" : ""
        }`}
      >
        <Icon
          name="controller"
          className={
            compact ? "size-4 text-fg-faint/70" : "size-12 text-fg-faint/65"
          }
          strokeWidth={1.6}
        />
      </div>

      {compact ? null : (
        <div className="absolute inset-x-0 bottom-0 flex items-center justify-between border-t border-line-subtle/80 bg-surface/70 px-2 py-1">
          <span className="text-[11px] font-medium text-fg-faint">
            {kindLabel[candidate.kind]}
          </span>
          {candidate.manual ? (
            <span className="text-[11px] text-fg-faint">Manual</span>
          ) : null}
        </div>
      )}
    </div>
  );
}
