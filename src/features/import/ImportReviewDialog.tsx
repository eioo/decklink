import {
  useEffect,
  useId,
  useRef,
  type KeyboardEvent,
} from "react";
import { Button } from "../../components/Button";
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
  const dialogRef = useRef<HTMLDivElement>(null);
  const onCloseRef = useRef(onClose);
  const {
    status,
    offlinePlan,
    setOfflinePlan,
    checking,
    checkError,
    canCreate,
    canUpdateArtwork,
    canPlanOffline,
    reviewMode,
    items,
    readyIds,
    planWarnings,
    loadReview,
  } = useImportReview({ api, candidates, artworkByCandidateId });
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
  });

  useEffect(() => {
    onCloseRef.current = onClose;
  }, [onClose]);

  useEffect(() => {
    const previous = document.activeElement;
    const first = dialogRef.current?.querySelector<HTMLElement>(
      "button:not(:disabled)",
    );
    first?.focus();

    return () => {
      if (previous instanceof HTMLElement) {
        previous.focus();
      }
    };
  }, []);

  function close() {
    if (!busy) {
      onClose();
    }
  }

  function trapFocus(event: KeyboardEvent<HTMLDivElement>) {
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      close();
      return;
    }
    if (event.key !== "Tab" || !dialogRef.current) {
      return;
    }

    const focusable = Array.from(
      dialogRef.current.querySelectorAll<HTMLElement>(
        "button:not(:disabled), input:not(:disabled), [href], select:not(:disabled), textarea:not(:disabled), [tabindex]:not([tabindex='-1'])",
      ),
    ).filter((element) => !element.hasAttribute("hidden"));
    if (focusable.length === 0) {
      return;
    }

    const first = focusable[0];
    const last = focusable[focusable.length - 1];
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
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
        Steam is closed · shortcuts are backed up and verified
      </span>
    </p>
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
          : readyIds.length === 0
            ? "Nothing new to add"
            : `Add ${readyIds.length} ${readyIds.length === 1 ? "game" : "games"} to Steam`;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-window/85 p-4"
      role="presentation"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) {
          close();
        }
      }}
    >
      <div
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby={headingId}
        onKeyDown={trapFocus}
        className="flex max-h-[calc(100vh-2rem)] w-full max-w-[640px] flex-col overflow-hidden rounded-lg border border-line bg-raised shadow-[0_18px_48px_rgba(0,0,0,0.5)]"
      >
        <div className="flex items-start justify-between gap-4 border-b border-line-subtle px-5 py-3">
          <div className="min-w-0">
            <h2 id={headingId} className="text-lg font-semibold text-fg">
              Review import
            </h2>
            <p className="mt-0.5 text-xs text-fg-muted">
              {reviewMode === "offline"
                ? "Add selected games while Steam is closed. DeckLink backs up shortcuts.vdf first."
                : "Add selected games and artwork to Steam. Steam stays open."}
            </p>
          </div>
          <Button
            variant="ghost"
            iconOnly
            onClick={close}
            disabled={busy}
            aria-label="Close import review"
            title="Close"
          >
            <Icon name="close" className="size-4" />
          </Button>
        </div>

        <div className="min-h-0 flex-1 overflow-y-auto px-5 py-4">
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
        </div>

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
              <Button variant="secondary" onClick={close} disabled={busy}>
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
                onClick={() =>
                  hasCompleted ? close() : void runImport(readyIds)
                }
                disabled={
                  busy ||
                  (!hasCompleted &&
                    (!readyToImport || readyIds.length === 0))
                }
              >
                {primaryLabel}
              </Button>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
