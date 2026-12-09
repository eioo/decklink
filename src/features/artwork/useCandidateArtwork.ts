import { useCallback, useEffect, useMemo, useState } from "react";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import type { CandidateArtwork } from "../../types/artwork";

type ArtworkState = {
  artwork: CandidateArtwork[];
  loading: boolean;
  error: string | null;
};

const initialState: ArtworkState = {
  artwork: [],
  loading: true,
  error: null,
};

export function useCandidateArtwork(api: DeckLinkApi) {
  const [state, setState] = useState<ArtworkState>(initialState);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    let active = true;

    void api
      .listCandidateArtwork()
      .then((artwork) => {
        if (active) {
          setState({ artwork, loading: false, error: null });
        }
      })
      .catch((caught: unknown) => {
        if (active) {
          setState({
            artwork: [],
            loading: false,
            error: errorMessage(caught, "Artwork selections could not be loaded."),
          });
        }
      });

    return () => {
      active = false;
    };
  }, [api, reloadToken]);

  const byCandidateId = useMemo(
    () =>
      new Map(
        state.artwork.map((value) => [value.candidateId, value] as const),
      ),
    [state.artwork],
  );

  const save = useCallback(async (value: CandidateArtwork) => {
    const artwork = await api.saveCandidateArtwork(value);
    setState({ artwork, loading: false, error: null });
    return artwork;
  }, [api]);

  const clear = useCallback(async (candidateId: string) => {
    const artwork = await api.clearCandidateArtwork(candidateId);
    setState({ artwork, loading: false, error: null });
    return artwork;
  }, [api]);

  const reload = useCallback(() => {
    setState((previous) => ({ ...previous, loading: true, error: null }));
    setReloadToken((token) => token + 1);
  }, []);

  const replace = useCallback((artwork: CandidateArtwork[]) => {
    setState({ artwork, loading: false, error: null });
  }, []);

  return {
    artwork: state.artwork,
    byCandidateId,
    loading: state.loading,
    error: state.error,
    save,
    clear,
    reload,
    replace,
  };
}
