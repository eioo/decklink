import { Button } from "../../components/Button";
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
    <aside className="flex flex-col border-line-subtle sm:border-l sm:pl-5">
      <div>
        <p className="text-xs font-medium text-fg-muted">Artwork</p>
        <p className="mt-0.5 text-[11px] text-fg-faint" aria-live="polite">
          {artwork
            ? `${source} · ${count} ${count === 1 ? "image" : "images"} selected`
            : "No artwork selected."}
        </p>
      </div>

      {portrait ? (
        <img
          src={portrait.thumbUrl}
          alt=""
          loading="lazy"
          className="mt-2 h-[198px] w-[132px] self-center rounded-md border border-line bg-sunken object-cover"
        />
      ) : (
        <span className="mt-2 flex h-[198px] w-[132px] items-center justify-center self-center rounded-md border border-line bg-sunken text-fg-faint">
          <Icon name="controller" className="size-8" />
        </span>
      )}

      <div className="mt-3 flex flex-col gap-2">
        <Button
          variant="secondary"
          className="w-full"
          onClick={onChoose}
          disabled={disabled || busy || deleting}
        >
          Choose artwork
        </Button>
        <Button
          variant="secondary"
          className="w-full"
          onClick={onUseOfficial}
          disabled={disabled || busy || deleting || !titleReady}
        >
          {busy ? "Finding artwork…" : "Use official artwork"}
        </Button>
        {artwork ? (
          <Button
            variant="secondary"
            className="w-full"
            onClick={onDelete}
            disabled={disabled || busy || deleting}
          >
            <Icon name="trash" className="size-4" />
            {deleting ? "Deleting…" : "Delete artwork"}
          </Button>
        ) : null}
      </div>

      {error ? (
        <p
          role="alert"
          className="mt-2 rounded-md border border-danger/30 bg-danger/10 px-2.5 py-2 text-[11px] leading-relaxed text-fg-muted"
        >
          {error}
        </p>
      ) : null}

      <p className="mt-2 text-[11px] leading-relaxed text-fg-faint">
        Saved locally; not written to Steam.
      </p>
    </aside>
  );
}
