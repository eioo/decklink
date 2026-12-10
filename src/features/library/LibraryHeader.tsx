import type { ReactNode, RefObject } from "react";
import { Button } from "../../components/Button";
import { Icon } from "../../components/Icon";

type LibraryHeaderProps = {
  gameCount: number;
  scanFolderCount: number;
  selectableCount: number;
  selectionMode: boolean;
  selectionButtonRef: RefObject<HTMLButtonElement | null>;
  reviewCount: number;
  artworkLoading: boolean;
  reviewHint: string;
  onReviewImport: () => void;
  artworkDisabled: boolean;
  artworkButtonRef: RefObject<HTMLButtonElement | null>;
  onApplyArtwork: () => void;
  scanning: boolean;
  cancellingScan: boolean;
  status: ReactNode;
  onToggleSelection: () => void;
  onRescan: () => void;
  onCancelScan: () => void;
};

export function LibraryHeader({
  gameCount,
  scanFolderCount,
  selectableCount,
  selectionMode,
  selectionButtonRef,
  reviewCount,
  artworkLoading,
  reviewHint,
  onReviewImport,
  artworkDisabled,
  artworkButtonRef,
  onApplyArtwork,
  scanning,
  cancellingScan,
  status,
  onToggleSelection,
  onRescan,
  onCancelScan,
}: LibraryHeaderProps) {
  const scanLabel = cancellingScan ? "Cancelling scan…" : scanning ? "Cancel scan" : "Rescan games";

  return (
    <header className="shrink-0 bg-window px-4 pt-5 pb-1 md:px-6">
      <div className="mx-auto flex w-full max-w-[1500px] flex-wrap items-center justify-between gap-3">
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
            ref={selectionButtonRef}
            variant="secondary"
            className="min-w-[116px]"
            onClick={onToggleSelection}
            disabled={!selectionMode && selectableCount === 0}
          >
            {selectionMode ? "Exit selection" : "Select games"}
          </Button>
          <Button
            variant="secondary"
            iconOnly
            onClick={cancellingScan ? undefined : scanning ? onCancelScan : onRescan}
            disabled={!scanning && scanFolderCount === 0}
            aria-disabled={cancellingScan || undefined}
            aria-label={scanLabel}
            className={cancellingScan ? "opacity-60" : ""}
            title={
              scanning
                ? scanLabel
                : scanFolderCount === 0
                ? "Add and approve a games folder first"
                : "Rescan approved folders"
            }
          >
            <Icon
              name={scanning ? "close" : "refresh"}
              className="size-[18px]"
            />
          </Button>
          <Button ref={artworkButtonRef} onClick={onApplyArtwork} disabled={artworkDisabled} aria-haspopup="dialog">
            Apply official artwork
          </Button>
            <Button
              variant="primary"
              onClick={onReviewImport}
              disabled={reviewCount === 0 || artworkLoading}
              aria-haspopup="dialog"
              title={artworkLoading ? "Waiting for saved artwork" : reviewHint}
            >
              Review import
              <Icon name="chevron-right" className="size-[18px]" />
            </Button>
        </div>
      </div>
      {status}
    </header>
  );
}
