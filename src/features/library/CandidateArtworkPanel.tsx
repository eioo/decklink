import { useState, type RefObject } from "react";
import { Button } from "../../components/Button";
import { ErrorBanner } from "../../components/ErrorBanner";
import { Icon } from "../../components/Icon";
import type { CandidateArtwork } from "../../types/artwork";
import { SavedArtworkDialog } from "../artwork/SavedArtworkDialog";

type CandidateArtworkPanelProps = {
  artwork: CandidateArtwork | null;
  gameTitle: string;
  disabled: boolean;
  busy: boolean;
  deleting: boolean;
  titleReady: boolean;
  error: string | null;
  officialButtonRef: RefObject<HTMLButtonElement | null>;
  onChoose: () => void;
  onUseOfficial: () => void;
  onDelete: () => void;
};

export function CandidateArtworkPanel({
  artwork,
  gameTitle,
  disabled,
  busy,
  deleting,
  titleReady,
  error,
  officialButtonRef,
  onChoose,
  onUseOfficial,
  onDelete,
}: CandidateArtworkPanelProps) {
  const [previewOpen, setPreviewOpen] = useState(false);
  const count = artwork?.choices.length ?? 0;
  const source = artwork?.provider === "steam-store" ? "Steam Store" : "SteamGridDB";
  const actionsDisabled = disabled || busy || deleting;

  return (
    <div className="space-y-2">
      <p className="text-xs text-fg-muted" aria-live="polite">
        {count > 0
          ? `${count} ${count === 1 ? "image" : "images"} saved · ${source}`
          : "No artwork saved yet."}
      </p>
      {count > 0 ? (
        <Button
          className="w-full"
          onClick={() => setPreviewOpen(true)}
          disabled={actionsDisabled}
          aria-haspopup="dialog"
        >
          <Icon name="image" className="size-4" />
          View saved artwork
        </Button>
      ) : null}
      <Button
        ref={officialButtonRef}
        className="w-full"
        onClick={onUseOfficial}
        disabled={actionsDisabled || !titleReady}
      >
        {busy ? "Finding artwork…" : "Use official artwork"}
      </Button>
      <Button className="w-full" onClick={onChoose} disabled={actionsDisabled}>
        Use SteamGridDB
      </Button>
      {artwork ? (
        <Button variant="danger" size="sm" onClick={onDelete} disabled={actionsDisabled}>
          <Icon name="trash" className="size-4" />
          {deleting ? "Deleting…" : "Delete artwork"}
        </Button>
      ) : null}
      {error ? <ErrorBanner variant="inline" message={error} /> : null}
      {previewOpen && artwork ? (
        <SavedArtworkDialog
          artwork={artwork}
          gameTitle={gameTitle}
          source={source}
          onClose={() => setPreviewOpen(false)}
        />
      ) : null}
    </div>
  );
}
