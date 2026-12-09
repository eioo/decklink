import { useId, useRef, type KeyboardEvent } from "react";
import { BrandMark } from "../../components/NavRail";
import { Button } from "../../components/Button";
import type { SteamCatalogStatus } from "../../types/steam";
import { CatalogProgress } from "./CatalogProgress";

type CatalogLoadingScreenProps = {
  status: SteamCatalogStatus;
  onRetry: () => void;
  onSkip: () => void;
};

export function CatalogLoadingScreen({
  status,
  onRetry,
  onSkip,
}: CatalogLoadingScreenProps) {
  const headingId = useId();
  const dialogRef = useRef<HTMLDivElement>(null);
  const failed = status.phase === "error";

  function trapFocus(event: KeyboardEvent<HTMLDivElement>) {
    if (event.key === "Escape") {
      event.preventDefault();
      onSkip();
      return;
    }
    if (event.key !== "Tab") {
      return;
    }
    const focusable = Array.from(
      dialogRef.current?.querySelectorAll<HTMLElement>(
        "button:not(:disabled)",
      ) ?? [],
    );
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

  return (
    <div
      ref={dialogRef}
      className="fixed inset-0 z-[80] flex items-center justify-center bg-window/95 p-4"
      role="dialog"
      aria-modal="true"
      aria-labelledby={headingId}
      onKeyDown={trapFocus}
    >
      <div className="w-full max-w-[440px] rounded-lg border border-line bg-raised p-6 shadow-[0_18px_48px_rgba(0,0,0,0.5)]">
        <div className="flex items-center gap-3">
          <BrandMark className="size-10" />
          <div>
            <p className="text-[11px] font-medium text-fg-faint">DeckLink</p>
            <h2 id={headingId} className="text-lg font-semibold text-fg">
              {failed ? "Steam catalog unavailable" : "Preparing Steam catalog"}
            </h2>
          </div>
        </div>

        <p className="mt-4 text-xs leading-relaxed text-fg-muted">
          DeckLink downloads a verified daily snapshot of Steam game names and
          App IDs. It stays local and makes official Steam artwork resolution
          fast and predictable.
        </p>

        <div className="mt-5 rounded-md border border-line-subtle bg-surface px-3.5 py-3">
          <CatalogProgress status={status} />
          {failed && status.lastError ? (
            <p role="alert" className="mt-2 text-[11px] leading-relaxed text-danger">
              {status.lastError}
            </p>
          ) : null}
          {!status.totalBytes && status.phase === "downloading" ? (
            <p className="mt-2 text-[11px] leading-relaxed text-fg-faint">
              The server did not report a total size. The received amount is
              shown above.
            </p>
          ) : null}
        </div>

        <p className="mt-3 text-[11px] leading-relaxed text-fg-faint">
          You can continue without the catalog. DeckLink falls back to an exact
          Steam Store search for official artwork.
        </p>

        <div className="mt-5 flex flex-wrap justify-end gap-2">
          {failed ? (
            <Button autoFocus variant="primary" onClick={onRetry}>
              Retry
            </Button>
          ) : null}
          <Button autoFocus={!failed} variant="secondary" onClick={onSkip}>
            {failed ? "Continue without catalog" : "Skip download"}
          </Button>
        </div>
      </div>
    </div>
  );
}
