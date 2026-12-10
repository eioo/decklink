import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { mockOfficialArtwork } from "../../lib/ipc/mockArtwork";
import { createTestApi } from "../../test/api";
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
      ).getByRole("button", { name: "Review Steam import" }),
    );

    expect(
      await screen.findByRole("dialog", { name: "Review import" }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Add 1 game to Steam" }),
    ).toBeInTheDocument();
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
