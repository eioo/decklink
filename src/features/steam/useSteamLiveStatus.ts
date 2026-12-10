import { useCallback, useEffect } from "react";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { useAsyncResource } from "../../lib/useAsyncResource";

const REFRESH_MS = 45_000;

/**
 * Header-level Steam connection signal. Library imports still perform their own
 * capability check; this read only keeps the shell honest about the client.
 */
export function useSteamLiveStatus(api: DeckLinkApi) {
  const load = useCallback(() => api.getSteamLiveStatus(), [api]);
  const resource = useAsyncResource(load, {
    fallback: "Steam status is unavailable.",
  });
  const { reload } = resource;

  useEffect(() => {
    const timer = window.setInterval(reload, REFRESH_MS);
    const onFocus = () => reload();
    window.addEventListener("focus", onFocus);
    return () => {
      window.clearInterval(timer);
      window.removeEventListener("focus", onFocus);
    };
  }, [reload]);

  return resource;
}
