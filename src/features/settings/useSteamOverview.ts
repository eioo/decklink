import { useCallback } from "react";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { useAsyncResource } from "../../lib/useAsyncResource";

export function useSteamOverview(api: DeckLinkApi) {
  const load = useCallback(() => api.listSteamTargets(), [api]);
  const resource = useAsyncResource(load, {
    fallback: "Steam detection failed.",
  });
  const { replace } = resource;

  const selectTarget = useCallback(
    async (installationId: string, accountId: string) => {
      const overview = await api.setSteamTarget({
        installationId,
        accountId,
      });
      replace(overview);
      return overview;
    },
    [api, replace],
  );

  return {
    overview: resource.data,
    loading: resource.loading,
    error: resource.error,
    reload: resource.reload,
    selectTarget,
  };
}
