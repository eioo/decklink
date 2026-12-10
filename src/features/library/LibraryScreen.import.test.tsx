import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { mockOfficialArtwork } from "../../lib/ipc/mockArtwork";
import { mockLibrary } from "../../lib/ipc/mockLibrary";
import { createTestApi } from "../../test/api";
import type { CandidateEdit } from "../../types/library";
import { liveShortcut, liveShortcutList } from "./libraryScreenFixtures";
import { LibraryScreen } from "./libraryScreenTestSupport";

describe("LibraryScreen import review", () => {
  it("reviews only eligible games shown in Not imported without entering selection", async () => {
    const user = userEvent.setup();
    render(<LibraryScreen api={createTestApi()} />);

    await screen.findByRole("article", { name: "Aster" });
    const review = screen.getByRole("button", { name: "Review import" });
    expect(review).toBeEnabled();
    expect(screen.getByText("9 shown")).toBeVisible();
    await user.selectOptions(screen.getByRole("combobox", { name: "Game status" }), "new");
    expect(screen.getByText("6 shown")).toBeVisible();
    const search = screen.getByRole("searchbox", { name: "Search library" });
    expect(screen.getByRole("button", { name: "Review import" })).toBe(review);
    await user.type(search, "no matching game");
    expect(review).toBeDisabled();
    await user.clear(search);
    await user.type(search, "lanternfall");
    await user.click(review);

    const dialog = await screen.findByRole("dialog", { name: "Review import" });
    expect(within(dialog).getByText("Lanternfall")).toBeVisible();
    expect(within(dialog).getByRole("button", { name: "Add 1 game to Steam" })).toBeVisible();
    await user.keyboard("{Escape}");
    expect(dialog).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Select games" })).toBeVisible();
    await user.click(screen.getByRole("button", { name: "Select games" }));
    expect(screen.getByRole("button", { name: "Review import" })).toBe(review);
    expect(review).toBeDisabled();
  });

  it("opens import review from the inspector primary action", async () => {
    const user = userEvent.setup();

    render(<LibraryScreen api={createTestApi()} />);

    const card = await screen.findByRole("article", { name: "Aster" });
    await user.click(
      within(card).getByRole("button", { name: "Open details for Aster" }),
    );
    await user.click(
      within(
        screen.getByRole("dialog", { name: "Game details" }),
      ).getByRole("button", { name: "Import to Steam" }),
    );

    expect(
      await screen.findByRole("dialog", { name: "Review import" }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Add 1 game to Steam" }),
    ).toBeInTheDocument();
  });

  it("saves an existing game rename before opening review for update", async () => {
    const user = userEvent.setup();
    const updateCandidate = vi.fn(async (edit: CandidateEdit) => ({
      ...mockLibrary,
      candidates: mockLibrary.candidates.map((candidate) =>
        candidate.id === edit.id
          ? { ...candidate, title: edit.title }
          : candidate,
      ),
    }));
    const hollowKnight = mockLibrary.candidates.find(
      (candidate) => candidate.id === "candidate-velvet-comet",
    );
    if (!hollowKnight) {
      throw new Error("Missing Velvet Comet fixture");
    }

    render(
      <LibraryScreen
        api={createTestApi({
          updateCandidate,
          listLiveShortcuts: async () =>
            liveShortcutList([
              liveShortcut({
                appId: 2_900_000_001,
                appName: hollowKnight.title,
                executable: hollowKnight.executable,
                startDir: hollowKnight.workingDirectory,
              }),
            ]),
        })}
      />,
    );

    const card = await screen.findByRole("article", { name: "Velvet Comet" });
    await user.click(
      within(card).getByRole("button", {
        name: "Open details for Velvet Comet",
      }),
    );
    const inspector = screen.getByRole("dialog", { name: "Game details" });
    const name = within(inspector).getByRole("textbox", {
      name: "Display name",
    });
    await user.clear(name);
    await user.type(name, "Velvet Comet: Renamed");

    const update = within(inspector).getByRole("button", {
      name: "Update in Steam library",
    });
    expect(update).toBeEnabled();
    await user.click(update);

    await waitFor(() =>
      expect(updateCandidate).toHaveBeenCalledWith(
        expect.objectContaining({
          id: "candidate-velvet-comet",
          title: "Velvet Comet: Renamed",
        }),
      ),
    );
    expect(
      await screen.findByRole("dialog", { name: "Review update" }),
    ).toBeInTheDocument();
    expect(await screen.findByText("Ready to update")).toBeVisible();
    expect(
      screen.getByRole("button", { name: "Update 1 game in Steam" }),
    ).toBeVisible();
  });

  it("opens the review with the selected games and their saved artwork", async () => {
    const user = userEvent.setup();
    const artwork = mockOfficialArtwork("candidate-aster", "Aster");

    render(
      <LibraryScreen
        api={createTestApi({
          listCandidateArtwork: async () => [artwork],
        })}
      />,
    );

    await screen.findByRole("article", { name: "Aster" });
    await user.click(screen.getByRole("button", { name: "Select games" }));
    await user.click(screen.getByRole("checkbox", { name: "Select Aster" }));
    await user.click(screen.getByRole("button", { name: "Review import" }));

    expect(
      await screen.findByRole("dialog", { name: "Review import" }),
    ).toBeInTheDocument();
    expect(screen.queryByText(/Artwork:/)).not.toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Add 1 game to Steam" }),
    ).toBeInTheDocument();
  });
});
