import { ProgressBar } from "../../components/ProgressBar";
import type { SteamCatalogStatus } from "../../types/steam";
import { catalogPhaseLabel, formatBytes } from "./catalogFormat";

type CatalogProgressProps = {
  status: SteamCatalogStatus;
};

export function CatalogProgress({ status }: CatalogProgressProps) {
  const total = status.totalBytes ?? 0;
  const downloading = status.phase === "downloading";
  const determinate = downloading && total > 0;
  const percent = determinate
    ? Math.min(100, Math.round((status.downloadedBytes / total) * 100))
    : null;
  const valueText = downloading
    ? determinate
      ? `${formatBytes(status.downloadedBytes)} of ${formatBytes(total)} downloaded`
      : `${formatBytes(status.downloadedBytes)} downloaded`
    : catalogPhaseLabel(status.phase);

  return (
    <div>
      <div className="flex items-baseline justify-between gap-3">
        <p className="text-xs font-medium text-fg-muted" aria-live="polite">
          {catalogPhaseLabel(status.phase)}
        </p>
        {downloading ? (
          <p className="text-[11px] tabular-nums text-fg-faint">
            {determinate ? `${percent}%` : formatBytes(status.downloadedBytes)}
          </p>
        ) : null}
      </div>

      {status.phase === "error" ? null : (
        <ProgressBar
          label="Steam catalog progress"
          value={status.downloadedBytes}
          max={total}
          valueText={valueText}
          indeterminate={!determinate}
          className="mt-2"
        />
      )}

      {downloading && determinate ? (
        <p className="mt-1.5 text-[11px] tabular-nums text-fg-faint">
          {formatBytes(status.downloadedBytes)} of {formatBytes(total)}
        </p>
      ) : null}
    </div>
  );
}
