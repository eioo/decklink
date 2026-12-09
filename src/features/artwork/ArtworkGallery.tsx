import { Button } from "../../components/Button";
import { Icon } from "../../components/Icon";
import {
  artworkCategories,
  artworkCategoryLabels,
  type ArtworkAsset,
  type ArtworkCategory,
} from "../../types/artwork";
import {
  categoryAspect,
  categoryGrid,
  categoryObjectFit,
} from "./artworkPresentation";

type ArtworkGalleryProps = {
  category: ArtworkCategory;
  onCategoryChange: (category: ArtworkCategory) => void;
  choices: Partial<Record<ArtworkCategory, ArtworkAsset>>;
  assets: Partial<Record<ArtworkCategory, ArtworkAsset[]>>;
  loading: boolean;
  error: string | null;
  onRetry: () => void;
  onToggleChoice: (asset: ArtworkAsset) => void;
};

export function ArtworkGallery({
  category,
  onCategoryChange,
  choices,
  assets,
  loading,
  error,
  onRetry,
  onToggleChoice,
}: ArtworkGalleryProps) {
  const selectedCount = artworkCategories.filter(
    (value) => choices[value] !== undefined,
  ).length;
  const categoryAssets = assets[category];

  return (
    <section className="mt-5 border-t border-line-subtle pt-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h3 className="text-xs font-medium text-fg-muted">Artwork</h3>
        <p className="text-[11px] text-fg-faint tabular-nums">
          {selectedCount} of {artworkCategories.length} selected
        </p>
      </div>

      <div
        role="group"
        aria-label="Artwork category"
        className="mt-2 flex flex-wrap items-center gap-1 rounded-md border border-line bg-sunken p-0.5"
      >
        {artworkCategories.map((value) => {
          const selected = choices[value] !== undefined;
          return (
            <button
              key={value}
              type="button"
              aria-pressed={category === value}
              onClick={() => onCategoryChange(value)}
              className={`flex h-9 items-center gap-1.5 rounded px-3 text-xs font-medium transition-colors ${
                category === value
                  ? "bg-raised text-accent"
                  : "text-fg-muted hover:text-fg"
              }`}
            >
              {artworkCategoryLabels[value]}
              {selected ? (
                <span
                  aria-hidden="true"
                  className="size-1.5 rounded-full bg-accent"
                />
              ) : null}
            </button>
          );
        })}
      </div>

      {error ? (
        <div className="mt-3 flex flex-wrap items-center justify-between gap-2 rounded-md border border-danger/30 bg-danger/10 px-3 py-2">
          <p className="text-xs text-fg-muted">{error}</p>
          <Button variant="danger" size="sm" onClick={onRetry}>
            Try again
          </Button>
        </div>
      ) : loading ? (
        <p role="status" className="mt-4 text-xs text-fg-faint">
          Loading {artworkCategoryLabels[category].toLocaleLowerCase()} artwork…
        </p>
      ) : categoryAssets && categoryAssets.length === 0 ? (
        <p className="mt-4 text-xs leading-relaxed text-fg-faint">
          No {artworkCategoryLabels[category].toLocaleLowerCase()} artwork found
          for this match. Choose another category or match.
        </p>
      ) : categoryAssets ? (
        <ul
          aria-label={`${artworkCategoryLabels[category]} artwork`}
          className={`mt-3 grid gap-3 ${categoryGrid[category]}`}
        >
          {categoryAssets.map((asset) => {
            const selected = choices[category]?.id === asset.id;
            return (
              <li key={asset.id} className="min-w-0">
                <button
                  type="button"
                  onClick={() => onToggleChoice(asset)}
                  aria-pressed={selected}
                  aria-label={`${selected ? "Remove" : "Choose"} ${artworkCategoryLabels[category]} artwork${asset.style ? `, ${asset.style} style` : ""}, ${asset.width} by ${asset.height}`}
                  className={`group relative block w-full overflow-hidden rounded-md border bg-sunken transition-colors ${
                    selected
                      ? "border-accent"
                      : "border-line hover:border-line-hover"
                  }`}
                >
                  <span className={`block w-full ${categoryAspect[category]}`}>
                    <img
                      src={asset.thumbUrl}
                      alt=""
                      loading="lazy"
                      className={`size-full ${categoryObjectFit[category]}`}
                    />
                  </span>
                  {selected ? (
                    <span className="absolute top-1.5 right-1.5 flex size-6 items-center justify-center rounded bg-accent text-accent-ink">
                      <Icon name="check" className="size-4" />
                    </span>
                  ) : null}
                </button>
                <p className="mt-1 truncate text-[11px] text-fg-faint">
                  {asset.width}×{asset.height}
                  {asset.style ? ` · ${asset.style}` : ""}
                  {asset.author ? ` · ${asset.author}` : ""}
                </p>
              </li>
            );
          })}
        </ul>
      ) : null}
    </section>
  );
}
