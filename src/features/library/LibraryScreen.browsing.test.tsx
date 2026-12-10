import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { mockLibrary } from "../../lib/ipc/mockLibrary";
import { createTestApi } from "../../test/api";
import type { LibrarySnapshot } from "../../types/library";
import {
  apiWith,
  candidateWith,
  libraryWithCandidate,
} from "./libraryScreenFixtures";
import { LibraryScreen } from "./libraryScreenTestSupport";

describe("LibraryScreen browsing and selection", () => {
  it("renders the mock library and reports selection in explicit mode", async () => {
    const user = userEvent.setup();
    render(<LibraryScreen api={apiWith()} />);

    expect(await screen.findByRole("article", { name: "Aster" })).toBeInTheDocument();
    expect(screen.getByText(/9 games/)).toBeInTheDocument();
    expect(
      screen.queryByRole("checkbox", { name: "Select Aster" }),
    ).not.toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Select games" }));

    expect(screen.getByText("0 games selected")).toBeInTheDocument();
    const aster = screen.getByRole("checkbox", { name: "Select Aster" });
    const hollowKnight = screen.getByRole("checkbox", {
      name: "Select Velvet Comet",
    });

    expect(aster).toBeEnabled();
    expect(hollowKnight).toBeDisabled();

    await user.click(aster);
    expect(screen.getByText("1 game selected")).toBeInTheDocument();

    await user.click(aster);
    expect(screen.getByText("0 games selected")).toBeInTheDocument();
  });

  it("filters with search and clears an empty result", async () => {
    const user = userEvent.setup();
    render(<LibraryScreen api={apiWith()} />);

    await screen.findByRole("article", { name: "Aster" });
    const search = screen.getByRole("searchbox", { name: "Search library" });

    await user.type(search, "lanternfall");
    expect(screen.queryByText("Aster")).not.toBeInTheDocument();
    expect(screen.getByRole("article", { name: "Lanternfall" })).toBeInTheDocument();

    await user.clear(search);
    await user.type(search, "no such game");
    expect(await screen.findByText("No games match")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Clear filters" }));
    expect(await screen.findByRole("article", { name: "Aster" })).toBeInTheDocument();
    expect(search).toHaveValue("");
  });

  it("selects every importable game in the current view", async () => {
    const user = userEvent.setup();
    render(<LibraryScreen api={apiWith()} />);

    await screen.findByRole("article", { name: "Aster" });
    await user.click(screen.getByRole("button", { name: "Select games" }));
    expect(screen.getByRole("button", { name: "Exit selection" })).toBeVisible();
    await user.click(screen.getByRole("button", { name: "Select all shown" }));

    expect(screen.getByText("6 games selected")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Deselect all" }));
    expect(screen.getByText("0 games selected")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Exit selection" }));
    expect(screen.getByRole("button", { name: "Select games" })).toHaveFocus();
  });

  it("keeps selected games when filters hide them and offers a reset", async () => {
    const user = userEvent.setup();
    render(<LibraryScreen api={apiWith()} />);

    await screen.findByRole("article", { name: "Aster" });
    await user.click(screen.getByRole("button", { name: "Select games" }));
    await user.click(screen.getByRole("checkbox", { name: "Select Aster" }));
    await user.type(
      screen.getByRole("searchbox", { name: "Search library" }),
      "lanternfall",
    );

    expect(
      screen.getByText("1 selected game is hidden by filters"),
    ).toBeInTheDocument();
    expect(screen.getByText("1 game selected")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Select all shown" }));
    expect(screen.getByText("2 games selected")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Deselect shown" }));
    expect(screen.getByText("1 game selected")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Show all" }));
    expect(screen.getByRole("article", { name: "Aster" })).toBeInTheDocument();
    expect(screen.getByText("1 game selected")).toBeInTheDocument();
    await user.type(screen.getByRole("searchbox", { name: "Search library" }), "lanternfall");
    await user.click(screen.getByRole("button", { name: "Deselect all" }));
    expect(screen.getByText("0 games selected")).toBeInTheDocument();
  });

  it("leaves selection mode with Escape", async () => {
    const user = userEvent.setup();
    render(<LibraryScreen api={apiWith()} />);

    await screen.findByRole("article", { name: "Aster" });
    await user.click(screen.getByRole("button", { name: "Select games" }));
    expect(
      screen.getByRole("checkbox", { name: "Select Aster" }),
    ).toBeInTheDocument();

    await user.keyboard("{Escape}");

    expect(
      screen.queryByRole("checkbox", { name: "Select Aster" }),
    ).not.toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Select games" }),
    ).toBeInTheDocument();
  });

  it("switches between the cover grid and compact list", async () => {
    const user = userEvent.setup();
    render(<LibraryScreen api={apiWith()} />);

    await screen.findByRole("article", { name: "Aster" });
    expect(
      screen.queryByRole("list", { name: "Game list" }),
    ).not.toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "List view" }));
    expect(
      screen.getByRole("list", { name: "Game list" }),
    ).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "List view" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );

    await user.click(screen.getByRole("button", { name: "Grid view" }));
    expect(
      screen.queryByRole("list", { name: "Game list" }),
    ).not.toBeInTheDocument();
  });

  it("opens the inspector and changes the launch target", async () => {
    const user = userEvent.setup();
    const alternate = candidateWith({
      id: "candidate-aster-alt-test",
      title: "Aster Alt Test",
      executable: "/home/deck/Games/Aster/AsterAlt.exe",
      recommended: false,
    });
    const library = libraryWithCandidate(alternate);
    const updateInstallation = vi.fn(async () => library);

    render(
      <LibraryScreen
        api={createTestApi({
          listLibrary: async () => library,
          updateInstallation,
        })}
      />,
    );

    const card = await screen.findByRole("article", { name: "Aster" });
    await user.click(
      within(card).getByRole("button", { name: "Open details for Aster" }),
    );

    const inspector = screen.getByRole("dialog", {
      name: "Game details",
    });
    const target = within(inspector).getByLabelText(
      "Launch target",
    ) as HTMLSelectElement;
    expect(target.value).toBe("candidate-aster");

    await user.selectOptions(target, alternate.id);

    await waitFor(() =>
      expect(updateInstallation).toHaveBeenCalledWith(
        expect.objectContaining({
          id: "aster",
          preferredTarget: expect.objectContaining({
            id: "candidate-aster-alt-test",
          }),
        }),
      ),
    );
    expect(
      await within(
        screen.getByRole("dialog", { name: "Game details" }),
      ).findByDisplayValue("Aster Alt Test"),
    ).toBeInTheDocument();
  });

  it("keeps ignored target decisions when helpers are hidden", async () => {
    const user = userEvent.setup();
    const ignored = candidateWith({
      id: "candidate-aster-helper",
      title: "Aster Helper",
      executable: "/home/deck/Games/Aster/AsterHelper.exe",
      role: "configuration-tool",
      recommended: false,
      ignored: true,
    });
    const library = libraryWithCandidate(ignored);
    const updateInstallation = vi.fn(async () => library);

    render(
      <LibraryScreen
        api={createTestApi({
          listLibrary: async () => library,
          updateInstallation,
        })}
      />,
    );

    expect(
      await screen.findByRole("article", { name: "Aster" }),
    ).toBeInTheDocument();
    expect(
      screen.queryByRole("article", { name: "Aster Helper" }),
    ).not.toBeInTheDocument();

    await user.click(
      screen.getByRole("button", { name: "More library actions" }),
    );
    await user.click(screen.getByRole("menuitem", { name: "Show helpers" }));

    const card = screen.getByRole("article", { name: "Aster" });
    await user.click(
      within(card).getByRole("button", { name: "Open details for Aster" }),
    );
    const inspector = screen.getByRole("dialog", {
      name: "Game details",
    });
    await user.selectOptions(
      within(inspector).getByLabelText("Launch target"),
      "candidate-aster-alt",
    );

    await waitFor(() =>
      expect(updateInstallation).toHaveBeenCalledWith(
        expect.objectContaining({
          id: "aster",
          preferredTarget: expect.objectContaining({
            id: "candidate-aster-alt",
          }),
          ignoredTargetIds: ["candidate-aster-helper"],
        }),
      ),
    );
  });

  it("prunes a selection that disappears after a rescan", async () => {
    const user = userEvent.setup();
    const rescan: LibrarySnapshot = {
      ...mockLibrary,
      candidates: mockLibrary.candidates.filter(
        (candidate) =>
          candidate.id !== "candidate-aster" &&
          candidate.id !== "candidate-aster-alt",
      ),
    };
    const listLibrary = vi
      .fn<() => Promise<LibrarySnapshot>>()
      .mockResolvedValueOnce(mockLibrary)
      .mockResolvedValue(rescan);

    render(<LibraryScreen api={createTestApi({ listLibrary })} />);

    await screen.findByRole("article", { name: "Aster" });
    await user.click(screen.getByRole("button", { name: "Select games" }));
    await user.click(screen.getByRole("checkbox", { name: "Select Aster" }));
    expect(screen.getByText("1 game selected")).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Review import" }),
    ).toBeEnabled();

    await user.click(screen.getByRole("button", { name: "Rescan games" }));

    expect(await screen.findByText("0 games selected")).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Review import" }),
    ).toBeDisabled();
    expect(
      screen.queryByRole("article", { name: "Aster" }),
    ).not.toBeInTheDocument();
  });

  it("restores the previous target when saving fails", async () => {
    const user = userEvent.setup();
    const alternate = candidateWith({
      id: "candidate-aster-alt-test",
      title: "Aster Alt Test",
      executable: "/home/deck/Games/Aster/AsterAlt.exe",
      recommended: false,
    });
    const library = libraryWithCandidate(alternate);
    const updateInstallation = vi.fn(async () => {
      throw new Error("Steam is read-only");
    });

    render(
      <LibraryScreen
        api={createTestApi({
          listLibrary: async () => library,
          updateInstallation,
        })}
      />,
    );

    const card = await screen.findByRole("article", { name: "Aster" });
    await user.click(
      within(card).getByRole("button", { name: "Open details for Aster" }),
    );
    const inspector = screen.getByRole("dialog", {
      name: "Game details",
    });
    const target = within(inspector).getByLabelText(
      "Launch target",
    ) as HTMLSelectElement;
    await user.selectOptions(target, alternate.id);

    expect(await screen.findByText("Steam is read-only")).toBeInTheDocument();
    expect(
      within(
        screen.getByRole("dialog", { name: "Game details" }),
      ).getByLabelText("Launch target"),
    ).toHaveValue("candidate-aster");
  });

  it("retries the failed target save when Try again is pressed", async () => {
    const user = userEvent.setup();
    const alternate = candidateWith({
      id: "candidate-aster-alt-retry",
      title: "Aster Alt Retry",
      executable: "/home/deck/Games/Aster/AsterRetry.exe",
      recommended: false,
    });
    const library = libraryWithCandidate(alternate);
    const updateInstallation = vi
      .fn<DeckLinkApi["updateInstallation"]>()
      .mockRejectedValueOnce(new Error("Steam is read-only"))
      .mockResolvedValue(library);

    render(
      <LibraryScreen
        api={createTestApi({
          listLibrary: async () => library,
          updateInstallation,
        })}
      />,
    );

    const card = await screen.findByRole("article", { name: "Aster" });
    await user.click(
      within(card).getByRole("button", { name: "Open details for Aster" }),
    );
    await user.selectOptions(
      screen.getByLabelText("Launch target"),
      alternate.id,
    );

    expect(await screen.findByText("Steam is read-only")).toBeInTheDocument();
    expect(updateInstallation).toHaveBeenCalledTimes(1);

    await user.click(screen.getByRole("button", { name: "Try again" }));

    await waitFor(() => expect(updateInstallation).toHaveBeenCalledTimes(2));
    await waitFor(() =>
      expect(screen.queryByText("Steam is read-only")).not.toBeInTheDocument(),
    );
    expect(
      await within(
        screen.getByRole("dialog", { name: "Game details" }),
      ).findByDisplayValue("Aster Alt Retry"),
    ).toBeInTheDocument();
  });
});
