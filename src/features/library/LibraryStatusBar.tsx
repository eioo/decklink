import { Button } from "../../components/Button";
import { Icon } from "../../components/Icon";
import type { ScanProgress } from "../../types/discovery";
import type { SteamCatalogStatus } from "../../types/steam";
import { catalogPhaseLabel, formatBytes } from "../catalog/catalogFormat";

type LibraryStatusBarProps = {
  message: string | null;
  warning?: string | null;
  scanning: boolean;
  progress: ScanProgress | null;
  onCancelScan: () => void;
  catalogStatus: SteamCatalogStatus;
  onRetryCatalog: () => void;
};

export function LibraryStatusBar({
  message,
  warning = null,
  scanning,
  progress,
  onCancelScan,
  catalogStatus,
  onRetryCatalog,
}: LibraryStatusBarProps) {
  const status = scanning
    ? `Scanning · ${progress?.directoriesVisited ?? 0} folders · ${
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

  return (
    <footer className="flex min-h-11 shrink-0 items-center gap-3 border-t border-line bg-sunken px-4 py-0.5 text-[11px] md:px-6">
      <span className="hidden shrink-0 items-center gap-1.5 text-fg-faint sm:flex">
        <Icon name="shield" className="size-[18px]" />
        <span>Protected writes</span>
      </span>

      <span
        className="min-w-0 flex-1 truncate text-fg-faint"
        title={status ?? undefined}
        aria-live="polite"
      >
        {status}
      </span>

      {scanning ? (
        <Button
          variant="ghost"
          size="sm"
          className="min-h-9"
          onClick={onCancelScan}
        >
          Cancel scan
        </Button>
      ) : null}

      {!scanning && warning ? (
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
    </footer>
  );
}
