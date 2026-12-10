import { Button } from "../../components/Button";
import { Icon } from "../../components/Icon";

type SelectionFooterProps = {
  selectedCount: number;
  hiddenCount: number;
  allVisibleSelected: boolean;
  visibleSelectableCount: number;
  onToggleVisible: () => void;
  onClear: () => void;
  onResetFilters: () => void;
};

export function SelectionFooter({
  selectedCount,
  hiddenCount,
  allVisibleSelected,
  visibleSelectableCount,
  onToggleVisible,
  onClear,
  onResetFilters,
}: SelectionFooterProps) {
  return (
    <footer
      aria-label="Selection actions"
      className="shrink-0 border-t border-line bg-surface px-4 py-2 md:px-6"
    >
      <div className="mx-auto flex min-h-11 max-w-[1500px] flex-wrap items-center justify-between gap-x-4 gap-y-2">
        <div className="flex flex-wrap items-center gap-2">
          <p className="mr-1 text-sm font-semibold text-fg tabular-nums" role="status">
            {selectedCount} {selectedCount === 1 ? "game" : "games"} selected
          </p>
          <Button
            variant="secondary"
            size="sm"
            className="min-h-11"
            onClick={onToggleVisible}
            disabled={visibleSelectableCount === 0}
          >
            {allVisibleSelected ? "Deselect shown" : "Select all shown"}
          </Button>
          <Button
            variant="ghost"
            size="sm"
            className="min-h-11"
            onClick={onClear}
            disabled={selectedCount === 0}
          >
            Deselect all
          </Button>
        </div>
        {hiddenCount > 0 ? (
          <div className="flex w-full flex-wrap items-center gap-x-2 text-xs text-warning">
            <Icon name="warning" className="size-[18px] shrink-0" />
            <span role="status">
              {hiddenCount} selected {hiddenCount === 1 ? "game is" : "games are"}{" "}
              hidden by filters
            </span>
            <Button variant="ghost" size="sm" className="min-h-10" onClick={onResetFilters}>
              Show all
            </Button>
          </div>
        ) : null}
      </div>
    </footer>
  );
}
