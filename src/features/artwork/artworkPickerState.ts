import type { ArtworkAsset, ArtworkCategory, ArtworkGame } from "../../types/artwork";

export type ArtworkPickerState = {
  game: ArtworkGame | null;
  category: ArtworkCategory;
  choices: Partial<Record<ArtworkCategory, ArtworkAsset>>;
  saveError: string | null;
};

export type ArtworkPickerAction =
  | { type: "select-match"; game: ArtworkGame }
  | { type: "clear-match" }
  | { type: "set-category"; category: ArtworkCategory }
  | { type: "toggle-choice"; category: ArtworkCategory; asset: ArtworkAsset }
  | { type: "set-save-error"; error: string | null };

export function artworkPickerReducer(
  state: ArtworkPickerState,
  action: ArtworkPickerAction,
): ArtworkPickerState {
  switch (action.type) {
    case "select-match":
      if (state.game?.id === action.game.id) {
        return state;
      }
      return {
        game: action.game,
        category: "portrait",
        choices: {},
        saveError: null,
      };
    case "clear-match":
      return {
        ...state,
        game: null,
        choices: {},
      };
    case "set-category":
      return { ...state, category: action.category };
    case "toggle-choice": {
      const next = { ...state.choices };
      if (state.choices[action.category]?.id === action.asset.id) {
        delete next[action.category];
      } else {
        next[action.category] = action.asset;
      }
      return { ...state, choices: next, saveError: null };
    }
    case "set-save-error":
      return { ...state, saveError: action.error };
  }
}

export function initialArtworkPickerState(
  game: ArtworkGame | null,
  choices: Partial<Record<ArtworkCategory, ArtworkAsset>>,
): ArtworkPickerState {
  return {
    game,
    category: "portrait",
    choices,
    saveError: null,
  };
}
