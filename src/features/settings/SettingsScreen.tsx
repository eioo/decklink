import { useState, type ReactNode } from "react";
import { Button } from "../../components/Button";
import { ErrorBanner } from "../../components/ErrorBanner";
import { Icon } from "../../components/Icon";
import type { ScanRootsController } from "../discovery/useScanRoots";
import { ArtworkSettings } from "./ArtworkSettings";
import { ImportBackups } from "./ImportBackups";
import { SteamCatalogSettings } from "./SteamCatalogSettings";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import type { AppInfo } from "../../types/library";
import type { SteamCatalogStatus, SteamInstallation } from "../../types/steam";
import { useSteamOverview } from "./useSteamOverview";

type SettingsScreenProps = {
  appInfo: AppInfo | null;
  api: DeckLinkApi;
  scanRoots: ScanRootsController;
  catalogStatus: SteamCatalogStatus;
  onRefreshCatalog: () => Promise<void>;
};

function SettingsSection({
  title,
  description,
  children,
}: {
  title: string;
  description: string;
  children: ReactNode;
}) {
  return (
    <section className="border-t border-line-subtle pt-6 first:border-t-0 first:pt-0">
      <h2 className="text-base font-semibold text-fg">{title}</h2>
      <p className="mt-1 max-w-2xl text-xs leading-relaxed text-fg-muted">
        {description}
      </p>
      <div className="mt-4">{children}</div>
    </section>
  );
}

function HeaderRow({
  label,
  children,
}: {
  label: string;
  children: ReactNode;
}) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-2">
      <p className="text-[11px] font-medium text-fg-faint">{label}</p>
      {children}
    </div>
  );
}

function Installation({
  installation,
  selectedAccountId,
  busy,
  onSelect,
}: {
  installation: SteamInstallation;
  selectedAccountId: string | null;
  busy: boolean;
  onSelect: (accountId: string) => void;
}) {
  const flavorLabel =
    installation.flavor === "flatpak" ? "Flatpak Steam" : "Native Steam";

  return (
    <div className="overflow-hidden rounded-md border border-line bg-surface">
      <div className="flex flex-wrap items-start justify-between gap-2 border-b border-line-subtle px-3.5 py-2.5">
        <div className="min-w-0">
          <p className="text-[13px] font-medium text-fg">{flavorLabel}</p>
          <p className="mt-0.5 text-[11px] break-all text-fg-faint">
            {installation.path}
          </p>
        </div>
        <span className="flex shrink-0 items-center gap-1.5 text-[11px] text-fg-faint">
          <Icon name="shield" className="size-3.5" />
          Read only
        </span>
      </div>

      {installation.accounts.length === 0 ? (
        <p className="px-3.5 py-2.5 text-xs text-fg-faint">
          No accounts found in this installation.
        </p>
      ) : (
        <ul className="divide-y divide-line-subtle">
          {installation.accounts.map((account) => {
            const selected = selectedAccountId === account.id;
            return (
              <li
                key={account.id}
                className="flex flex-wrap items-center justify-between gap-2 px-3.5 py-2.5"
              >
                <div className="min-w-0">
                  <p className="text-[13px] font-medium text-fg">
                    {account.label}
                  </p>
                  <p
                    className={`mt-0.5 text-[11px] ${
                      account.readError ? "text-danger" : "text-fg-faint"
                    }`}
                  >
                    {account.readError
                      ? `Shortcuts unreadable · ${account.readError}`
                      : account.shortcutCount === null
                        ? "Shortcut count unavailable"
                        : `${account.shortcutCount} existing ${
                            account.shortcutCount === 1 ? "shortcut" : "shortcuts"
                          }`}
                  </p>
                </div>
                <div className="flex shrink-0 flex-wrap items-center gap-2">
                  <p className="text-[11px] text-fg-faint">
                    Account ID {account.id}
                  </p>
                  {selected ? (
                    <span className="flex items-center gap-1.5 text-[11px] font-medium text-success">
                      <span
                        aria-hidden="true"
                        className="size-1.5 rounded-full bg-current"
                      />
                      Selected target
                    </span>
                  ) : (
                    <Button
                      variant="secondary"
                      size="sm"
                      onClick={() => onSelect(account.id)}
                      disabled={busy || account.readError !== null}
                      title={
                        account.readError
                          ? "Shortcut file is unreadable"
                          : `Use ${account.label} for duplicate checks`
                      }
                    >
                      Use this account
                    </Button>
                  )}
                </div>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}

export function SettingsScreen({
  appInfo,
  api,
  scanRoots,
  catalogStatus,
  onRefreshCatalog,
}: SettingsScreenProps) {
  const { overview, loading, error, reload, selectTarget } =
    useSteamOverview(api);
  const [pickerError, setPickerError] = useState<string | null>(null);
  const [executableStatus, setExecutableStatus] = useState<
    { kind: "busy" | "saved" } | { kind: "error"; message: string } | null
  >(null);
  const [selectingTarget, setSelectingTarget] = useState(false);
  const [targetError, setTargetError] = useState<string | null>(null);

  async function selectSteamAccount(installationId: string, accountId: string) {
    setTargetError(null);
    setSelectingTarget(true);
    try {
      await selectTarget(installationId, accountId);
    } catch (caught) {
      setTargetError(
        errorMessage(caught, "Could not confirm the selected Steam account."),
      );
    } finally {
      setSelectingTarget(false);
    }
  }

  async function addFolder() {
    setPickerError(null);
    try {
      const path = await api.chooseScanFolder();
      if (path) {
        await scanRoots.addRoot(path);
      }
    } catch (caught) {
      setPickerError(errorMessage(caught, "Could not open the folder picker."));
    }
  }

  const rootsError = pickerError ?? scanRoots.error;

  async function addExecutable() {
    setExecutableStatus({ kind: "busy" });
    try {
      const path = await api.chooseExecutable();
      if (path) await api.addManualExecutable(path);
      setExecutableStatus(path ? { kind: "saved" } : null);
    } catch (caught) {
      setExecutableStatus({ kind: "error", message: errorMessage(caught, "Could not add that executable.") });
    }
  }

  return (
    <div className="h-full overflow-y-auto">
      <div className="mx-auto w-full max-w-3xl px-4 py-6 md:px-6">
        <header>
          <h1 className="text-xl font-semibold tracking-tight text-fg">
            Settings
          </h1>
          <p className="mt-1 max-w-2xl text-xs leading-relaxed text-fg-muted">
            Choose where DeckLink looks for games and inspect the detected
            Steam installations.
          </p>
        </header>

        <div className="mt-6 space-y-6">
          <SettingsSection
            title="Steam target"
            description="DeckLink checks common native and Flatpak Steam locations, then reads account and shortcut metadata. Confirm the account used for duplicate checks and the Library target."
          >
            <HeaderRow label="Detected installations">
              <Button variant="secondary" onClick={reload} disabled={loading}>
                {loading ? "Detecting…" : "Refresh"}
              </Button>
            </HeaderRow>

            <div className="mt-3 space-y-2">
              {error ? (
                <ErrorBanner title="Could not detect Steam" message={error} />
              ) : loading && !overview ? (
                <p role="status" className="text-xs text-fg-faint">
                  Looking for Steam installations…
                </p>
              ) : overview && overview.installations.length === 0 ? (
                <p className="text-xs leading-relaxed text-fg-muted">
                  No Steam installation found. DeckLink checks the usual native
                  and Flatpak Steam locations, including removable Steam library
                  folders when they are mounted.
                </p>
              ) : (
                overview?.installations.map((installation) => (
                  <Installation
                    key={installation.id}
                    installation={installation}
                    selectedAccountId={
                      overview.selected?.installationId === installation.id
                        ? overview.selected.accountId
                        : null
                    }
                    busy={selectingTarget}
                    onSelect={(accountId) =>
                      void selectSteamAccount(installation.id, accountId)
                    }
                  />
                ))
              )}
            </div>

            {targetError ? (
              <p role="alert" className="mt-2 text-[11px] text-danger">
                {targetError}
              </p>
            ) : null}

            {overview && overview.warnings.length > 0 ? (
              <ul
                aria-label="Steam detection warnings"
                className="mt-2 space-y-1 text-[11px] text-warning"
              >
                {overview.warnings.map((warning) => (
                  <li key={warning}>{warning}</li>
                ))}
              </ul>
            ) : null}
          </SettingsSection>

          <SettingsSection
            title="Scan roots"
            description="Only folders you explicitly approve are scanned. Discovery does not follow symlinks and stops at safety limits."
          >
            <HeaderRow label="Approved folders">
              <Button
                variant="secondary"
                onClick={() => void addFolder()}
                disabled={scanRoots.busy}
              >
                {scanRoots.busy ? "Updating…" : "Add folder"}
              </Button>
            </HeaderRow>

            <div className="mt-3 space-y-2">
              {rootsError ? (
                <ErrorBanner variant="inline" message={rootsError} />
              ) : null}

              {scanRoots.loading ? (
                <p role="status" className="text-xs text-fg-faint">
                  Loading approved folders…
                </p>
              ) : scanRoots.roots.length === 0 ? (
                <p className="text-xs leading-relaxed text-fg-muted">
                  No folders approved yet. Add a games folder before scanning.
                </p>
              ) : (
                <ul className="divide-y divide-line-subtle overflow-hidden rounded-md border border-line bg-surface">
                  {scanRoots.roots.map((root) => (
                    <li
                      key={root.id}
                      className="flex flex-wrap items-center justify-between gap-2 px-3.5 py-2"
                    >
                      <p className="min-w-0 text-[13px] break-all text-fg-muted">
                        {root.path}
                      </p>
                      <Button
                        variant="danger"
                        onClick={() => void scanRoots.removeRoot(root.id)}
                        disabled={scanRoots.busy}
                        aria-label={`Remove ${root.path}`}
                      >
                        Remove
                      </Button>
                    </li>
                  ))}
                </ul>
              )}
            </div>
            <div className="mt-4 border-t border-line-subtle pt-3">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <p className="text-xs text-fg-muted">Add a single game without scanning a folder.</p>
                <Button onClick={() => void addExecutable()} disabled={executableStatus?.kind === "busy"}>
                  <Icon name="file-plus" className="size-[18px]" />
                  {executableStatus?.kind === "busy" ? "Adding executable…" : "Add executable"}
                </Button>
              </div>
              {executableStatus?.kind === "error" ? (
                <ErrorBanner variant="inline" className="mt-2" message={executableStatus.message} />
              ) : null}
              <p role="status" className="text-xs text-success empty:hidden">
                {executableStatus?.kind === "saved" ? "Executable added to the library." : null}
              </p>
            </div>
          </SettingsSection>

          <SettingsSection
            title="Steam catalog"
            description="A local, verified snapshot resolves game titles to Steam App IDs before official artwork is loaded."
          >
            <SteamCatalogSettings
              status={catalogStatus}
              onRefresh={onRefreshCatalog}
            />
          </SettingsSection>

          <SettingsSection
            title="Artwork"
            description="Choose the default official-artwork provider. Artwork is optional; missing keys or offline operation never block a shortcut-only import."
          >
            <ArtworkSettings api={api} />
          </SettingsSection>

          <SettingsSection
            title="Backups and recovery"
            description="Every offline import backs up the selected account's shortcuts file outside Steam before writing. Restore requires Steam to be closed and is refused if the file changed after the import."
          >
            <ImportBackups api={api} />
          </SettingsSection>

          <SettingsSection
            title="Diagnostics"
            description="Build information and write capabilities."
          >
            <dl className="grid gap-x-6 text-[13px] sm:grid-cols-2">
              <div className="flex items-center justify-between gap-4 border-b border-line-subtle py-2">
                <dt className="text-fg-faint">App version</dt>
                <dd className="font-medium text-fg">
                  {appInfo ? `${appInfo.name} ${appInfo.version}` : "Loading…"}
                </dd>
              </div>
              <div className="flex items-center justify-between gap-4 border-b border-line-subtle py-2">
                <dt className="text-fg-faint">Steam writes</dt>
                <dd
                  className={`font-medium ${
                    appInfo?.steamWritesEnabled ? "text-success" : "text-warning"
                  }`}
                >
                  {appInfo?.steamWritesEnabled ? "Live + offline" : "Disabled"}
                </dd>
              </div>
              <div className="flex items-center justify-between gap-4 border-b border-line-subtle py-2">
                <dt className="text-fg-faint">Steam metadata</dt>
                <dd className="font-medium text-fg">Read only</dd>
              </div>
              <div className="flex items-center justify-between gap-4 border-b border-line-subtle py-2">
                <dt className="text-fg-faint">Discovery</dt>
                <dd className="font-medium text-fg">Read-only scanner</dd>
              </div>
            </dl>
          </SettingsSection>
        </div>

        <div className="mt-6 rounded-md border border-line-subtle bg-window px-3.5 py-2.5 text-xs text-fg-muted">
          <p className="font-medium text-fg">Live and offline import</p>
          <p className="mt-1 leading-relaxed">
            Live import uses the running Steam client with CEF remote debugging
            enabled and confirms each shortcut by reading it back. Offline
            import works only while Steam is closed, backs up shortcuts.vdf,
            rejects stale plans and writes saved artwork into Steam's grid
            folder. When debugging is unavailable, DeckLink can close Steam,
            import offline and reopen it after you confirm.
          </p>
        </div>
      </div>
    </div>
  );
}
