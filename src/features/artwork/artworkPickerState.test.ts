import { describe, expect, it } from "vitest";
import type { ArtworkAsset, ArtworkGame } from "../../types/artwork";
import {
  artworkPickerReducer,
  initialArtworkPickerState,
} from "./artworkPickerState";

const game: ArtworkGame = {
  id: 7,
  name: "Aster",
  releaseDate: null,
  types: [],
  verified: true,
};
const otherGame: ArtworkGame = {
  id: 8,
  name: "Lanternfall",
  releaseDate: null,
  types: [],
  verified: true,
};
const asset: ArtworkAsset = {
  id: 1,
  score: 1,
  style: "official",
  width: 600,
  height: 900,
  mime: "image/jpeg",
  url: "https://example.test/portrait.jpg",
  thumbUrl: "https://example.test/thumb.jpg",
  author: "test",
};

describe("artworkPickerReducer", () => {
  it("resets the category, choices and save error for a new match", () => {
    const state = artworkPickerReducer(
      {
        ...initialArtworkPickerState(game, { portrait: asset }),
        category: "hero",
        saveError: "old error",
      },
      { type: "select-match", game: otherGame },
    );

    expect(state).toEqual(initialArtworkPickerState(otherGame, {}));
  });

  it("keeps state when the same match is selected again", () => {
    const state = initialArtworkPickerState(game, { portrait: asset });
    expect(artworkPickerReducer(state, { type: "select-match", game })).toBe(
      state,
    );
  });

  it("clears the match without changing the selected category or save error", () => {
    const state = {
      ...initialArtworkPickerState(game, { portrait: asset }),
      category: "hero" as const,
      saveError: "keep",
    };
    const next = artworkPickerReducer(state, { type: "clear-match" });

    expect(next.game).toBeNull();
    expect(next.choices).toEqual({});
    expect(next.category).toBe("hero");
    expect(next.saveError).toBe("keep");
  });

  it("toggles one choice per category and clears the save error", () => {
    const state = artworkPickerReducer(
      { ...initialArtworkPickerState(game, {}), saveError: "old" },
      { type: "toggle-choice", category: "portrait", asset },
    );
    expect(state.choices).toEqual({ portrait: asset });
    expect(state.saveError).toBeNull();

    expect(
      artworkPickerReducer(state, {
        type: "toggle-choice",
        category: "portrait",
        asset,
      }).choices,
    ).toEqual({});
  });
});
