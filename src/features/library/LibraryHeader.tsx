import { Button } from "../../components/Button";
import { DropdownMenu } from "../../components/DropdownMenu";
import { Icon } from "../../components/Icon";

type LibraryHeaderProps = {
  gameCount: number;
  scanFolderCount: number;
  selectableCount: number;
  selectionMode: boolean;
  scanning: boolean;
  rootsBusy: boolean;
  addingExecutable: boolean;
  onToggleSelection: () => void;
  onRescan: () => void;
  onAddFolder: () => void;
  onAddExecutable: () => void;
};

export function LibraryHeader({
  gameCount,
  scanFolderCount,
  selectableCount,
  selectionMode,
  scanning,
  rootsBusy,
  addingExecutable,
  onToggleSelection,
  onRescan,
  onAddFolder,
  onAddExecutable,
}: LibraryHeaderProps) {
  return (
    <header className="shrink-0 bg-window px-4 pt-5 pb-3 md:px-6">
      <div className="mx-auto flex w-full max-w-[1500px] flex-wrap items-start justify-between gap-3">
        <div className="min-w-0">
          <h1 className="text-[27px] font-semibold leading-tight tracking-[-0.04em] text-fg">
            Library
          </h1>
          <p className="mt-1 text-[13px] text-fg-muted">
            {gameCount} {gameCount === 1 ? "game" : "games"}
            <span aria-hidden="true" className="mx-1.5 text-fg-faint">
              ·
            </span>
            {scanFolderCount} scan{" "}
            {scanFolderCount === 1 ? "folder" : "folders"}
          </p>
        </div>

        <div className="ml-auto flex flex-wrap items-center gap-2">
          <Button
            variant="secondary"
            onClick={onToggleSelection}
            disabled={!selectionMode && selectableCount === 0}
            aria-pressed={selectionMode}
          >
            {selectionMode ? "Cancel selection" : "Select games"}
          </Button>
          <Button
            variant="secondary"
            iconOnly
            onClick={onRescan}
            disabled={scanning || scanFolderCount === 0}
            aria-label="Rescan games"
            title={
              scanFolderCount === 0
                ? "Add and approve a games folder first"
                : scanning
                  ? "A scan is already running"
                  : "Rescan approved folders"
            }
          >
            <Icon
              name="refresh"
              className={`size-[18px] ${scanning ? "motion-safe:animate-spin" : ""}`}
            />
          </Button>
          <DropdownMenu
            className="library-add-games"
            label="Add games"
            icon="plus"
            variant="primary"
            items={[
              {
                id: "folder",
                label: rootsBusy ? "Updating folders…" : "Add folder",
                icon: "folder",
                disabled: rootsBusy,
                onSelect: onAddFolder,
              },
              {
                id: "executable",
                label: addingExecutable
                  ? "Adding executable…"
                  : "Add executable",
                icon: "file-plus",
                disabled: addingExecutable,
                onSelect: onAddExecutable,
              },
            ]}
          />
        </div>
      </div>
    </header>
  );
}
