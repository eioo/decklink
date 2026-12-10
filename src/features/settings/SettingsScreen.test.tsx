import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { useCatalogBootstrap } from "../catalog/useCatalogBootstrap";
import { useScanRoots } from "../discovery/useScanRoots";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { createTestApi } from "../../test/api";
import type { OfficialArtworkSource } from "../../types/artwork";
import type { SteamOverview } from "../../types/steam";
import { SettingsScreen as SettingsScreenView } from "./SettingsScreen";

function apiWith(
  listSteamTargets: () => Promise<SteamOverview> = async () => ({
    installations: [
      {
        id: "/steam",
        path: "/home/deck/.local/share/Steam",
        flavor: "native",
        accounts: [
          {
            id: "1",
            label: "Fixture Player",
            shortcutCount: 3,
            readError: null,
          },
        ],
      },
    ],
    selected: null,
    warnings: ["Detection warning"],
  }),
): DeckLinkApi {
  return createTestApi({ listSteamTargets });
}

const appInfo = {
  name: "DeckLink",
  version: "0.1.0",
  steamWritesEnabled: true,
};

function SettingsScreen({
  appInfo: info,
  api,
}: {
  appInfo: typeof appInfo;
  api: DeckLinkApi;
}) {
  const scanRoots = useScanRoots(api);
  const catalog = useCatalogBootstrap(api);
  return (
    <SettingsScreenView
      appInfo={info}
      api={api}
      scanRoots={scanRoots}
      catalogStatus={catalog.status}
      onRefreshCatalog={catalog.refreshNow}
    />
  );
}

describe("SettingsScreen", () => {
  it("shows detected Steam installations, accounts and warnings", async () => {
    render(<SettingsScreen appInfo={appInfo} api={apiWith()} />);

    expect(await screen.findByText("Fixture Player")).toBeInTheDocument();
    expect(screen.getByText("Native Steam")).toBeInTheDocument();
    expect(
      screen.getByText("/home/deck/.local/share/Steam"),
    ).toBeInTheDocument();
    expect(screen.getByText("3 existing shortcuts")).toBeInTheDocument();
    expect(screen.getByText("Detection warning")).toBeInTheDocument();
  });

  it("confirms a detected Steam account as the selected target", async () => {
    const user = userEvent.setup();
    const overview: SteamOverview = {
      installations: [
        {
          id: "/steam",
          path: "/home/deck/.local/share/Steam",
          flavor: "native",
          accounts: [
            {
              id: "1",
              label: "Fixture Player",
              shortcutCount: 3,
              readError: null,
            },
          ],
        },
      ],
      selected: null,
      warnings: [],
    };
    const setSteamTarget = vi.fn(async () => ({
      ...overview,
      selected: {
        installationId: "/steam",
        accountId: "1",
        label: "Fixture Player",
      },
    }));

    render(
      <SettingsScreen
        appInfo={appInfo}
        api={createTestApi({
          listSteamTargets: async () => overview,
          setSteamTarget,
        })}
      />,
    );

    await screen.findByText("Fixture Player");
    await user.click(
      screen.getByRole("button", { name: "Use this account" }),
    );

    await waitFor(() =>
      expect(setSteamTarget).toHaveBeenCalledWith({
        installationId: "/steam",
        accountId: "1",
      }),
    );
    expect(await screen.findByText("Selected target")).toBeInTheDocument();
    expect(
      screen.queryByRole("button", { name: "Use this account" }),
    ).not.toBeInTheDocument();
  });

  it("shows a readable empty state when no installation is found", async () => {
    render(
      <SettingsScreen
        appInfo={appInfo}
        api={apiWith(async () => ({
          installations: [],
          selected: null,
          warnings: [],
        }))}
      />,
    );

    expect(
      await screen.findByText(/No Steam installation found/),
    ).toBeInTheDocument();
  });

  it("reports corrupt shortcut files on the affected account", async () => {
    render(
      <SettingsScreen
        appInfo={appInfo}
        api={apiWith(async () => ({
          installations: [
            {
              id: "/steam",
              path: "/steam",
              flavor: "flatpak",
              accounts: [
                {
                  id: "1",
                  label: "Fixture Player",
                  shortcutCount: null,
                  readError: "Could not parse shortcuts file: corrupt data",
                },
              ],
            },
          ],
          selected: null,
          warnings: [],
        }))}
      />,
    );

    expect(
      await screen.findByText(/Shortcuts unreadable/),
    ).toBeInTheDocument();
    expect(screen.getByText("Flatpak Steam")).toBeInTheDocument();
  });

  it("lists approved scan roots and removes one", async () => {
    const user = userEvent.setup();
    const removeScanRoot = vi.fn(async () => []);
    const root = { id: "/games", path: "/home/deck/Games" };

    render(
      <SettingsScreen
        appInfo={appInfo}
        api={createTestApi({
          listScanRoots: async () => [root],
          removeScanRoot,
        })}
      />,
    );

    expect(await screen.findByText("/home/deck/Games")).toBeInTheDocument();
    await user.click(
      screen.getByRole("button", { name: "Remove /home/deck/Games" }),
    );

    await waitFor(() => expect(removeScanRoot).toHaveBeenCalledWith("/games"));
    expect(
      await screen.findByText(/No folders approved yet/),
    ).toBeInTheDocument();
  });

  it("shows a detection error and retries", async () => {
    const user = userEvent.setup();
    const listSteamTargets = vi
      .fn<() => Promise<SteamOverview>>()
      .mockRejectedValueOnce(new Error("Home directory unavailable"))
      .mockResolvedValue({ installations: [], selected: null, warnings: [] });

    render(
      <SettingsScreen appInfo={appInfo} api={apiWith(listSteamTargets)} />,
    );

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Home directory unavailable",
    );

    await user.click(screen.getByRole("button", { name: "Refresh" }));
    expect(
      await screen.findByText(/No Steam installation found/),
    ).toBeInTheDocument();
    expect(listSteamTargets).toHaveBeenCalledTimes(2);
  });

  it("defaults official artwork to Steam and saves a different source", async () => {
    const user = userEvent.setup();
    const setOfficialArtworkSource = vi.fn(async (source: OfficialArtworkSource) => ({
      officialSource: source,
    }));

    render(
      <SettingsScreen
        appInfo={appInfo}
        api={createTestApi({ setOfficialArtworkSource })}
      />,
    );

    const source = await screen.findByLabelText("Official artwork source");
    expect(source).toHaveValue("steam");
    await user.selectOptions(source, "steamgriddb");

    await waitFor(() =>
      expect(setOfficialArtworkSource).toHaveBeenCalledWith("steamgriddb"),
    );
    expect(source).toHaveValue("steamgriddb");
  });

  it("shows the cached Steam catalog size and refreshes it", async () => {
    const user = userEvent.setup();
    const refresh = vi.fn(async () => ({
      ready: true,
      count: 250_000,
      hash: "test",
      checkedAt: new Date().toISOString(),
      refreshing: false,
      phase: "ready" as const,
      downloadedBytes: 1_600_000,
      totalBytes: 1_600_000,
      lastError: null,
    }));

    render(
      <SettingsScreen
        appInfo={appInfo}
        api={createTestApi({ steamCatalogRefresh: refresh })}
      />,
    );

    expect(await screen.findByText(/250,000 Steam games/)).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Refresh now" }));
    await waitFor(() => expect(refresh).toHaveBeenCalledWith(true));
  });

  it("discloses the owner-only file fallback", async () => {
    render(
      <SettingsScreen
        appInfo={appInfo}
        api={createTestApi({
          getArtworkKeyStatus: async () => ({
            configured: true,
            storage: "file",
          }),
        })}
      />,
    );

    expect(
      await screen.findByText("Saved in an owner-only local file"),
    ).toBeInTheDocument();
    expect(
      screen.getByText(/not encrypted at rest/),
    ).toBeInTheDocument();
  });

  it("lists offline import backups and restores one after confirmation", async () => {
    const user = userEvent.setup();
    const restoreImportBackup = vi.fn(async (backupId: string) => ({
      id: backupId,
      createdAtMs: Date.UTC(2026, 0, 2, 3, 4),
      targetPath:
        "/home/deck/.local/share/Steam/userdata/1/config/shortcuts.vdf",
      status: "restored" as const,
      hasOriginal: true,
    }));

    render(
      <SettingsScreen
        appInfo={appInfo}
        api={createTestApi({
          listImportBackups: async () => ({
            backups: [
              {
                id: "backup-1",
                createdAtMs: Date.UTC(2026, 0, 2, 3, 4),
                targetPath:
                  "/home/deck/.local/share/Steam/userdata/1/config/shortcuts.vdf",
                status: "committed",
                hasOriginal: true,
              },
            ],
            unreadable: [],
          }),
          restoreImportBackup,
        })}
      />,
    );

    expect(await screen.findByText("Committed")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Restore" }));
    expect(
      screen.getByText("Replace current shortcuts?"),
    ).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Restore" }));
    await waitFor(() =>
      expect(restoreImportBackup).toHaveBeenCalledWith("backup-1", true),
    );
    expect(await screen.findByText("Backup restored.")).toBeInTheDocument();
  });

  it("shows damaged recovery journals without offering a restore", async () => {
    render(
      <SettingsScreen
        appInfo={appInfo}
        api={createTestApi({
          listImportBackups: async () => ({
            backups: [],
            unreadable: [
              {
                id: "damaged-1",
                error: "The import journal is malformed.",
              },
            ],
          }),
        })}
      />,
    );

    expect(
      await screen.findByText("Damaged import backup: damaged-1"),
    ).toBeInTheDocument();
    expect(
      screen.getByText(/The import journal is malformed/),
    ).toBeInTheDocument();
    expect(
      screen.queryByRole("button", { name: "Restore" }),
    ).not.toBeInTheDocument();
    expect(
      screen.queryByText(/No import backups yet/),
    ).not.toBeInTheDocument();
  });

  it("shows an empty backup state", async () => {
    render(<SettingsScreen appInfo={appInfo} api={createTestApi()} />);

    expect(
      await screen.findByText(/No import backups yet/),
    ).toBeInTheDocument();
  });

  it("saves and clears a persistent SteamGridDB key", async () => {
    const user = userEvent.setup();
    const setArtworkKey = vi.fn(async () => ({
      configured: true,
      storage: "keyring" as const,
    }));
    const clearArtworkKey = vi.fn(async () => ({
      configured: false,
      storage: "session" as const,
    }));

    render(
      <SettingsScreen
        appInfo={appInfo}
        api={createTestApi({
          getArtworkKeyStatus: async () => ({
            configured: false,
            storage: "session",
          }),
          setArtworkKey,
          clearArtworkKey,
        })}
      />,
    );

    const input = await screen.findByLabelText("SteamGridDB API key");
    await user.type(input, "0123456789abcdef0123456789abcdef");
    await user.click(screen.getByRole("button", { name: "Save key" }));

    await waitFor(() => {
      expect(setArtworkKey).toHaveBeenCalledWith(
        "0123456789abcdef0123456789abcdef",
      );
    });
    expect(
      await screen.findByText("Saved in the system keyring"),
    ).toBeInTheDocument();
    expect(screen.getByText("System keyring")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Clear key" }));
    await waitFor(() => expect(clearArtworkKey).toHaveBeenCalled());
    expect(
      await screen.findByText("SteamGridDB key cleared."),
    ).toBeInTheDocument();
  });
});
