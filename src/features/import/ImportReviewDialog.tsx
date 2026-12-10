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
    canUpdateShortcut,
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
    updating,
    busy,
    progress,
    summary,
    failedIds,
    hasCompleted,
    readyToImport,
    readyToUpdate,
    updateDuplicateIds,
    updateChangesFields,
    updatesArtwork,
    uniqueWarnings,
    runImport,
    runUpdates,
    finishWithoutChanges,
  } = useImportRunner({
    api,
    items,
    reviewMode,
    offlinePlan,
    setOfflinePlan,
    canCreate,
    canUpdateArtwork,
    canUpdateShortcut,
    canPlanOffline,
    checking,
    checkError,
    planWarnings,
    onImported,
    restartSteamIfNeeded,
  });
  const updateReview =
    (candidates.length > 0 &&
      candidates.every((candidate) => candidate.status === "in-steam")) ||
    (readyIds.length === 0 && updateDuplicateIds.length > 0);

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
    if (readyIds.length === 0 && updateDuplicateIds.length === 0) {
      finishWithoutChanges(
        updateReview ? "Nothing new to update." : "Nothing new to add.",
      );
      void restartSteamIfNeeded();
      return;
    }
    if (autoImportStarted.current) {
      return;
    }
    autoImportStarted.current = true;
    if (readyIds.length === 0) {
      void runUpdates(updateDuplicateIds);
      return;
    }
    void runImport([...readyIds, ...updateDuplicateIds]);
  }, [
    busy,
    canPlanOffline,
    checkError,
    checking,
    finishWithoutChanges,
    offlinePlan,
    readyIds,
    restartSteamIfNeeded,
    runImport,
    runUpdates,
    updateDuplicateIds,
    updateReview,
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
        Steam client · changes are verified by read-back
      </span>
    </p>
  ) : canPlanOffline ? (
    <p className="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-fg-muted">
      <span className="flex items-center gap-1.5 font-medium text-success">
        <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
        {updateReview ? "Offline update" : "Offline import"}
      </span>
      <span className="text-fg-faint">
        Steam is closed · shortcuts and artwork are written offline
      </span>
    </p>
  ) : canCloseSteamForImport ? (
    <div className="rounded-md border border-warning/30 bg-warning/10 px-3 py-2.5">
      <p className="text-[13px] font-medium text-warning">Steam is running</p>
      <p className="mt-0.5 text-xs leading-relaxed text-fg-muted">
        {updateReview
          ? "DeckLink can close Steam, update the selected games and artwork offline, then restart Steam."
          : "DeckLink can close Steam, add the selected games and artwork offline, then restart Steam."}{" "}
        Closing Steam may interrupt downloads or a running game.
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
        {updateReview ? "Steam update is not available" : "Steam import is not available"}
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

  const finished = hasCompleted || summary !== null;
  const updateLabel = updating
    ? "Updating…"
    : updateChangesFields
      ? `Update ${updateDuplicateIds.length} ${
          updateDuplicateIds.length === 1 ? "game" : "games"
        } in Steam`
      : `Update artwork for ${updateDuplicateIds.length} ${
          updateDuplicateIds.length === 1 ? "game" : "games"
        }`;
  const updatesOnly =
    !finished &&
    !canCloseSteamForImport &&
    readyIds.length === 0 &&
    updateDuplicateIds.length > 0;
  const primaryLabel = updating
    ? "Updating…"
    : importing
      ? progress
        ? `Adding ${Math.max(1, progress.completed)} of ${progress.total}…`
        : "Adding…"
      : finished
        ? "Done"
        : updatesOnly
          ? updateLabel
          : checking
            ? "Checking Steam…"
            : canCloseSteamForImport
              ? stoppingSteam
                ? "Closing Steam…"
                : updateReview
                  ? "Close Steam and update"
                  : "Close Steam and import"
              : readyIds.length === 0
                ? updateReview
                  ? "Nothing new to update"
                  : "Nothing new to add"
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
              {updateReview ? "Review update" : "Review import"}
            </h2>
            <p className="mt-0.5 text-xs text-fg-muted">
              {reviewMode === "offline"
                ? updateReview
                  ? "Update selected games while Steam is closed. DeckLink backs up shortcuts.vdf first."
                  : "Add selected games while Steam is closed. DeckLink backs up shortcuts.vdf first."
                : canCloseSteamForImport
                  ? updateReview
                    ? "Close Steam, update games and artwork offline, then reopen it."
                    : "Close Steam, add games and artwork offline, then reopen it."
                  : updateReview
                    ? "Update selected games and artwork in Steam. Steam stays open."
                    : "Add selected games and artwork in Steam. Steam stays open."}
            </p>
          </div>
          <Button
            variant="ghost"
            iconOnly
            onClick={close}
            disabled={busy || stoppingSteam}
            aria-label={updateReview ? "Close update review" : "Close import review"}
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
                  {updating
                    ? "Updating Steam shortcuts"
                    : "Adding games to Steam"}
                </p>
                <p className="text-[11px] tabular-nums text-fg-faint">
                  {progress.completed} of {progress.total}
                </p>
              </div>
              <ProgressBar
                label={
                  updating ? "Shortcut update progress" : "Import progress"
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
              {updating
                ? "Updating saved details and artwork…"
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
                {finished ? "Close" : "Cancel"}
              </Button>
              {hasCompleted && failedIds.length > 0 && !busy ? (
                <Button
                  variant="secondary"
                  onClick={() => void runImport(failedIds)}
                >
                  Retry failed
                </Button>
              ) : null}
              {updateDuplicateIds.length > 0 && !updatesOnly ? (
                <Button
                  variant="secondary"
                  onClick={() => void runUpdates(updateDuplicateIds)}
                  disabled={!readyToUpdate}
                  title={
                    updateChangesFields && !canUpdateShortcut
                      ? "This Steam client does not expose the shortcut update APIs DeckLink needs"
                      : updatesArtwork && !canUpdateArtwork
                        ? "This Steam client does not expose the artwork APIs DeckLink needs"
                        : "Update the existing Steam shortcut with the saved name and artwork"
                  }
                >
                  {updateLabel}
                </Button>
              ) : null}
              <Button
                variant="primary"
                onClick={() => {
                  if (finished) {
                    close();
                  } else if (canCloseSteamForImport) {
                    void closeSteamAndImport();
                  } else if (updatesOnly) {
                    void runUpdates(updateDuplicateIds);
                  } else {
                    void runImport(readyIds);
                  }
                }}
                disabled={
                  busy ||
                  stoppingSteam ||
                  (updatesOnly && !readyToUpdate) ||
                  (!finished &&
                    !canCloseSteamForImport &&
                    !updatesOnly &&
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
            {updateDuplicateIds.length > 0 && !hasCompleted ? (
              <p className="text-[11px] text-fg-faint">
                {updateDuplicateIds.length} ready to update
              </p>
            ) : readyIds.length > 0 && !hasCompleted ? (
              <p className="text-[11px] text-fg-faint">
                {readyIds.length} ready to add
              </p>
            ) : null}
          </div>
          <ul
            aria-label={updateReview ? "Games to update" : "Games to import"}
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
