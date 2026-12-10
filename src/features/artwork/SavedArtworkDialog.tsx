import { useId, useState } from "react";
import { Button } from "../../components/Button";
import { Dialog } from "../../components/Dialog";
import { Icon } from "../../components/Icon";
import {
  artworkCategoryLabels,
  type ArtworkAsset,
  type ArtworkCategory,
  type CandidateArtwork,
} from "../../types/artwork";

const previewOrder: ArtworkCategory[] = ["hero", "portrait", "landscape", "logo", "icon"];
const previewShape: Record<ArtworkCategory, string> = {
  hero: "aspect-[1920/620]",
  portrait: "aspect-[2/3]",
  landscape: "aspect-[2/1]",
  logo: "aspect-[2/1]",
  icon: "aspect-square max-w-20",
};

function ArtworkPreview({ category, asset }: { category: ArtworkCategory; asset?: ArtworkAsset }) {
  const [failed, setFailed] = useState(false);
  const label = artworkCategoryLabels[category];

  return (
    <figure className={category === "hero" ? "col-span-full min-w-0" : "min-w-0"}>
      <figcaption className="mb-1.5 text-xs font-medium text-fg-muted">{label}</figcaption>
      <div
        className={`flex w-full items-center justify-center overflow-hidden rounded-md ${previewShape[category]} ${!asset || failed ? "border border-line bg-sunken" : ""}`}
      >
        {asset && !failed ? (
          <img
            src={asset.url}
            alt={`${label} artwork`}
            decoding="async"
            onError={() => setFailed(true)}
            className={
              category === "icon"
                ? "max-h-full max-w-full object-contain"
                : "size-full object-contain object-top"
            }
          />
        ) : (
          <p className="flex flex-col items-center gap-1 px-1 text-center text-xs text-fg-muted">
            <Icon name="image" className="size-4 text-fg-faint" />
            {asset ? "Preview unavailable" : "Not saved"}
          </p>
        )}
      </div>
      {asset?.author ? (
        <p className="mt-1 break-words text-[11px] text-fg-muted">By {asset.author}</p>
      ) : null}
    </figure>
  );
}

export function SavedArtworkDialog({
  artwork,
  gameTitle,
  source,
  onClose,
}: {
  artwork: CandidateArtwork;
  gameTitle: string;
  source: string;
  onClose: () => void;
}) {
  const headingId = useId();

  return (
    <Dialog
      labelledBy={headingId}
      onClose={onClose}
      layer={60}
      className="flex max-w-[760px] flex-col [@media(max-height:650px)]:max-w-[660px]"
      bodyClassName="min-h-0 overflow-y-auto overscroll-contain px-4 py-4 sm:px-6"
      header={
        <div className="flex shrink-0 items-start justify-between gap-3 border-b border-line px-4 py-3 sm:px-6">
          <div className="min-w-0">
            <h2 id={headingId} className="text-lg font-semibold text-fg">
              Saved artwork
            </h2>
            <p className="break-words text-xs text-fg-muted">
              {gameTitle} · {source}
            </p>
          </div>
          <Button variant="ghost" iconOnly aria-label="Close saved artwork" onClick={onClose}>
            <Icon name="close" className="size-[18px]" />
          </Button>
        </div>
      }
    >
      <div className="grid grid-cols-[minmax(0,1fr)_minmax(0,1.65fr)] items-start gap-4 sm:grid-cols-[minmax(0,1fr)_minmax(0,2fr)_minmax(0,1.35fr)_minmax(0,0.65fr)]">
        {previewOrder.map((category) => {
          const asset = artwork.choices.find((choice) => choice.category === category)?.asset;
          return (
            <ArtworkPreview
              key={`${category}-${asset?.url ?? "empty"}`}
              category={category}
              asset={asset}
            />
          );
        })}
      </div>
    </Dialog>
  );
}
