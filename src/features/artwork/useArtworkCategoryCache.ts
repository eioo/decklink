import { useEffect, useState } from "react";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import type { ArtworkAsset, ArtworkCategory } from "../../types/artwork";

type CategoryCache = {
  gameId: number | null;
  assets: Partial<Record<ArtworkCategory, ArtworkAsset[]>>;
  errors: Partial<Record<ArtworkCategory, string>>;
};

const emptyCache: CategoryCache = {
  gameId: null,
  assets: {},
  errors: {},
};

export function useArtworkCategoryCache(
  api: DeckLinkApi,
  gameId: number | null,
  category: ArtworkCategory,
  enabled: boolean,
) {
  const [cache, setCache] = useState<CategoryCache>(emptyCache);
  const [retry, setRetry] = useState(0);

  // A new match always starts with a fresh cache. Adjusting during render
  // avoids briefly showing the previous game's images.
  if (cache.gameId !== gameId) {
    setCache(gameId === null ? emptyCache : { ...emptyCache, gameId });
  }

  const current =
    cache.gameId === gameId ? cache : gameId === null ? emptyCache : { ...emptyCache, gameId };
  const currentAssets = current.assets[category];
  const error = current.errors[category];

  useEffect(() => {
    if (!enabled || gameId === null || currentAssets !== undefined || error) {
      return;
    }

    let active = true;
    void api
      .listArtwork(gameId, category)
      .then((values) => {
        if (active) {
          setCache((previous) =>
            previous.gameId === gameId
              ? {
                  ...previous,
                  assets: { ...previous.assets, [category]: values },
                }
              : previous,
          );
        }
      })
      .catch((caught: unknown) => {
        if (active) {
          setCache((previous) =>
            previous.gameId === gameId
              ? {
                  ...previous,
                  errors: {
                    ...previous.errors,
                    [category]: errorMessage(
                      caught,
                      "Could not load this artwork category.",
                    ),
                  },
                }
              : previous,
          );
        }
      });

    return () => {
      active = false;
    };
  }, [api, enabled, gameId, category, currentAssets, error, retry]);

  function retryCategory() {
    setCache((previous) => {
      const next = { ...previous.errors };
      delete next[category];
      return { ...previous, errors: next };
    });
    setRetry((value) => value + 1);
  }

  return {
    assets: current.assets,
    currentAssets,
    error: error ?? null,
    loading: enabled && gameId !== null && currentAssets === undefined && !error,
    retryCategory,
  };
}
