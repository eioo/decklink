import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { createTestApi } from "../../test/api";
import { mockLibrary } from "../../lib/ipc/mockLibrary";
import type { ArtworkAsset, ArtworkGame, CandidateArtwork } from "../../types/artwork";
import { ArtworkPicker } from "./ArtworkPicker";

const candidate = mockLibrary.candidates[0];

const game: ArtworkGame = {
  id: 42,
  name: "Aster",
  releaseDate: 1600000000,
  types: ["steam"],
  verified: true,
};

const asset: ArtworkAsset = {
  id: 7,
  score: 10,
  style: "alternate",
  width: 600,
  height: 900,
  mime: "image/png",
  url: "https://cdn2.steamgriddb.com/grid/aster.png",
  thumbUrl: "https://cdn2.steamgriddb.com/thumb/aster.png",
  author: "Tester",
};

function pickerApi(overrides: Parameters<typeof createTestApi>[0] = {}) {
  return createTestApi({
    getArtworkKeyStatus: async () => ({
      configured: true,
      storage: "session",
    }),
    searchArtworkGames: async () => [game],
    listArtwork: async () => [asset],
    saveCandidateArtwork: async (value: CandidateArtwork) => [value],
    ...overrides,
  });
}

describe("ArtworkPicker", () => {
  it("searches, matches, selects and saves artwork", async () => {
    const user = userEvent.setup();
    const onSaved = vi.fn();
    const onClose = vi.fn();
    const saveCandidateArtwork = vi.fn(async (value: CandidateArtwork) => [
      value,
    ]);

    render(
      <ArtworkPicker
        api={pickerApi({ saveCandidateArtwork })}
        candidate={candidate}
        existing={null}
        onSaved={onSaved}
        onClose={onClose}
      />,
    );

    expect(
      await screen.findByRole("button", { name: /Aster/ }),
    ).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: /Aster/ }));

    const artworkButton = await screen.findByRole("button", {
      name: /Choose Portrait artwork/,
    });
    await user.click(artworkButton);

    expect(
      screen.getByRole("button", { name: "Save artwork" }),
    ).toBeEnabled();

    await user.click(screen.getByRole("button", { name: "Save artwork" }));

    await waitFor(() => {
      expect(saveCandidateArtwork).toHaveBeenCalledWith({
        candidateId: candidate.id,
        provider: "steamgriddb",
        game,
        choices: [{ category: "portrait", asset }],
      });
    });
    expect(onSaved).toHaveBeenCalled();
    expect(onClose).toHaveBeenCalled();
  });

  it("retries a failed artwork category from the inline error banner", async () => {
    const user = userEvent.setup();
    const listArtwork = vi
      .fn<DeckLinkApi["listArtwork"]>()
      .mockRejectedValueOnce(new Error("Artwork service unavailable"))
      .mockResolvedValue([asset]);

    render(
      <ArtworkPicker
        api={pickerApi({ listArtwork })}
        candidate={candidate}
        existing={null}
        onSaved={() => {}}
        onClose={() => {}}
      />,
    );

    await user.click(await screen.findByRole("button", { name: /Aster/ }));

    expect(
      await screen.findByText("Artwork service unavailable"),
    ).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Try again" }));

    await waitFor(() => expect(listArtwork).toHaveBeenCalledTimes(2));
    expect(
      await screen.findByRole("button", { name: /Choose Portrait artwork/ }),
    ).toBeInTheDocument();
  });

  it("explains the missing key instead of searching", async () => {
    render(
      <ArtworkPicker
        api={pickerApi({
          getArtworkKeyStatus: async () => ({
            configured: false,
            storage: "session",
          }),
        })}
        candidate={candidate}
        existing={null}
        onSaved={() => {}}
        onClose={() => {}}
      />,
    );

    expect(
      await screen.findByText("SteamGridDB key required"),
    ).toBeInTheDocument();
    expect(
      screen.queryByLabelText("Search SteamGridDB games"),
    ).not.toBeInTheDocument();
  });

  it("does not load categories without a key but keeps the saved selection", async () => {
    const listArtwork = vi.fn(async () => [asset]);
    const existing: CandidateArtwork = {
      candidateId: candidate.id,
      game,
      choices: [{ category: "portrait", asset }],
    };

    render(
      <ArtworkPicker
        api={pickerApi({
          getArtworkKeyStatus: async () => ({
            configured: false,
            storage: "session",
          }),
          listArtwork,
        })}
        candidate={candidate}
        existing={existing}
        onSaved={() => {}}
        onClose={() => {}}
      />,
    );

    expect(
      await screen.findByText("SteamGridDB key required"),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Clear artwork" }),
    ).toBeInTheDocument();
    expect(listArtwork).not.toHaveBeenCalled();
  });

  it("clears an existing artwork selection", async () => {
    const user = userEvent.setup();
    const clearCandidateArtwork = vi.fn(async () => []);
    const onSaved = vi.fn();
    const existing: CandidateArtwork = {
      candidateId: candidate.id,
      game,
      choices: [{ category: "portrait", asset }],
    };

    render(
      <ArtworkPicker
        api={pickerApi({ clearCandidateArtwork })}
        candidate={candidate}
        existing={existing}
        onSaved={onSaved}
        onClose={() => {}}
      />,
    );

    await user.click(
      await screen.findByRole("button", { name: "Clear artwork" }),
    );

    await waitFor(() => {
      expect(clearCandidateArtwork).toHaveBeenCalledWith(candidate.id);
    });
    expect(onSaved).toHaveBeenCalledWith([]);
  });
});
