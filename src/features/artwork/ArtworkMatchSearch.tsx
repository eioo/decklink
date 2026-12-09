import { useId, type RefObject } from "react";
import { Button } from "../../components/Button";
import { Icon } from "../../components/Icon";
import type {
  ArtworkGame,
  ArtworkKeyStatus,
} from "../../types/artwork";
import { releaseYear } from "./artworkPresentation";

type ArtworkMatchSearchProps = {
  keyStatus: ArtworkKeyStatus | null;
  keyError: string | null;
  searchRef: RefObject<HTMLInputElement | null>;
  query: string;
  onQueryChange: (value: string) => void;
  searchDirty: boolean;
  searching: boolean;
  searchError: string | null;
  matches: ArtworkGame[];
  game: ArtworkGame | null;
  onSelectMatch: (game: ArtworkGame) => void;
  onClearMatch: () => void;
};

export function ArtworkMatchSearch({
  keyStatus,
  keyError,
  searchRef,
  query,
  onQueryChange,
  searchDirty,
  searching,
  searchError,
  matches,
  game,
  onSelectMatch,
  onClearMatch,
}: ArtworkMatchSearchProps) {
  const headingId = useId();
  const searchId = useId();
  const currentYear = game ? releaseYear(game.releaseDate) : null;
  const keyReady = keyStatus?.configured === true;

  return (
    <section aria-labelledby={headingId}>
      <h3 id={headingId} className="text-xs font-medium text-fg-muted">
        SteamGridDB match
      </h3>

      {keyError ? (
        <p
          role="alert"
          className="mt-2 rounded-md border border-danger/30 bg-danger/10 px-3 py-2 text-xs text-fg-muted"
        >
          {keyError}
        </p>
      ) : null}

      {keyStatus === null && !keyError ? (
        <p role="status" className="mt-2 text-xs text-fg-faint">
          Checking the artwork key…
        </p>
      ) : null}

      {keyStatus?.configured === false && !keyError ? (
        <div className="mt-2 rounded-md border border-line bg-surface px-3.5 py-3">
          <p className="text-[13px] font-medium text-fg">
            SteamGridDB key required
          </p>
          <p className="mt-1 text-xs leading-relaxed text-fg-muted">
            Add your own SteamGridDB API key in Settings. Artwork is optional and
            shortcut import will remain available without it.
          </p>
        </div>
      ) : null}

      {keyReady ? (
        <>
          <div className="relative mt-2">
            <label htmlFor={searchId} className="sr-only">
              Search SteamGridDB games
            </label>
            <Icon
              name="search"
              className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-fg-faint"
            />
            <input
              ref={searchRef}
              id={searchId}
              type="search"
              value={query}
              onChange={(event) => onQueryChange(event.currentTarget.value)}
              placeholder="Search by game title"
              className="h-10 w-full rounded-md border border-line bg-window pr-3 pl-8 text-[13px] text-fg placeholder:text-fg-faint hover:border-line-hover focus:border-accent"
            />
          </div>

          {game ? (
            <div className="mt-2 flex flex-wrap items-center justify-between gap-2 rounded-md border border-accent/40 bg-accent/10 px-3 py-2">
              <div className="min-w-0">
                <p className="truncate text-[13px] font-medium text-fg">
                  {game.name}
                  {currentYear ? (
                    <span className="ml-1.5 font-normal text-fg-muted">
                      {currentYear}
                    </span>
                  ) : null}
                </p>
                <p className="mt-0.5 text-[11px] text-fg-faint">
                  SteamGridDB game {game.id}
                  {game.verified ? " · Verified match" : ""}
                </p>
              </div>
              <Button variant="ghost" size="sm" onClick={onClearMatch}>
                Clear match
              </Button>
            </div>
          ) : null}

          {searching ? (
            <p role="status" className="mt-2 text-xs text-fg-faint">
              Searching SteamGridDB…
            </p>
          ) : null}

          {searchError ? (
            <p
              role="alert"
              className="mt-2 rounded-md border border-danger/30 bg-danger/10 px-3 py-2 text-xs text-fg-muted"
            >
              {searchError}
            </p>
          ) : null}

          {searchDirty && !searching && !searchError && query.trim().length >= 2 ? (
            matches.length === 0 ? (
              <p className="mt-2 text-xs text-fg-faint">
                No SteamGridDB matches for “{query.trim()}”.
              </p>
            ) : (
              <ul
                aria-label="SteamGridDB matches"
                className="mt-2 max-h-48 divide-y divide-line-subtle overflow-y-auto rounded-md border border-line bg-surface"
              >
                {matches.map((match) => {
                  const year = releaseYear(match.releaseDate);
                  const active = match.id === game?.id;
                  return (
                    <li key={match.id}>
                      <button
                        type="button"
                        onClick={() => onSelectMatch(match)}
                        aria-pressed={active}
                        className={`flex w-full items-center justify-between gap-3 px-3 py-2 text-left transition-colors hover:bg-raised ${
                          active ? "bg-accent/10" : ""
                        }`}
                      >
                        <span className="min-w-0">
                          <span className="block truncate text-[13px] font-medium text-fg">
                            {match.name}
                          </span>
                          <span className="mt-0.5 block text-[11px] text-fg-faint">
                            {year ? `${year} · ` : ""}
                            {match.verified ? "Verified" : "Community match"}
                          </span>
                        </span>
                        {active ? (
                          <Icon
                            name="check"
                            className="size-4 shrink-0 text-accent"
                          />
                        ) : null}
                      </button>
                    </li>
                  );
                })}
              </ul>
            )
          ) : null}
        </>
      ) : null}
    </section>
  );
}
