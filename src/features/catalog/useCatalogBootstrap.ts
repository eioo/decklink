import { useCallback, useEffect, useState } from "react";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import type { SteamCatalogStatus } from "../../types/steam";

export function useCatalogBootstrap(api: DeckLinkApi) {
  const [status, setStatus] = useState<SteamCatalogStatus | null>(null);
  const [dismissed, setDismissed] = useState(false);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let active = true;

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
          void api.steamCatalogRefresh(false).then((next) => {
            if (active) {
              setStatus(next);
            }
          });
          return;
        }

        setStatus({
          ...initial,
          refreshing: true,
          phase: initial.phase === "idle" ? "checking" : initial.phase,
        });
        void api.steamCatalogRefresh(false).then((next) => {
          if (active) {
            setStatus(next);
          }
        });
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

  const skip = useCallback(() => setDismissed(true), []);
  const retry = useCallback(() => {
    setDismissed(false);
    setAttempt((value) => value + 1);
  }, []);

  return {
    status,
    visible: Boolean(status && !status.ready && !dismissed),
    skip,
    retry,
  };
}
