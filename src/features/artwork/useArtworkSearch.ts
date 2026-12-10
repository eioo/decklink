import { useEffect, useState } from "react";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import type { ArtworkGame } from "../../types/artwork";

const SEARCH_DELAY_MS = 350;

export function useArtworkSearch(
  api: DeckLinkApi,
  enabled: boolean,
  initialQuery: string,
  initiallyDirty: boolean,
) {
  const [query, setQuery] = useState(initialQuery);
  const [searchDirty, setSearchDirty] = useState(initiallyDirty);
  const [matches, setMatches] = useState<ArtworkGame[]>([]);
  const [searching, setSearching] = useState(false);
  const [searchError, setSearchError] = useState<string | null>(null);

  useEffect(() => {
    if (!enabled || !searchDirty) {
      return;
    }

    const term = query.trim();
    if (term.length < 2) {
      return;
    }

    let active = true;
    const timer = window.setTimeout(() => {
      setSearching(true);
      setSearchError(null);
      void api
        .searchArtworkGames(term)
        .then((values) => {
          if (active) {
            setMatches(values);
          }
        })
        .catch((caught: unknown) => {
          if (active) {
            setMatches([]);
            setSearchError(errorMessage(caught, "SteamGridDB search failed."));
          }
        })
        .finally(() => {
          if (active) {
            setSearching(false);
          }
        });
    }, SEARCH_DELAY_MS);

    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [api, enabled, query, searchDirty]);

  function updateQuery(value: string) {
    setQuery(value);
    setSearchDirty(true);
    setSearching(false);
    setSearchError(null);
  }

  function selectMatch() {
    setSearchDirty(false);
    setMatches([]);
    setSearching(false);
    setSearchError(null);
  }

  function clearMatch() {
    setMatches([]);
    setSearching(false);
    setSearchError(null);
    setSearchDirty(true);
  }

  return {
    query,
    searchDirty,
    matches,
    searching,
    searchError,
    updateQuery,
    selectMatch,
    clearMatch,
  };
}
