import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { createTestApi } from "../test/api";
import type { SteamCatalogStatus } from "../types/steam";
import { App } from "./App";

const api = createTestApi({
  listSteamTargets: async () => ({
    installations: [
      {
        id: "/home/deck/.local/share/Steam",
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
  }),
});

const downloadingStatus = {
  ready: false,
  count: 0,
  hash: null,
  checkedAt: null,
  refreshing: true,
  phase: "downloading" as const,
  downloadedBytes: 524_288,
  totalBytes: 1_048_576,
  lastError: null,
};

const readyStatus: SteamCatalogStatus = {
  ready: true,
  count: 204_809,
  hash: "test",
  checkedAt: new Date().toISOString(),
  refreshing: false,
  phase: "ready",
  downloadedBytes: 1_605_149,
  totalBytes: 1_605_149,
  lastError: null,
};

describe("App", () => {
  it("shows the library immediately while cached catalog status is pending", async () => {
    let resolveStatus: (status: SteamCatalogStatus) => void = () => {};
    const pending = new Promise<SteamCatalogStatus>((resolve) => {
      resolveStatus = resolve;
    });

    render(
      <App
        api={createTestApi({
          steamCatalogStatus: () => pending,
        })}
      />,
    );

    expect(await screen.findByRole("article", { name: "Aster" })).toBeInTheDocument();
    expect(
      screen.getByText("Reading the cached catalog"),
    ).toBeInTheDocument();
    expect(
      screen.queryByText("Continue without catalog"),
    ).not.toBeInTheDocument();
    expect(
      screen.queryByRole("dialog", { name: /Steam catalog/ }),
    ).not.toBeInTheDocument();

    await act(async () => {
      resolveStatus(readyStatus);
    });
    await waitFor(() =>
      expect(
        screen.queryByText("Reading the cached catalog"),
      ).not.toBeInTheDocument(),
    );
  });

  it("shows real Steam catalog download progress in the library header", async () => {
    render(
      <App
        api={createTestApi({
          steamCatalogStatus: async () => downloadingStatus,
          steamCatalogRefresh: async () => downloadingStatus,
        })}
      />,
    );

    expect(await screen.findByRole("article", { name: "Aster" })).toBeInTheDocument();
    const header = screen.getByRole("heading", { name: "Library" }).closest("header")!;
    expect(await within(header).findByText("Downloading Steam catalog")).toBeVisible();
    expect(within(header).getByText("50%")).toBeVisible();
    expect(
      screen.queryByText("Continue without catalog"),
    ).not.toBeInTheDocument();
  });

  it("keeps the library usable and offers Retry when the catalog update fails", async () => {
    const steamCatalogRefresh = vi.fn(async () => {
      throw new Error("offline");
    });

    render(
      <App
        api={createTestApi({
          steamCatalogStatus: async () => ({
            ...downloadingStatus,
            refreshing: false,
            phase: "idle" as const,
            downloadedBytes: 0,
            totalBytes: null,
          }),
          steamCatalogRefresh,
        })}
      />,
    );

    expect(await screen.findByRole("article", { name: "Aster" })).toBeInTheDocument();
    expect(await screen.findByText("Catalog update failed")).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Retry catalog" }),
    ).toBeInTheDocument();
    expect(
      screen.queryByText("Continue without catalog"),
    ).not.toBeInTheDocument();
  });

  it("navigates between the library and settings", async () => {
    const user = userEvent.setup();
    render(<App api={api} />);

    expect(await screen.findByRole("article", { name: "Aster" })).toBeInTheDocument();

    const nav = screen.getByRole("navigation", { name: "Main" });
    await user.click(within(nav).getByRole("button", { name: "Settings" }));

    expect(await screen.findByText("DeckLink 0.1.0")).toBeInTheDocument();
    expect(await screen.findByText("Fixture Player")).toBeInTheDocument();
    expect(screen.getByText("3 existing shortcuts")).toBeInTheDocument();
    expect(screen.getByText("Live + offline")).toBeInTheDocument();
    expect(
      screen.getByText(/Live import uses the running Steam client/),
    ).toBeInTheDocument();

    await user.click(within(nav).getByRole("button", { name: "Library" }));
    expect(await screen.findByRole("article", { name: "Aster" })).toBeInTheDocument();
  });

  it("shares scan root changes between settings and the library", async () => {
    const user = userEvent.setup();
    const root = { id: "/games", path: "/home/deck/Games" };
    const listScanRoots = vi.fn(async () => []);
    const addScanRoot = vi.fn(async () => [root]);
    const removeScanRoot = vi.fn(async () => []);

    render(
      <App
        api={createTestApi({
          listScanRoots,
          addScanRoot,
          removeScanRoot,
          chooseScanFolder: async () => "/home/deck/Games",
        })}
      />,
    );

    expect(await screen.findByRole("article", { name: "Aster" })).toBeInTheDocument();
    const nav = screen.getByRole("navigation", { name: "Main" });

    await user.click(within(nav).getByRole("button", { name: "Settings" }));
    expect(
      await screen.findByText(/No folders approved yet/),
    ).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Add folder" }));
    await waitFor(() => expect(addScanRoot).toHaveBeenCalledWith("/home/deck/Games"));
    expect(await screen.findByText("/home/deck/Games")).toBeInTheDocument();

    await user.click(within(nav).getByRole("button", { name: "Library" }));
    expect(await screen.findByText(/1 scan folder/)).toBeInTheDocument();
    expect(listScanRoots).toHaveBeenCalledTimes(1);

    await user.click(within(nav).getByRole("button", { name: "Settings" }));
    await user.click(
      await screen.findByRole("button", { name: "Remove /home/deck/Games" }),
    );
    await waitFor(() => expect(removeScanRoot).toHaveBeenCalledWith("/games"));

    await user.click(within(nav).getByRole("button", { name: "Library" }));
    expect(await screen.findByText(/0 scan folders/)).toBeInTheDocument();
    expect(listScanRoots).toHaveBeenCalledTimes(1);
  });

  it("uses a catalog refresh from settings in the shared library status", async () => {
    const user = userEvent.setup();
    const failedStatus: SteamCatalogStatus = {
      ...readyStatus,
      ready: false,
      phase: "error",
      lastError: "Network unavailable",
    };
    const steamCatalogRefresh = vi.fn(async (force = false) =>
      force ? failedStatus : readyStatus,
    );

    render(
      <App
        api={createTestApi({
          steamCatalogStatus: async () => readyStatus,
          steamCatalogRefresh,
        })}
      />,
    );

    expect(await screen.findByRole("article", { name: "Aster" })).toBeInTheDocument();
    const nav = screen.getByRole("navigation", { name: "Main" });

    await user.click(within(nav).getByRole("button", { name: "Settings" }));
    await user.click(
      await screen.findByRole("button", { name: "Refresh now" }),
    );
    await waitFor(() =>
      expect(steamCatalogRefresh).toHaveBeenCalledWith(true),
    );
    expect(await screen.findByText("Network unavailable")).toBeInTheDocument();

    await user.click(within(nav).getByRole("button", { name: "Library" }));
    expect(
      await screen.findByText("Catalog update failed"),
    ).toBeInTheDocument();
  });
});
