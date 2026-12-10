import { Button } from "../../components/Button";
import { Icon } from "../../components/Icon";
import type { ScanProgress } from "../../types/discovery";
import type { SteamCatalogStatus } from "../../types/steam";
import { catalogPhaseLabel, formatBytes } from "../catalog/catalogFormat";

type LibraryHeaderStatusProps = {
  message: string | null;
  warning?: string | null;
  scanning: boolean;
  cancellingScan: boolean;
  progress: ScanProgress | null;
  catalogStatus: SteamCatalogStatus;
  onRetryCatalog: () => void;
};

export function LibraryHeaderStatus({
  message,
  warning = null,
  scanning,
  cancellingScan,
  progress,
  catalogStatus,
  onRetryCatalog,
}: LibraryHeaderStatusProps) {
  const status = cancellingScan ? "Cancelling scan…" : scanning ? "Scanning…" : message;
  const counts =
    scanning && !cancellingScan && progress
      ? `${progress.directoriesVisited} folders · ${progress.filesInspected} files · ${progress.candidatesFound} candidates`
      : null;
  const showCatalog = catalogStatus.phase !== "ready" || catalogStatus.refreshing;
  const catalogTotal = catalogStatus.totalBytes ?? 0;
  const catalogDownloading = catalogStatus.phase === "downloading";
  const catalogPercent =
    catalogDownloading && catalogTotal > 0
      ? Math.min(100, Math.round((catalogStatus.downloadedBytes / catalogTotal) * 100))
      : null;
  const catalogDetail = catalogPhaseLabel(catalogStatus.phase);
  const catalogAmount = catalogDownloading
    ? catalogPercent === null
      ? formatBytes(catalogStatus.downloadedBytes)
      : `${catalogPercent}%`
    : null;

  return (
    <div className="mx-auto mt-2 flex min-h-4 max-w-[1500px] items-center gap-x-4 text-xs text-fg-muted">
      <div
        className={status ? "min-w-0 truncate tabular-nums" : "sr-only"}
        title={[status, counts].filter(Boolean).join(" ")}
      >
        <span role="status">{status}</span>
        {counts ? <span className="ml-2">{counts}</span> : null}
      </div>

      {warning ? (
        <p className="flex min-w-0 items-center gap-1.5 text-warning" title={warning}>
          <Icon name="warning" className="size-4 shrink-0" />
          <span className="truncate">{warning}</span>
        </p>
      ) : null}

      {showCatalog ? (
        <div
          className="flex min-w-0 items-center gap-x-2"
          title={catalogStatus.lastError ?? catalogDetail}
        >
          <span role="status" className="truncate">
            {catalogDetail}
          </span>
          {catalogAmount ? <span className="tabular-nums">{catalogAmount}</span> : null}
          {catalogStatus.phase === "error" ? (
            <Button variant="ghost" size="sm" className="min-h-10" onClick={onRetryCatalog}>
              Retry catalog
            </Button>
          ) : null}
        </div>
      ) : null}
    </div>
  );
}
