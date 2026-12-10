import { Button } from "../../components/Button";
import { Icon } from "../../components/Icon";

type SelectionFooterProps = {
  selectedCount: number;
  hiddenCount: number;
  selectableCount: number;
  allVisibleSelected: boolean;
  visibleSelectableCount: number;
  applyingArtwork: boolean;
  artworkProgress: { completed: number; total: number } | null;
  artworkLoading: boolean;
  onToggleVisible: () => void;
  onSelectUnimported: () => void;
  onClear: () => void;
  onCancel: () => void;
  onReviewImport: () => void;
  onApplyOfficialArtwork: () => void;
  onResetFilters: () => void;
};

function footerButtonClass(extra = "") {
  return `min-h-11 ${extra}`;
}

export function SelectionFooter({
  selectedCount,
  hiddenCount,
  selectableCount,
  allVisibleSelected,
  visibleSelectableCount,
  applyingArtwork,
  artworkProgress,
  artworkLoading,
  onToggleVisible,
  onSelectUnimported,
  onClear,
  onCancel,
  onReviewImport,
  onApplyOfficialArtwork,
  onResetFilters,
}: SelectionFooterProps) {
  const artworkLabel = applyingArtwork
    ? artworkProgress
      ? `Applying artwork ${artworkProgress.completed}/${artworkProgress.total}…`
      : "Applying artwork…"
    : "Apply official artwork";

  return (
    <footer
      aria-label="Selection actions"
      className="flex min-h-16 shrink-0 flex-wrap items-center gap-2 border-t border-line bg-surface px-4 py-2 md:px-6"
    >
      <p
        className="mr-1 shrink-0 text-sm font-semibold text-fg tabular-nums"
        aria-live="polite"
      >
        {selectedCount} {selectedCount === 1 ? "game" : "games"} selected
      </p>

      <Button
        variant="secondary"
        size="sm"
        className={footerButtonClass()}
        onClick={onToggleVisible}
        disabled={visibleSelectableCount === 0}
      >
        {allVisibleSelected ? "Deselect visible" : "Select visible"}
      </Button>
      <Button
        variant="secondary"
        size="sm"
        className={footerButtonClass()}
        onClick={onSelectUnimported}
        disabled={selectableCount === 0}
      >
        Select unimported
      </Button>
      <Button
        variant="ghost"
        size="sm"
        className={footerButtonClass()}
        onClick={onClear}
        disabled={selectedCount === 0}
      >
        Clear
      </Button>

      {hiddenCount > 0 ? (
        <div className="flex min-w-0 items-center gap-2 text-[11px] text-warning">
          <Icon name="warning" className="size-[18px] shrink-0" />
          <span className="truncate">
            {hiddenCount} selected {hiddenCount === 1 ? "game is" : "games are"}{" "}
            hidden by filters
          </span>
          <Button
            variant="ghost"
            size="sm"
            className="min-h-11 shrink-0"
            onClick={onResetFilters}
          >
            Show all
          </Button>
        </div>
      ) : null}

      <div className="ml-auto flex flex-wrap items-center gap-2">
        {selectedCount > 0 ? (
          <Button
            variant="secondary"
            size="sm"
            className={footerButtonClass()}
            onClick={onApplyOfficialArtwork}
            disabled={applyingArtwork}
            title="Apply official artwork to the selected games"
          >
            {artworkLabel}
          </Button>
        ) : null}
        <Button
          variant="ghost"
          size="sm"
          className={footerButtonClass()}
          onClick={onCancel}
        >
          Cancel
        </Button>
        <Button
          variant="primary"
          size="sm"
          className={footerButtonClass()}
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
          <Icon name="chevron-right" className="size-[18px]" />
        </Button>
      </div>
    </footer>
  );
}
