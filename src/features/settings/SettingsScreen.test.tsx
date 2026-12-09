import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { createTestApi } from "../../test/api";
import type { SteamOverview } from "../../types/steam";
import { SettingsScreen } from "./SettingsScreen";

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
    warnings: ["Detection warning"],
  }),
): DeckLinkApi {
  return createTestApi({ listSteamTargets });
}

const appInfo = {
  name: "DeckLink",
  version: "0.1.0",
  steamWritesEnabled: false,
};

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

  it("shows a readable empty state when no installation is found", async () => {
    render(
      <SettingsScreen
        appInfo={appInfo}
        api={apiWith(async () => ({ installations: [], warnings: [] }))}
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
      .mockResolvedValue({ installations: [], warnings: [] });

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
});
