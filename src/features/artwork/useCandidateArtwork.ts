import { useCallback, useMemo } from "react";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { useAsyncResource } from "../../lib/useAsyncResource";
import type { CandidateArtwork } from "../../types/artwork";

const noArtwork: CandidateArtwork[] = [];

export function useCandidateArtwork(api: DeckLinkApi) {
  const load = useCallback(() => api.listCandidateArtwork(), [api]);
  const resource = useAsyncResource(load, {
    fallback: "Artwork selections could not be loaded.",
    initialData: noArtwork,
  });
  const { replace } = resource;
  const artwork = resource.data ?? noArtwork;

  const byCandidateId = useMemo(
    () =>
      new Map(artwork.map((value) => [value.candidateId, value] as const)),
    [artwork],
  );

  const save = useCallback(
    async (value: CandidateArtwork) => {
      const next = await api.saveCandidateArtwork(value);
      replace(next);
      return next;
    },
    [api, replace],
  );

  const clear = useCallback(
    async (candidateId: string) => {
      const next = await api.clearCandidateArtwork(candidateId);
      replace(next);
      return next;
    },
    [api, replace],
  );

  return {
    artwork,
    byCandidateId,
    loading: resource.loading,
    error: resource.error,
    save,
    clear,
    reload: resource.reload,
    replace,
  };
}
