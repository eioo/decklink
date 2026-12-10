import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
import { Icon } from "../../components/Icon";
import type { CandidateArtwork } from "../../types/artwork";
import type { Candidate } from "../../types/library";
import { LibraryCard } from "./LibraryCard";
import { LibraryRow } from "./LibraryRow";
import type { LibraryGroup } from "./libraryGroups";
import {
  densityCardWidth,
  type LibraryDensity,
  type LibraryView,
} from "./libraryViewPreferences";

type LibraryShelfProps = {
  loading: boolean;
  hasLibrary: boolean;
  scanning: boolean;
  candidateCount: number;
  rootsCount: number;
  visibleGroups: LibraryGroup[];
  view: LibraryView;
  density: LibraryDensity;
  selected: ReadonlySet<string>;
  activeCandidateId: string | null;
  selectionMode: boolean;
  artworkByCandidateId: ReadonlyMap<string, CandidateArtwork>;
  artworkLoading: boolean;
  onOpen: (candidate: Candidate) => void;
  onToggle: (candidate: Candidate) => void;
  onAddFolder: () => void;
  onAddExecutable: () => void;
  onRescan: () => void;
  onResetFilters: () => void;
};

function LibrarySkeleton() {
  return (
    <div
      role="status"
      aria-live="polite"
      className="grid grid-cols-[repeat(auto-fill,minmax(196px,1fr))] gap-x-4 gap-y-5"
    >
      <span className="sr-only">Loading library</span>
      {Array.from({ length: 10 }, (_, index) => (
        <div key={index} className="motion-safe:animate-pulse">
          <div className="aspect-[2/3] rounded-lg border border-line bg-surface" />
          <div className="mt-2.5 h-3 w-2/3 rounded bg-surface" />
          <div className="mt-1.5 h-2.5 w-1/2 rounded bg-surface" />
        </div>
      ))}
    </div>
  );
}

export function LibraryShelf({
  loading,
  hasLibrary,
  scanning,
  candidateCount,
  rootsCount,
  visibleGroups,
  view,
  density,
  selected,
  activeCandidateId,
  selectionMode,
  artworkByCandidateId,
  artworkLoading,
  onOpen,
  onToggle,
  onAddFolder,
  onAddExecutable,
  onRescan,
  onResetFilters,
}: LibraryShelfProps) {
  return (
    <div aria-busy={loading}>
      {loading && !hasLibrary ? (
        <LibrarySkeleton />
      ) : !hasLibrary ? null : scanning && candidateCount === 0 ? (
        <div
          role="status"
          className="flex items-center justify-center gap-2 py-16 text-sm text-fg-muted"
        >
          <span className="size-2 animate-pulse rounded-full bg-accent motion-reduce:animate-none" />
          Scanning approved folders…
        </div>
      ) : candidateCount === 0 ? (
        <EmptyState
          title={
            rootsCount === 0
              ? "Bring your local games into Steam"
              : "No games found in these folders"
          }
          description={
            rootsCount === 0
              ? "Choose a folder you own. DeckLink looks for Windows .exe and Linux executables and never runs them."
              : "The approved folders did not contain a readable Windows or Linux executable. Add another folder or choose an executable manually."
          }
          icon={rootsCount === 0 ? "folder" : "search"}
          action={
            rootsCount === 0 ? (
              <>
                <Button variant="primary" onClick={onAddFolder}>
                  <Icon name="folder" className="size-[18px]" />
                  Add folder
                </Button>
                <Button variant="secondary" onClick={onAddExecutable}>
                  <Icon name="file-plus" className="size-[18px]" />
                  Add executable
                </Button>
              </>
            ) : (
              <Button
                variant="primary"
                onClick={onRescan}
                disabled={scanning}
              >
                <Icon name="refresh" className="size-[18px]" />
                Rescan games
              </Button>
            )
          }
        />
      ) : visibleGroups.length === 0 ? (
        <EmptyState
          title="No games match"
          description="Try a different search or filter."
          icon="search"
          action={
            <Button variant="secondary" onClick={onResetFilters}>
              Clear filters
            </Button>
          }
        />
      ) : view === "grid" ? (
        <div
          className="grid gap-x-4 gap-y-5"
          style={{
            gridTemplateColumns: `repeat(auto-fill, minmax(${densityCardWidth[density]}px, 1fr))`,
          }}
        >
          {visibleGroups.map((group) => (
            <LibraryCard
              key={group.id}
              candidate={group.target}
              artwork={artworkByCandidateId.get(group.target.id)}
              artworkLoading={artworkLoading}
              selected={selected.has(group.target.id)}
              active={activeCandidateId === group.target.id}
              selectionMode={selectionMode}
              onOpen={onOpen}
              onToggle={onToggle}
            />
          ))}
        </div>
      ) : (
        <ul
          aria-label="Game list"
          className="overflow-hidden rounded-lg border border-line bg-surface"
        >
          {visibleGroups.map((group) => (
            <LibraryRow
              key={group.id}
              candidate={group.target}
              artwork={artworkByCandidateId.get(group.target.id)}
              artworkLoading={artworkLoading}
              selected={selected.has(group.target.id)}
              active={activeCandidateId === group.target.id}
              selectionMode={selectionMode}
              onOpen={onOpen}
              onToggle={onToggle}
            />
          ))}
        </ul>
      )}
    </div>
  );
}
