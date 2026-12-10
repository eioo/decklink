import { ErrorBanner } from "../../components/ErrorBanner";
import type { FailedTargetSave } from "./useLibraryTargetSave";

type LibraryErrorBannersProps = {
  libraryError: string | null;
  scanError: string | null;
  targetError: FailedTargetSave | null;
  rootsError: string | null;
  artworkError: string | null;
  onRetryLibrary: () => void;
  onRetryScan: () => void;
  onRetryTarget: () => void;
  onDismissRoots: () => void;
  onRetryArtwork: () => void;
};

export function LibraryErrorBanners({
  libraryError,
  scanError,
  targetError,
  rootsError,
  artworkError,
  onRetryLibrary,
  onRetryScan,
  onRetryTarget,
  onDismissRoots,
  onRetryArtwork,
}: LibraryErrorBannersProps) {
  const hasErrors =
    libraryError ||
    scanError ||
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
