import { useCallback, useEffect, useState } from "react";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import type { SteamCatalogStatus } from "../../types/steam";

const loadingStatus: SteamCatalogStatus = {
  ready: false,
  count: 0,
  hash: null,
  checkedAt: null,
  refreshing: true,
  phase: "loading",
  downloadedBytes: 0,
  totalBytes: null,
  lastError: null,
};

export function useCatalogBootstrap(api: DeckLinkApi) {
  const [status, setStatus] = useState<SteamCatalogStatus | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let active = true;

    function failUpdate(caught: unknown) {
      if (!active) {
        return;
      }
      setStatus((previous) => ({
        ...(previous ?? loadingStatus),
        refreshing: false,
        phase: "error",
        lastError: errorMessage(caught, "Could not update the Steam catalog."),
      }));
    }

    function refreshCatalog() {
      void api
        .steamCatalogRefresh(false)
        .then((next) => {
          if (active) {
            setStatus(next);
          }
        })
        .catch(failUpdate);
    }

    void api
      .steamCatalogStatus()
      .then((initial) => {
        if (!active) {
          return;
        }
        setStatus(initial);
        if (initial.ready && !initial.refreshing) {
          // Keep the shell usable and check the daily snapshot in the
          // background. A cached catalog never waits on the network.
          refreshCatalog();
          return;
        }

        setStatus({
          ...initial,
          // The cache could not be used, so show the updater immediately
          // instead of flashing an error before the refresh starts.
          phase: "checking",
          refreshing: true,
        });
        refreshCatalog();
      })
      .catch((caught: unknown) => {
        if (active) {
          setStatus({
            ready: false,
            count: 0,
            hash: null,
            checkedAt: null,
            refreshing: false,
            phase: "error",
            downloadedBytes: 0,
            totalBytes: null,
            lastError: errorMessage(
              caught,
              "Could not read the Steam catalog status.",
            ),
          });
        }
      });

    return () => {
      active = false;
    };
  }, [api, attempt]);

  const polling =
    status?.refreshing === true ||
    (status?.ready === false && status?.phase !== "error");

  useEffect(() => {
    if (!polling) {
      return;
    }
    const timer = window.setInterval(() => {
      void api
        .steamCatalogStatus()
        .then(setStatus)
        .catch(() => {
          // Keep the last useful status; the refresh command reports errors.
        });
    }, 350);
    return () => window.clearInterval(timer);
  }, [api, polling]);

  const retry = useCallback(() => {
    setStatus(null);
    setAttempt((value) => value + 1);
  }, []);

  const refreshNow = useCallback(async () => {
    const next = await api.steamCatalogRefresh(true);
    setStatus(next);
  }, [api]);

  return {
    status: status ?? loadingStatus,
    retry,
    refreshNow,
  };
}
