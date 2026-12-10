import { Button } from "../../components/Button";
import { ErrorBanner } from "../../components/ErrorBanner";
import { Icon } from "../../components/Icon";
import type { CandidateArtwork } from "../../types/artwork";

type CandidateArtworkPanelProps = {
  artwork: CandidateArtwork | null;
  disabled: boolean;
  busy: boolean;
  deleting: boolean;
  titleReady: boolean;
  error: string | null;
  onChoose: () => void;
  onUseOfficial: () => void;
  onDelete: () => void;
};

export function CandidateArtworkPanel({
  artwork,
  disabled,
  busy,
  deleting,
  titleReady,
  error,
  onChoose,
  onUseOfficial,
  onDelete,
}: CandidateArtworkPanelProps) {
  const portrait = artwork?.choices.find(
    (choice) => choice.category === "portrait",
  )?.asset;
  const count = artwork?.choices.length ?? 0;
  const source = artwork?.provider === "steam-store" ? "Steam Store" : "SteamGridDB";

  return (
    <div className="flex gap-3">
      {portrait ? (
        <img
          src={portrait.thumbUrl}
          alt=""
          loading="lazy"
          className="h-[126px] w-[84px] shrink-0 rounded-md border border-line bg-sunken object-cover"
        />
      ) : (
        <span className="flex h-[126px] w-[84px] shrink-0 items-center justify-center rounded-md border border-line bg-sunken text-fg-faint">
          <Icon name="controller" className="size-7" />
        </span>
      )}

      <div className="min-w-0 flex-1">
        <p className="text-[11px] text-fg-faint" aria-live="polite">
          {artwork
            ? `${source} · ${count} ${count === 1 ? "image" : "images"} selected`
            : "No artwork selected."}
        </p>

        <div className="mt-2 flex flex-col gap-1.5">
          <Button
            variant="secondary"
            size="sm"
            className="w-full"
            onClick={onChoose}
            disabled={disabled || busy || deleting}
          >
            Choose artwork
          </Button>
          <Button
            variant="secondary"
            size="sm"
            className="w-full"
            onClick={onUseOfficial}
            disabled={disabled || busy || deleting || !titleReady}
          >
            {busy ? "Finding artwork…" : "Use official artwork"}
          </Button>
          {artwork ? (
            <Button
              variant="ghost"
              size="sm"
              className="w-full text-danger hover:bg-danger/10"
              onClick={onDelete}
              disabled={disabled || busy || deleting}
            >
              <Icon name="trash" className="size-[18px]" />
              {deleting ? "Deleting…" : "Delete artwork"}
            </Button>
          ) : null}
        </div>

        {error ? (
          <ErrorBanner variant="inline" className="mt-2" message={error} />
        ) : null}

        <p className="mt-2 text-[10px] leading-relaxed text-fg-faint">
          Saved locally; not written to Steam.
        </p>
      </div>
    </div>
  );
}
