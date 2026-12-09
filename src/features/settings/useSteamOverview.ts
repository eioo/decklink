import { useCallback, useEffect, useState } from "react";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import type { SteamOverview } from "../../types/steam";

type SteamOverviewState = {
  overview: SteamOverview | null;
  loading: boolean;
  error: string | null;
};

const initialState: SteamOverviewState = {
  overview: null,
  loading: true,
  error: null,
};

export function useSteamOverview(api: DeckLinkApi) {
  const [state, setState] = useState<SteamOverviewState>(initialState);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    let active = true;

    void api
      .listSteamTargets()
      .then((overview) => {
        if (active) {
          setState({ overview, loading: false, error: null });
        }
      })
      .catch((error: unknown) => {
        if (active) {
          setState({
            overview: null,
            loading: false,
            error:
              error instanceof Error
                ? error.message
                : typeof error === "string"
                  ? error
                  : "Steam detection failed.",
          });
        }
      });

    return () => {
      active = false;
    };
  }, [api, reloadToken]);

  const reload = useCallback(() => {
    setState((previous) => ({
      overview: previous.overview,
      loading: true,
      error: null,
    }));
    setReloadToken((token) => token + 1);
  }, []);

  const selectTarget = useCallback(
    async (installationId: string, accountId: string) => {
      const overview = await api.setSteamTarget({
        installationId,
        accountId,
      });
      setState({ overview, loading: false, error: null });
      return overview;
    },
    [api],
  );

  return { ...state, reload, selectTarget };
}
