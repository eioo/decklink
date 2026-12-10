import { useEffect, useState } from "react";
import { AppHeader } from "../components/AppHeader";
import { MobileNav, NavRail } from "../components/NavRail";
import { useCatalogBootstrap } from "../features/catalog/useCatalogBootstrap";
import { useScanRoots } from "../features/discovery/useScanRoots";
import { LibraryScreen } from "../features/library/LibraryScreen";
import { SettingsScreen } from "../features/settings/SettingsScreen";
import { useSteamLiveStatus } from "../features/steam/useSteamLiveStatus";
import { api as defaultApi } from "../lib/ipc";
import type { DeckLinkApi } from "../lib/ipc/contract";
import type { AppInfo } from "../types/library";
import type { AppScreen } from "./navigation";

type AppProps = {
  api?: DeckLinkApi;
};

export function App({ api = defaultApi }: AppProps) {
  const [screen, setScreen] = useState<AppScreen>("library");
  const [appInfo, setAppInfo] = useState<AppInfo | null>(null);
  const [startupScanStarted, setStartupScanStarted] = useState(false);
  const catalog = useCatalogBootstrap(api);
  const scanRoots = useScanRoots(api);
  const steamStatus = useSteamLiveStatus(api);

  useEffect(() => {
    let active = true;

    void api
      .getAppInfo()
      .then((info) => {
        if (active) {
          setAppInfo(info);
        }
      })
      .catch(() => {
        // Diagnostics are optional; the shell remains usable without them.
      });

    return () => {
      active = false;
    };
  }, [api]);

  return (
    <div className="flex h-screen flex-col overflow-hidden rounded-xl bg-window text-fg">
      <a
        href="#main-content"
        className="sr-only z-50 rounded-md bg-accent px-4 py-2 text-sm font-semibold text-accent-ink focus:not-sr-only focus:absolute focus:top-3 focus:left-3"
      >
        Skip to content
      </a>

      <AppHeader
        status={steamStatus.data}
        loading={steamStatus.loading}
        error={steamStatus.error}
      />

      <div className="flex min-h-0 flex-1">
        <NavRail active={screen} onChange={setScreen} />

        <div className="flex min-w-0 flex-1 flex-col">
          <MobileNav active={screen} onChange={setScreen} />
          <main id="main-content" className="min-h-0 flex-1 overflow-hidden">
            {screen === "library" ? (
              <LibraryScreen
                api={api}
                autoScan={!startupScanStarted}
                onAutoScanStarted={() => setStartupScanStarted(true)}
                catalogStatus={catalog.status}
                onRetryCatalog={catalog.retry}
                scanRoots={scanRoots}
                onOpenSettings={() => setScreen("settings")}
              />
            ) : (
              <SettingsScreen
                appInfo={appInfo}
                api={api}
                scanRoots={scanRoots}
                catalogStatus={catalog.status}
                onRefreshCatalog={catalog.refreshNow}
              />
            )}
          </main>
        </div>
      </div>
    </div>
  );
}

export default App;
