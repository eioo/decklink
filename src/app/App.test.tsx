import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { createTestApi } from "../test/api";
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

describe("App", () => {
  it("shows real Steam catalog download progress before the shell is usable", async () => {
    const user = userEvent.setup();
    render(
      <App
        api={createTestApi({
          steamCatalogStatus: async () => downloadingStatus,
          steamCatalogRefresh: async () => downloadingStatus,
        })}
      />,
    );

    expect(
      await screen.findByText("Preparing Steam catalog"),
    ).toBeInTheDocument();
    const progress = screen.getByRole("progressbar", {
      name: "Steam catalog download progress",
    });
    expect(progress).toHaveAttribute("aria-valuenow", "50");
    expect(progress).toHaveAttribute(
      "aria-valuetext",
      "512 KB of 1 MB downloaded",
    );
    expect(screen.getByText("512 KB of 1 MB")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Skip download" }));
    expect(
      screen.queryByText("Preparing Steam catalog"),
    ).not.toBeInTheDocument();
  });

  it("navigates between the library and settings", async () => {
    const user = userEvent.setup();
    render(<App api={api} />);

    expect(await screen.findByText("Aster")).toBeInTheDocument();

    const nav = screen.getByRole("navigation", { name: "Main" });
    await user.click(within(nav).getByRole("button", { name: "Settings" }));

    expect(await screen.findByText("DeckLink 0.1.0")).toBeInTheDocument();
    expect(await screen.findByText("Fixture Player")).toBeInTheDocument();
    expect(screen.getByText("3 existing shortcuts")).toBeInTheDocument();
    expect(screen.getByText("Disabled")).toBeInTheDocument();
    expect(
      screen.getByText(/cannot change your Steam library/),
    ).toBeInTheDocument();

    await user.click(within(nav).getByRole("button", { name: "Library" }));
    expect(await screen.findByText("Aster")).toBeInTheDocument();
  });
});
