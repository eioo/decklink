import { useId, useRef, useState } from "react";
import { Button } from "../../components/Button";
import { Dialog } from "../../components/Dialog";
import { errorMessage } from "../../lib/errors";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import type { CandidateArtwork } from "../../types/artwork";
import type { Candidate, CandidateEdit } from "../../types/library";
import type { SteamCandidate } from "../../types/steam";
import { ArtworkPicker } from "../artwork/ArtworkPicker";
import { SteamMatchDialog } from "../artwork/SteamMatchDialog";
import { BulkArtworkResults } from "./BulkArtworkResults";
import { useBulkOfficialArtwork, type ArtworkResult } from "./useBulkOfficialArtwork";

export function BulkArtworkDialog({
  api,
  artworkByCandidateId,
  all,
  missing,
  selected,
  onClose,
  onArtworkSaved,
  onSave,
}: {
  api: DeckLinkApi;
  artworkByCandidateId: ReadonlyMap<string, CandidateArtwork>;
  all: Candidate[];
  missing: Candidate[];
  selected: Candidate[];
  onClose: () => void;
  onArtworkSaved: (artworks: CandidateArtwork[]) => void;
  onSave: (edit: CandidateEdit) => Promise<Candidate | undefined | null>;
}) {
  const headingId = useId();
  const groupName = useId();
  const cancelRef = useRef<HTMLButtonElement>(null);
  const headingRef = useRef<HTMLHeadingElement>(null);
  const returnFocusRef = useRef<HTMLButtonElement>(null);
  const [recovery, setRecovery] = useState<{
    candidate: Candidate;
    matches: SteamCandidate[];
    error: string | null;
  } | null>(null);
  const [recoveryBusy, setRecoveryBusy] = useState(false);
  const [gridCandidate, setGridCandidate] = useState<Candidate | null>(null);
  const { results, running, apply, updateResult } = useBulkOfficialArtwork(api, onArtworkSaved);
  const [scope, setScope] = useState<"selected" | "missing" | "all">(
    selected.length ? "selected" : "missing",
  );
  const options = [
    {
      id: "selected",
      label: "Selected games",
      targets: selected,
      detail: "May replace saved artwork for selected games.",
    },
    {
      id: "missing",
      label: "Only games missing artwork",
      targets: missing,
      detail: missing.length
        ? "Games with no saved artwork. Leaves partial and custom sets untouched."
        : "No games without saved artwork.",
    },
    {
      id: "all",
      label: "All games",
      targets: all,
      detail: "May replace artwork already saved in DeckLink.",
    },
  ] as const;
  const targets = { selected, missing, all }[scope];
  const count = targets.length;
  const started = results.length > 0;
  const pickerOpen = recovery !== null || gridCandidate !== null;

  async function search(candidate: Candidate, query: string) {
    setRecovery({ candidate, matches: [], error: null });
    setRecoveryBusy(true);
    try {
      const outcome = await api.applyOfficialArtwork(candidate.id, query, true, true);
      if (outcome.kind !== "needsMatch")
        throw new Error("Steam match search did not return results.");
      setRecovery({
        candidate,
        matches: outcome.candidates,
        error: outcome.error ?? null,
      });
    } catch (caught) {
      setRecovery({
        candidate,
        matches: [],
        error: errorMessage(caught, "Could not search Steam."),
      });
    } finally {
      setRecoveryBusy(false);
    }
  }

  function resolve(result: ArtworkResult, trigger: HTMLButtonElement) {
    returnFocusRef.current = trigger;
    const { candidate } = result;
    if (result.status === "needsMatch" && result.matches.length) {
      setRecovery({ candidate, matches: result.matches, error: null });
    } else {
      void search(candidate, candidate.title);
    }
  }

  function closePicker() {
    setRecovery(null);
    setGridCandidate(null);
    window.requestAnimationFrame(() => {
      const trigger = returnFocusRef.current;
      (trigger?.isConnected ? trigger : headingRef.current)?.focus({
        preventScroll: true,
      });
    });
  }

  async function choose(candidate: Candidate, match: SteamCandidate, updateName: boolean) {
    setRecoveryBusy(true);
    try {
      await api.steamConfirmMatch(candidate.id, match.appId);
      const outcome = await api.applyOfficialArtwork(candidate.id, match.name, false, true);
      if (outcome.kind !== "applied")
        throw new Error(outcome.error ?? "Could not apply the selected Steam match.");
      onArtworkSaved(outcome.artworks);

      let updated = candidate;
      let detail: string | undefined;
      if (updateName && match.name !== candidate.title) {
        try {
          const saved = await onSave({
            id: candidate.id,
            title: match.name,
            executable: candidate.executable,
            workingDirectory: candidate.workingDirectory,
            launchOptions: candidate.launchOptions,
            compatibilityTool: candidate.compatibilityTool ?? "",
          });
          if (!saved) throw new Error("This game is no longer in the library.");
          updated = saved;
        } catch (caught) {
          detail = `Artwork saved, but the game name wasn't updated. ${errorMessage(caught, "Try editing the display name manually.")}`;
        }
      }
      updateResult({ candidate: updated, status: "saved", detail });
      closePicker();
    } catch (caught) {
      setRecovery(
        (current) =>
          current && {
            ...current,
            error: errorMessage(caught, "Could not apply the selected Steam match."),
          },
      );
    } finally {
      setRecoveryBusy(false);
    }
  }

  return (
    <>
      <div inert={pickerOpen}>
        <Dialog
          labelledBy={headingId}
          onClose={onClose}
          closeDisabled={running || pickerOpen}
          initialFocusRef={cancelRef}
          className={`flex flex-col ${started ? "max-w-[600px]" : "max-w-[480px]"}`}
          bodyClassName={
            started
              ? "flex min-h-0 flex-col"
              : "min-h-0 space-y-3 overflow-y-auto overscroll-contain px-5 py-4"
          }
          header={
            <div className="border-b border-line-subtle px-5 py-3">
              <h2
                id={headingId}
                ref={headingRef}
                tabIndex={started ? 0 : -1}
                className="w-fit rounded-sm text-lg font-semibold"
              >
                Apply official artwork
              </h2>
            </div>
          }
          footer={
            <div className="flex flex-wrap justify-end gap-2 border-t border-line-subtle px-5 py-3">
              {started ? (
                <Button variant="secondary" disabled={running} onClick={onClose}>
                  Done
                </Button>
              ) : (
                <>
                  <Button ref={cancelRef} variant="ghost" onClick={onClose}>
                    Cancel
                  </Button>
                  <Button
                    variant="primary"
                    disabled={count === 0}
                    onClick={() => {
                      headingRef.current?.focus({ preventScroll: true });
                      void apply(targets);
                    }}
                  >
                    Apply to {count} {count === 1 ? "game" : "games"}
                  </Button>
                </>
              )}
            </div>
          }
        >
          {started ? (
            <BulkArtworkResults
              results={results}
              running={running}
              artworkByCandidateId={artworkByCandidateId}
              onResolve={resolve}
              onChooseGrid={(candidate, trigger) => {
                returnFocusRef.current = trigger;
                setGridCandidate(candidate);
              }}
            />
          ) : (
            <>
              <p className="text-sm text-fg-muted">
                Library-wide options ignore search and filters. Nothing is changed in Steam.
              </p>
              <fieldset className="space-y-2">
                <legend className="sr-only">Games to update</legend>
                {options
                  .filter(({ id }) => id !== "selected" || selected.length > 0)
                  .map(({ id, label, targets: games, detail }) => (
                    <label
                      key={id}
                      className={`flex cursor-pointer items-start gap-3 rounded-md border p-3 hover:border-line-hover ${scope === id ? "border-accent bg-surface" : "border-line"}`}
                    >
                      <input
                        type="radio"
                        name={groupName}
                        checked={scope === id}
                        tabIndex={scope === id ? 0 : -1}
                        onChange={() => setScope(id)}
                        aria-describedby={`${groupName}-${id}`}
                        className="mt-0.5 size-4 shrink-0 accent-accent"
                      />
                      <span className="min-w-0 flex-1">
                        <span className="block text-sm font-medium">{label}</span>
                        <span id={`${groupName}-${id}`} className="block text-xs text-fg-muted">
                          {detail}
                        </span>
                      </span>
                      <span className="shrink-0 text-xs text-fg-muted tabular-nums">
                        {games.length} {games.length === 1 ? "game" : "games"}
                      </span>
                    </label>
                  ))}
              </fieldset>
            </>
          )}
        </Dialog>
      </div>
      {recovery ? (
        <SteamMatchDialog
          gameName={recovery.candidate.title}
          candidates={recovery.matches}
          busy={recoveryBusy}
          initialQuery={recovery.candidate.title}
          error={recovery.error}
          onSearch={(query) => void search(recovery.candidate, query)}
          onChoose={(match, updateName) => void choose(recovery.candidate, match, updateName)}
          onClose={closePicker}
        />
      ) : null}
      {gridCandidate ? (
        <ArtworkPicker
          api={api}
          candidate={gridCandidate}
          existing={artworkByCandidateId.get(gridCandidate.id) ?? null}
          allowClear={false}
          onSaved={(artworks) => {
            onArtworkSaved(artworks);
            updateResult({ candidate: gridCandidate, status: "saved" });
          }}
          onClose={closePicker}
        />
      ) : null}
    </>
  );
}
