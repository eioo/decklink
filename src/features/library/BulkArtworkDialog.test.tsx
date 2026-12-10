import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { mockOfficialArtwork } from "../../lib/ipc/mockArtwork";
import type { CandidateArtwork } from "../../types/artwork";
import { createTestApi } from "../../test/api";
import { LibraryScreen } from "./libraryScreenTestSupport";

it("shows saved artwork and lets SteamGridDB resolve a failed game without rerunning the batch", async () => {
  const user = userEvent.setup();
  const aster = mockOfficialArtwork("candidate-aster", "Aster");
  const lanternfall = mockOfficialArtwork("candidate-lanternfall", "Lanternfall");
  const cover = {
    ...lanternfall.choices[0].asset,
    thumbUrl: "https://cdn2.steamgriddb.com/thumb/lanternfall.png",
  };
  const applyOfficialArtwork = vi.fn(async (id: string) => {
    if (id === lanternfall.candidateId) throw new Error("No Steam artwork available.");
    return { kind: "applied" as const, artworks: [aster] };
  });
  const saveCandidateArtwork = vi.fn(async (artwork: CandidateArtwork) => [aster, artwork]);
  const api = createTestApi({
    applyOfficialArtwork,
    getArtworkKeyStatus: async () => ({ configured: true, storage: "session" }),
    searchArtworkGames: async () => [lanternfall.game],
    listArtwork: async () => [cover],
    saveCandidateArtwork,
  });

  render(<LibraryScreen api={api} />);
  await screen.findByRole("article", { name: "Aster" });
  await user.click(screen.getByRole("button", { name: "Select games" }));
  await user.click(screen.getByRole("checkbox", { name: "Select Aster" }));
  await user.click(screen.getByRole("checkbox", { name: "Select Lanternfall" }));
  await user.click(screen.getByRole("button", { name: "Apply official artwork" }));
  await user.click(screen.getByRole("button", { name: "Apply to 2 games" }));

  const batch = screen.getByRole("dialog", { name: "Apply official artwork" });
  await within(batch).findByText("1 of 2 saved · 0 need a match · 1 failed");
  const [asterRow, lanternfallRow] = within(batch).getAllByRole("listitem");
  expect(asterRow.querySelector("img")).toHaveAttribute(
    "src",
    aster.choices.find(({ category }) => category === "portrait")?.asset.thumbUrl,
  );
  expect(lanternfallRow.querySelector("img")).toBeNull();
  expect(
    within(asterRow).getByRole("button", {
      name: "Steam official artwork for Aster",
    }),
  ).toHaveTextContent("Steam official");

  const trigger = within(lanternfallRow).getByRole("button", {
    name: "Choose SteamGridDB artwork for Lanternfall",
  });
  await user.click(trigger);
  const picker = screen.getByRole("dialog", {
    name: "Choose artwork for Lanternfall",
  });
  await user.click(await within(picker).findByRole("button", { name: /Lanternfall/ }));
  await user.click(
    await within(picker).findByRole("button", {
      name: /Choose Portrait artwork/,
    }),
  );
  await user.click(within(picker).getByRole("button", { name: "Save artwork" }));

  expect(await within(batch).findByText("2 of 2 saved · 0 need a match · 0 failed")).toBeVisible();
  expect(lanternfallRow.querySelector("img")).toHaveAttribute("src", cover.thumbUrl);
  expect(saveCandidateArtwork).toHaveBeenCalledWith(
    expect.objectContaining({
      candidateId: lanternfall.candidateId,
      provider: "steamgriddb",
    }),
  );
  expect(applyOfficialArtwork).toHaveBeenCalledTimes(2);
  await waitFor(() => expect(trigger).toHaveFocus());
  await user.click(trigger);
  await user.keyboard("{Escape}");
  expect(lanternfallRow.querySelector("img")).toHaveAttribute("src", cover.thumbUrl);
  expect(saveCandidateArtwork).toHaveBeenCalledTimes(1);
});
