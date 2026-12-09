import { Button } from "../../components/Button";
import { Icon } from "../../components/Icon";
import type { ScanProgress } from "../../types/discovery";
import type { SteamCatalogStatus } from "../../types/steam";
import { catalogPhaseLabel, formatBytes } from "../catalog/catalogFormat";

type LibraryStatusBarProps = {
  selectedCount: number;
  onClear: () => void;
  message: string | null;
  warning?: string | null;
  scanning: boolean;
  progress: ScanProgress | null;
  catalogStatus: SteamCatalogStatus;
  onRetryCatalog: () => void;
  onApplyOfficialArtwork: () => void;
  applyingArtwork: boolean;
  artworkProgress: { completed: number; total: number } | null;
  artworkLoading: boolean;
  onReviewImport: () => void;
};

export function LibraryStatusBar({
  selectedCount,
  onClear,
  message,
  warning = null,
  scanning,
  progress,
  catalogStatus,
  onRetryCatalog,
  onApplyOfficialArtwork,
  applyingArtwork,
  artworkProgress,
  artworkLoading,
  onReviewImport,
}: LibraryStatusBarProps) {
  const status = scanning
    ? `Scanning approved folders · ${progress?.directoriesVisited ?? 0} folders · ${
        progress?.filesInspected ?? 0
      } files · ${progress?.candidatesFound ?? 0} candidates`
    : message;
  const catalogTotal = catalogStatus.totalBytes ?? 0;
  const catalogDownloading = catalogStatus.phase === "downloading";
  const catalogPercent =
    catalogDownloading && catalogTotal > 0
      ? Math.min(
          100,
          Math.round((catalogStatus.downloadedBytes / catalogTotal) * 100),
        )
      : null;
  const catalogDetail = catalogPhaseLabel(catalogStatus.phase);
  const catalogAmount = catalogDownloading
    ? catalogPercent === null
      ? formatBytes(catalogStatus.downloadedBytes)
      : `${catalogPercent}%`
    : null;
  const artworkLabel = applyingArtwork
    ? artworkProgress
      ? `Applying artwork ${artworkProgress.completed}/${artworkProgress.total}…`
      : "Applying artwork…"
    : "Apply official artwork";

  return (
    // Selection count as a small raised chip; actions stay rail-scaled.
    <footer className="flex min-h-11 shrink-0 items-center gap-3 border-t border-line bg-sunken px-4 py-0.5 text-[11px] md:px-6">
      <span className="flex shrink-0 items-center gap-1.5 text-fg-muted">
        <Icon name="shield" className="size-3.5 text-fg-faint" />
        <span>Protected writes</span>
      </span>
      <span className="hidden shrink-0 text-fg-faint sm:inline">
        Confirmation required
      </span>

      <span
        className="min-w-0 flex-1 truncate text-fg-faint"
        title={status ?? undefined}
        aria-live="polite"
      >
        {status}
      </span>

      {!scanning && warning && selectedCount === 0 ? (
        <span
          className="hidden max-w-[30%] min-w-0 truncate text-warning sm:inline"
          title={warning}
        >
          {warning}
        </span>
      ) : null}

      {catalogStatus.phase !== "ready" || catalogStatus.refreshing ? (
        <span
          className="hidden min-w-0 shrink-0 items-center gap-1.5 text-fg-faint md:flex"
          title={catalogStatus.lastError ?? `Steam catalog: ${catalogDetail}`}
          aria-live="polite"
        >
          <span className="shrink-0">Catalog</span>
          <span className="min-w-0 truncate text-fg-muted">
            {catalogDetail}
          </span>
          {catalogAmount ? (
            <span className="shrink-0 tabular-nums">{catalogAmount}</span>
          ) : null}
          {catalogStatus.phase === "error" ? (
            <Button variant="ghost" size="sm" onClick={onRetryCatalog}>
              Retry
            </Button>
          ) : null}
        </span>
      ) : null}

      <span
        className="shrink-0 rounded border border-line-subtle bg-raised px-2 py-0.5 text-fg-muted tabular-nums"
        aria-live="polite"
      >
        {selectedCount} {selectedCount === 1 ? "game" : "games"} selected
      </span>
      {selectedCount > 0 ? (
        <Button variant="ghost" size="sm" onClick={onClear}>
          Clear
        </Button>
      ) : null}
      {selectedCount > 0 ? (
        <Button
          variant="secondary"
          size="sm"
          onClick={onApplyOfficialArtwork}
          disabled={applyingArtwork}
          title="Apply official artwork to the selected games"
        >
          {artworkLabel}
        </Button>
      ) : null}
      <Button
        variant="secondary"
        size="sm"
        onClick={onReviewImport}
        disabled={selectedCount === 0 || artworkLoading}
        title={
          selectedCount === 0
            ? "Select at least one new game first"
            : artworkLoading
              ? "Loading saved artwork"
              : "Review the selected games before adding them to Steam"
        }
      >
        Review import
      </Button>
    </footer>
  );
}
