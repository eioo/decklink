import { ErrorBanner } from "../../components/ErrorBanner";
import type { FailedTargetSave } from "./useLibraryTargetSave";

type LibraryErrorBannersProps = {
  libraryError: string | null;
  scanError: string | null;
  folderError: string | null;
  executableError: string | null;
  targetError: FailedTargetSave | null;
  rootsError: string | null;
  artworkError: string | null;
  onRetryLibrary: () => void;
  onRetryScan: () => void;
  onRetryFolder: () => void;
  onRetryExecutable: () => void;
  onRetryTarget: () => void;
  onDismissRoots: () => void;
  onRetryArtwork: () => void;
};

export function LibraryErrorBanners({
  libraryError,
  scanError,
  folderError,
  executableError,
  targetError,
  rootsError,
  artworkError,
  onRetryLibrary,
  onRetryScan,
  onRetryFolder,
  onRetryExecutable,
  onRetryTarget,
  onDismissRoots,
  onRetryArtwork,
}: LibraryErrorBannersProps) {
  const hasErrors =
    libraryError ||
    scanError ||
    folderError ||
    executableError ||
    targetError ||
    rootsError ||
    artworkError;

  if (!hasErrors) {
    return null;
  }

  return (
    <div className="mb-3 space-y-2">
      {libraryError ? (
        <ErrorBanner
          title="Library unavailable"
          message={libraryError}
          onRetry={onRetryLibrary}
        />
      ) : null}
      {scanError ? (
        <ErrorBanner
          title="Scan failed"
          message={scanError}
          onRetry={onRetryScan}
        />
      ) : null}
      {folderError ? (
        <ErrorBanner
          title="Folder action failed"
          message={folderError}
          onRetry={onRetryFolder}
        />
      ) : null}
      {executableError ? (
        <ErrorBanner
          title="Executable action failed"
          message={executableError}
          onRetry={onRetryExecutable}
        />
      ) : null}
      {targetError ? (
        <ErrorBanner
          title="Launch target not saved"
          message={targetError.message}
          onRetry={onRetryTarget}
        />
      ) : null}
      {rootsError ? (
        <ErrorBanner
          title="Scan roots unavailable"
          message={rootsError}
          onRetry={onDismissRoots}
          retryLabel="Dismiss"
        />
      ) : null}
      {artworkError ? (
        <ErrorBanner
          title="Artwork selections unavailable"
          message={artworkError}
          onRetry={onRetryArtwork}
        />
      ) : null}
    </div>
  );
}
