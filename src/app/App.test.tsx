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

describe("App", () => {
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
