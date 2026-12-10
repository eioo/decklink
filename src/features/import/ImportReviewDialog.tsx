import { useEffect, useId, useRef } from "react";
import { Button } from "../../components/Button";
import { Dialog } from "../../components/Dialog";
import { Icon } from "../../components/Icon";
import { ProgressBar } from "../../components/ProgressBar";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import type { CandidateArtwork } from "../../types/artwork";
import type { Candidate } from "../../types/library";
import { ImportReviewRow } from "./ImportReviewRow";
import { useImportReview } from "./useImportReview";
import { useImportRunner } from "./useImportRunner";

type ImportReviewDialogProps = {
  api: DeckLinkApi;
  candidates: Candidate[];
  artworkByCandidateId: ReadonlyMap<string, CandidateArtwork>;
  onImported: (ids: ReadonlySet<string>) => void;
  onClose: () => void;
};

export function ImportReviewDialog({
  api,
  candidates,
  artworkByCandidateId,
  onImported,
  onClose,
}: ImportReviewDialogProps) {
  const headingId = useId();
  const {
    status,
    offlinePlan,
    setOfflinePlan,
    checking,
    checkError,
    canCreate,
    canUpdateArtwork,
    canPlanOffline,
    canCloseSteamForImport,
    stoppingSteam,
    steamError,
    steamStoppedByUs,
    closeSteamForOfflineImport,
    restartSteamIfNeeded,
    reviewMode,
    items,
    readyIds,
    planWarnings,
    loadReview,
  } = useImportReview({ api, candidates, artworkByCandidateId });
  const autoImportAfterClose = useRef(false);
  const autoImportStarted = useRef(false);
  const {
    outcomes,
    importing,
    artworkUpdating,
    busy,
    progress,
    summary,
    failedIds,
    hasCompleted,
    readyToImport,
    readyToUpdateArtwork,
    artworkDuplicateIds,
    uniqueWarnings,
    runImport,
    runArtworkUpdates,
  } = useImportRunner({
    api,
    items,
    reviewMode,
    offlinePlan,
    setOfflinePlan,
    canCreate,
    canUpdateArtwork,
    canPlanOffline,
    checking,
    checkError,
    planWarnings,
    onImported,
    restartSteamIfNeeded,
  });

  async function closeSteamAndImport() {
    const closed = await closeSteamForOfflineImport();
    if (closed) {
      autoImportStarted.current = false;
      autoImportAfterClose.current = true;
    }
  }

  useEffect(() => {
    if (!autoImportAfterClose.current || checking) {
      return;
    }
    if (checkError) {
      autoImportAfterClose.current = false;
      void restartSteamIfNeeded();
      return;
    }
    if (!canPlanOffline || offlinePlan === null || busy) {
      return;
    }
    autoImportAfterClose.current = false;
    if (readyIds.length === 0) {
      void restartSteamIfNeeded();
      return;
    }
    if (autoImportStarted.current) {
      return;
    }
    autoImportStarted.current = true;
    void runImport(readyIds);
  }, [
    busy,
    canPlanOffline,
    checkError,
    checking,
    offlinePlan,
    readyIds,
    restartSteamIfNeeded,
    runImport,
  ]);

  function close() {
    if (busy || stoppingSteam) {
      return;
    }
    if (steamStoppedByUs) {
      void restartSteamIfNeeded().finally(onClose);
      return;
    }
    onClose();
  }

  const liveStatus = checking ? (
    <p role="status" className="flex items-center gap-2 text-xs text-fg-muted">
      <span className="size-2 animate-pulse rounded-full bg-accent motion-reduce:animate-none" />
      Checking the running Steam client…
    </p>
  ) : checkError ? (
    <div
      role="alert"
      className="rounded-md border border-danger/30 bg-danger/10 px-3 py-2.5"
    >
      <p className="text-[13px] font-medium text-danger">
        Steam check failed
      </p>
      <p className="mt-0.5 text-xs leading-relaxed text-fg-muted">
        {checkError}
      </p>
    </div>
  ) : canCreate ? (
    <p className="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-fg-muted">
      <span className="flex items-center gap-1.5 font-medium text-success">
        <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
        Live Steam
      </span>
      <span className="text-fg-faint">
        {status?.targetTitle ?? "Running client"} · changes are verified by
        read-back
      </span>
    </p>
  ) : canPlanOffline ? (
    <p className="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-fg-muted">
      <span className="flex items-center gap-1.5 font-medium text-success">
        <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
        Offline import
      </span>
      <span className="text-fg-faint">
        Steam is closed · shortcuts and artwork are written offline
      </span>
    </p>
  ) : canCloseSteamForImport ? (
    <div className="rounded-md border border-warning/30 bg-warning/10 px-3 py-2.5">
      <p className="text-[13px] font-medium text-warning">
        Steam is running without its debugger
      </p>
      <p className="mt-0.5 text-xs leading-relaxed text-fg-muted">
        DeckLink can close Steam, add the selected games and artwork offline,
        then restart Steam. Closing Steam may interrupt downloads or a running
        game.
      </p>
      {steamError ? (
        <p role="alert" className="mt-2 text-xs text-danger">
          {steamError}
        </p>
      ) : null}
    </div>
  ) : (
    <div className="rounded-md border border-warning/30 bg-warning/10 px-3 py-2.5">
      <p className="text-[13px] font-medium text-warning">
        Steam import is not available
      </p>
      <p className="mt-0.5 text-xs leading-relaxed text-fg-muted">
        {status?.mode === "live"
          ? "This Steam client does not expose the shortcut APIs DeckLink needs."
          : status?.message ?? "Steam is not available for live changes."}
      </p>
      {status?.warnings.length ? (
        <ul className="mt-1.5 space-y-0.5 text-[11px] leading-relaxed text-fg-faint">
          {status.warnings.map((warning) => (
            <li key={warning}>{warning}</li>
          ))}
        </ul>
      ) : null}
    </div>
  );

  const primaryLabel = artworkUpdating
    ? "Updating artwork…"
    : importing
      ? progress
        ? `Adding ${Math.max(1, progress.completed)} of ${progress.total}…`
        : "Adding…"
      : hasCompleted
        ? "Done"
        : checking
          ? "Checking Steam…"
          : canCloseSteamForImport
            ? stoppingSteam
              ? "Closing Steam…"
              : "Close Steam and import"
            : readyIds.length === 0
              ? "Nothing new to add"
              : `Add ${readyIds.length} ${readyIds.length === 1 ? "game" : "games"} to Steam`;

  return (
    <Dialog
      labelledBy={headingId}
      onClose={close}
      className="flex max-w-[640px] flex-col overflow-hidden"
      bodyClassName="min-h-0 flex-1 overflow-y-auto px-5 py-4"
      header={
        <div className="flex items-start justify-between gap-4 border-b border-line-subtle px-5 py-3">
          <div className="min-w-0">
            <h2 id={headingId} className="text-lg font-semibold text-fg">
              Review import
            </h2>
            <p className="mt-0.5 text-xs text-fg-muted">
              {reviewMode === "offline"
                ? "Add selected games while Steam is closed. DeckLink backs up shortcuts.vdf first."
                : canCloseSteamForImport
                  ? "Close Steam, add games and artwork offline, then reopen it."
                  : "Add selected games and artwork to Steam. Steam stays open."}
            </p>
          </div>
          <Button
            variant="ghost"
            iconOnly
            onClick={close}
            disabled={busy || stoppingSteam}
            aria-label="Close import review"
            title="Close"
          >
            <Icon name="close" className="size-4" />
          </Button>
        </div>
      }
      footer={
        <div className="border-t border-line-subtle px-5 py-3">
          {busy && progress && progress.total > 0 ? (
            <div className="mb-2.5 space-y-1.5">
              <div className="flex items-baseline justify-between gap-3">
                <p className="text-[11px] font-medium text-fg-muted">
                  {artworkUpdating
                    ? "Updating artwork"
                    : "Adding games to Steam"}
                </p>
                <p className="text-[11px] tabular-nums text-fg-faint">
                  {progress.completed} of {progress.total}
                </p>
              </div>
              <ProgressBar
                label={
                  artworkUpdating ? "Artwork update progress" : "Import progress"
                }
                value={progress.completed}
                max={progress.total}
                valueText={`${progress.completed} of ${progress.total} ${
                  progress.total === 1 ? "game" : "games"
                } finished`}
                indeterminate={progress.completed === 0}
              />
            </div>
          ) : null}
          <div className="flex flex-wrap items-center justify-between gap-2">
            <p className="min-w-0 text-[11px] text-fg-faint" aria-live="polite">
              {artworkUpdating
                ? "Updating saved artwork…"
                : importing && progress
                  ? `Adding ${progress.completed} of ${progress.total}…`
                  : summary}
            </p>
            <div className="flex items-center gap-2">
              <Button
                variant="secondary"
                onClick={close}
                disabled={busy || stoppingSteam}
              >
                {hasCompleted ? "Close" : "Cancel"}
              </Button>
              {hasCompleted && failedIds.length > 0 && !busy ? (
                <Button
                  variant="secondary"
                  onClick={() => void runImport(failedIds)}
                >
                  Retry failed
                </Button>
              ) : null}
              {artworkDuplicateIds.length > 0 ? (
                <Button
                  variant="secondary"
                  onClick={() => void runArtworkUpdates(artworkDuplicateIds)}
                  disabled={!readyToUpdateArtwork}
                  title={
                    canUpdateArtwork
                      ? "Apply saved artwork to the existing Steam shortcut"
                      : "This Steam client does not expose the artwork APIs DeckLink needs"
                  }
                >
                  {artworkUpdating
                    ? "Updating artwork…"
                    : `Update artwork for ${artworkDuplicateIds.length} ${
                        artworkDuplicateIds.length === 1 ? "game" : "games"
                      }`}
                </Button>
              ) : null}
              <Button
                variant="primary"
                onClick={() => {
                  if (hasCompleted) {
                    close();
                  } else if (canCloseSteamForImport) {
                    void closeSteamAndImport();
                  } else {
                    void runImport(readyIds);
                  }
                }}
                disabled={
                  busy ||
                  stoppingSteam ||
                  (!hasCompleted &&
                    !canCloseSteamForImport &&
                    (!readyToImport || readyIds.length === 0))
                }
              >
                {primaryLabel}
              </Button>
            </div>
          </div>
        </div>
      }
    >
      <div className="space-y-3">
        {liveStatus}
        {!checking && checkError ? (
          <div className="flex justify-end">
            <Button variant="secondary" size="sm" onClick={() => void loadReview()}>
              Check again
            </Button>
          </div>
        ) : null}

        <div>
          <div className="flex items-baseline justify-between gap-3">
            <p className="text-xs font-medium text-fg-muted">
              {items.length} selected {items.length === 1 ? "game" : "games"}
            </p>
            {readyIds.length > 0 && !hasCompleted ? (
              <p className="text-[11px] text-fg-faint">
                {readyIds.length} ready to add
              </p>
            ) : null}
          </div>
          <ul
            aria-label="Games to import"
            aria-busy={busy}
            className="mt-1.5 divide-y divide-line-subtle overflow-hidden rounded-md border border-line bg-surface"
          >
            {items.map((item) => (
              <ImportReviewRow
                key={item.candidate.id}
                item={item}
                outcome={outcomes[item.candidate.id]}
              />
            ))}
          </ul>
        </div>

        {uniqueWarnings.length > 0 ? (
          <div className="flex items-start gap-1.5 text-[11px] leading-relaxed text-warning">
            <span
              aria-hidden="true"
              className="mt-1 size-1.5 shrink-0 rounded-full bg-current"
            />
            <div className="space-y-0.5">
              {uniqueWarnings.map((warning) => (
                <p key={warning}>{warning}</p>
              ))}
            </div>
          </div>
        ) : null}
      </div>
    </Dialog>
  );
}
