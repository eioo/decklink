import { Button } from "../../components/Button";
import { Icon } from "../../components/Icon";
import type { ScanProgress } from "../../types/discovery";

type LibraryStatusBarProps = {
  selectedCount: number;
  onClear: () => void;
  message: string | null;
  warning?: string | null;
  scanning: boolean;
  progress: ScanProgress | null;
};

export function LibraryStatusBar({
  selectedCount,
  onClear,
  message,
  warning = null,
  scanning,
  progress,
}: LibraryStatusBarProps) {
  const status = scanning
    ? `Scanning approved folders · ${progress?.directoriesVisited ?? 0} folders · ${
        progress?.filesInspected ?? 0
      } files · ${progress?.candidatesFound ?? 0} candidates`
    : message;

  return (
    // Selection count as a small raised chip; actions stay rail-scaled.
    <footer className="flex min-h-11 shrink-0 items-center gap-3 border-t border-line bg-sunken px-4 py-0.5 text-[11px] md:px-6">
      <span className="flex shrink-0 items-center gap-1.5 text-fg-muted">
        <Icon name="shield" className="size-3.5 text-fg-faint" />
        <span>Read-only</span>
      </span>
      <span className="hidden shrink-0 text-fg-faint sm:inline">
        No Steam writes
      </span>

      <span
        className="min-w-0 flex-1 truncate text-fg-faint"
        title={status ?? undefined}
        aria-live="polite"
      >
        {status}
      </span>

      {!scanning && warning ? (
        <span
          className="hidden max-w-[40%] min-w-0 truncate text-warning sm:inline"
          title={warning}
        >
          {warning}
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
      <Button
        variant="secondary"
        size="sm"
        disabled
        title="Import is not implemented in this read-only build"
      >
        Review import
      </Button>
    </footer>
  );
}
