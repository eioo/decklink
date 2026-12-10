import { act, renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createTestApi } from "../../test/api";
import type { ArtworkGame } from "../../types/artwork";
import { useArtworkSearch } from "./useArtworkSearch";

const game: ArtworkGame = {
  id: 7,
  name: "Aster",
  releaseDate: null,
  types: [],
  verified: true,
};

afterEach(() => {
  vi.useRealTimers();
});

describe("useArtworkSearch", () => {
  it("debounces the query and only searches the latest term", async () => {
    vi.useFakeTimers();
    const searchArtworkGames = vi.fn(async () => [game]);
    const api = createTestApi({ searchArtworkGames });
    const { result } = renderHook(() =>
      useArtworkSearch(api, true, "aster", false),
    );

    act(() => {
      result.current.updateQuery("ha");
      result.current.updateQuery("hade");
      result.current.updateQuery("aster");
    });

    expect(searchArtworkGames).not.toHaveBeenCalled();
    await act(async () => {
      await vi.advanceTimersByTimeAsync(350);
    });

    expect(searchArtworkGames).toHaveBeenCalledTimes(1);
    expect(searchArtworkGames).toHaveBeenCalledWith("aster");
    expect(result.current.matches).toEqual([game]);
    expect(result.current.searching).toBe(false);
    expect(result.current.searchDirty).toBe(true);
  });

  it("clears results and marks the search dirty when the match is cleared", () => {
    const api = createTestApi({ searchArtworkGames: async () => [game] });
    const { result } = renderHook(() =>
      useArtworkSearch(api, true, "aster", false),
    );

    act(() => result.current.selectMatch());
    expect(result.current.searchDirty).toBe(false);

    act(() => result.current.clearMatch());
    expect(result.current.matches).toEqual([]);
    expect(result.current.searchDirty).toBe(true);
  });
});
