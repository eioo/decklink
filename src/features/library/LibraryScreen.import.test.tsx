import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { mockOfficialArtwork } from "../../lib/ipc/mockArtwork";
import { createTestApi } from "../../test/api";
import { LibraryScreen } from "./libraryScreenTestSupport";

describe("LibraryScreen import review", () => {
  it("opens import review from the inspector primary action", async () => {
    const user = userEvent.setup();

    render(<LibraryScreen api={createTestApi()} />);

    const card = await screen.findByRole("article", { name: "Aster" });
    await user.click(
      within(card).getByRole("button", { name: "Open details for Aster" }),
    );
    await user.click(
      within(
        screen.getByRole("complementary", { name: "Game details" }),
      ).getByRole("button", { name: "Add to Steam" }),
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
