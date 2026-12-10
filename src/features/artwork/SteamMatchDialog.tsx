import { useId, useRef, useState } from "react";
import { Button } from "../../components/Button";
import { Dialog } from "../../components/Dialog";
import { Icon } from "../../components/Icon";
import { ErrorBanner } from "../../components/ErrorBanner";
import { SearchField } from "../../components/SearchField";
import type { SteamCandidate } from "../../types/steam";

type SteamMatchDialogProps = {
  gameName?: string;
  candidates: SteamCandidate[];
  busy: boolean;
  initialQuery: string;
  error: string | null;
  onSearch: (query: string) => void;
  onChoose: (match: SteamCandidate, updateName: boolean) => void;
  onClose: () => void;
};

export function SteamMatchDialog({
  gameName,
  candidates,
  busy,
  initialQuery,
  error,
  onSearch,
  onChoose,
  onClose,
}: SteamMatchDialogProps) {
  const headingId = useId();
  const searchId = useId();
  const renameLabelId = useId();
  const renameHintId = useId();
  const searchRef = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState(initialQuery);
  const [searchedQuery, setSearchedQuery] = useState(initialQuery.trim());
  const [updateName, setUpdateName] = useState(true);
  const queryChanged = query.trim() !== searchedQuery;

  return (
    <Dialog
      labelledBy={headingId}
      onClose={onClose}
      closeDisabled={busy}
      initialFocusRef={searchRef}
      layer={60}
      className="max-w-[480px] overflow-y-auto"
      bodyClassName="space-y-3 px-5 py-4"
      header={
        <div className="flex items-start justify-between gap-4 border-b border-line-subtle px-5 py-3">
          <div className="min-w-0">
            <h2 id={headingId} className="text-base font-semibold text-fg">
              Choose Steam match
            </h2>
            <p className="mt-0.5 text-[11px] leading-relaxed text-fg-faint">
              {gameName ? (
                <>
                  Choose a Steam Store match for{" "}
                  <strong className="break-words text-fg">{gameName}</strong>.
                </>
              ) : (
                "Pick the exact Steam Store game. DeckLink will save the match and use its official artwork."
              )}
            </p>
          </div>
          <Button
            variant="ghost"
            iconOnly
            onClick={onClose}
            disabled={busy}
            aria-label="Close Steam match chooser"
            title="Close"
          >
            <Icon name="close" className="size-4" />
          </Button>
        </div>
      }
      footer={
        <div className="flex justify-end gap-2 border-t border-line-subtle px-5 py-3">
          <Button variant="secondary" onClick={onClose} disabled={busy}>
            Cancel
          </Button>
        </div>
      }
    >
      <form
        onSubmit={(event) => {
          event.preventDefault();
          if (busy || !query.trim()) return;
          setSearchedQuery(query.trim());
          onSearch(query.trim());
        }}
      >
        <div className="flex min-w-0 items-center gap-2">
          <SearchField
            id={searchId}
            label="Search Steam by game name"
            inputRef={searchRef}
            value={query}
            onChange={setQuery}
            className="relative min-w-0 flex-1"
          />
          <Button type="submit" disabled={busy || !query.trim()}>
            Search
          </Button>
        </div>
      </form>
      <label
        className={`flex min-h-11 items-center gap-3 rounded-md border border-line-subtle bg-surface px-3 py-2 ${busy ? "cursor-not-allowed opacity-60" : "cursor-pointer hover:border-line-hover"}`}
      >
        <span className="relative grid size-5 shrink-0 place-items-center">
          <input
            type="checkbox"
            checked={updateName}
            disabled={busy}
            onChange={(event) => setUpdateName(event.currentTarget.checked)}
            aria-labelledby={renameLabelId}
            aria-describedby={renameHintId}
            className="peer size-5 appearance-none rounded border border-fg/35 bg-sunken checked:border-accent checked:bg-accent forced-colors:appearance-auto"
          />
          <Icon
            name="check"
            strokeWidth={2.8}
            className="pointer-events-none absolute size-3.5 text-accent-ink opacity-0 peer-checked:opacity-100 forced-colors:hidden"
          />
        </span>
        <span className="text-sm font-medium text-fg">
          <span id={renameLabelId}>Also update game name</span>
          <span id={renameHintId} className="block text-xs font-normal text-fg-muted">
            Use the Steam title in DeckLink only.
          </span>
        </span>
      </label>
      {error ? <ErrorBanner variant="inline" message={error} /> : null}
      <ul className="space-y-1.5" aria-busy={busy}>
        {candidates.map((candidate) => (
          <li key={candidate.appId}>
            <button
              type="button"
              onClick={() => onChoose(candidate, updateName)}
              disabled={busy || queryChanged}
              className="flex min-h-10 w-full items-center justify-between gap-4 rounded-md border border-line-subtle bg-surface px-3 py-2 text-left transition-colors hover:border-line-hover hover:bg-raised disabled:cursor-not-allowed disabled:opacity-60"
            >
              <span className="min-w-0">
                <span className="block truncate text-[13px] font-medium text-fg">
                  {candidate.name}
                </span>
                <span className="mt-0.5 block text-[11px] text-fg-faint">
                  {candidate.reason} · App ID {candidate.appId}
                </span>
              </span>
              <Icon name="link" className="size-4 shrink-0 text-accent" />
            </button>
          </li>
        ))}
      </ul>

      {busy ? (
        <p role="status" className="text-xs text-fg-muted">
          Working…
        </p>
      ) : candidates.length === 0 && !error ? (
        <p className="text-xs leading-relaxed text-fg-muted">
          No plausible Steam matches were found.
        </p>
      ) : null}
    </Dialog>
  );
}
