import { useEffect, useState } from "react";
import { Button } from "../../components/Button";
import { ErrorBanner } from "../../components/ErrorBanner";
import { CatalogProgress } from "../catalog/CatalogProgress";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import type { SteamCatalogStatus } from "../../types/steam";

type SteamCatalogSettingsProps = {
  api: DeckLinkApi;
};

const countFormatter = new Intl.NumberFormat();
const dateFormatter = new Intl.DateTimeFormat(undefined, {
  dateStyle: "medium",
  timeStyle: "short",
});

function checkedLabel(value: string | null): string {
  if (!value) {
    return "Not checked yet";
  }
  const date = new Date(value);
  return Number.isNaN(date.getTime())
    ? "Not checked yet"
    : `Checked ${dateFormatter.format(date)}`;
}

export function SteamCatalogSettings({ api }: SteamCatalogSettingsProps) {
  const [status, setStatus] = useState<SteamCatalogStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let active = true;
    void api
      .steamCatalogStatus()
      .then((value) => {
        if (active) {
          setStatus(value);
        }
      })
      .catch((caught: unknown) => {
        if (active) {
          setError(
            errorMessage(caught, "Could not read the Steam catalog status."),
          );
        }
      });
    return () => {
      active = false;
    };
  }, [api]);

  useEffect(() => {
    if (!busy && !status?.refreshing && status?.phase !== "downloading") {
      return;
    }
    const timer = window.setInterval(() => {
      void api
        .steamCatalogStatus()
        .then((value) => {
          setStatus(value);
          setError(null);
        })
        .catch(() => {
          // Keep the last useful status; the refresh call reports errors.
        });
    }, 400);
    return () => window.clearInterval(timer);
  }, [api, busy, status?.phase, status?.refreshing]);

  async function refresh() {
    setBusy(true);
    setError(null);
    try {
      const value = await api.steamCatalogRefresh(true);
      setStatus(value);
    } catch (caught) {
      setError(errorMessage(caught, "Could not refresh the Steam catalog."));
    } finally {
      setBusy(false);
    }
  }

  const refreshing = busy || status?.refreshing === true;

  return (
    <div className="space-y-3">
      <div className="rounded-md border border-line bg-surface px-3.5 py-2.5">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="min-w-0">
            <p className="text-[13px] text-fg-muted">
              {status?.ready
                ? `${countFormatter.format(status.count)} Steam games`
                : "Catalog not downloaded"}
            </p>
            <p className="mt-0.5 text-[11px] text-fg-faint">
              {checkedLabel(status?.checkedAt ?? null)}
            </p>
          </div>
          <Button
            variant="secondary"
            onClick={() => void refresh()}
            disabled={refreshing}
          >
            {refreshing ? "Refreshing…" : "Refresh now"}
          </Button>
        </div>

        {refreshing && status ? (
          <div className="mt-3 border-t border-line-subtle pt-3">
            <CatalogProgress status={{ ...status, refreshing: true }} />
          </div>
        ) : null}

        {status?.lastError ? (
          <ErrorBanner
            variant="inline"
            className="mt-2"
            message={status.lastError}
          />
        ) : null}

        {error ? (
          <ErrorBanner variant="inline" className="mt-2" message={error} />
        ) : null}
      </div>

      <p className="text-[11px] leading-relaxed text-fg-faint">
        The catalog is a verified daily snapshot of Steam game names and App
        IDs. It is cached locally and used only for title resolution. The
        webview never receives the full catalog.
      </p>
    </div>
  );
}
