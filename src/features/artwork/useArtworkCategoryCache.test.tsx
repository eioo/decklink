import { act, renderHook, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { createTestApi } from "../../test/api";
import type { ArtworkAsset, ArtworkCategory } from "../../types/artwork";
import { useArtworkCategoryCache } from "./useArtworkCategoryCache";

function asset(id: number, category: ArtworkCategory): ArtworkAsset {
  return {
    id,
    score: 1,
    style: "official",
    width: 600,
    height: 900,
    mime: "image/jpeg",
    url: `https://example.test/${category}/${id}.jpg`,
    thumbUrl: `https://example.test/${category}/${id}-thumb.jpg`,
    author: null,
  };
}

describe("useArtworkCategoryCache", () => {
  it("loads each category once and keeps the cache when switching back", async () => {
    const listArtwork = vi.fn(async (_id: number, category: ArtworkCategory) => [
      asset(category === "portrait" ? 1 : 2, category),
    ]);
    const api = createTestApi({ listArtwork });
    const { result, rerender } = renderHook(
      ({ category }: { category: ArtworkCategory }) =>
        useArtworkCategoryCache(api, 7, category, true),
      { initialProps: { category: "portrait" as ArtworkCategory } },
    );

    await waitFor(() =>
      expect(result.current.currentAssets?.[0]?.id).toBe(1),
    );
    expect(result.current.loading).toBe(false);

    rerender({ category: "hero" });
    await waitFor(() => expect(result.current.currentAssets?.[0]?.id).toBe(2));

    rerender({ category: "portrait" });
    expect(result.current.currentAssets?.[0]?.id).toBe(1);
    expect(listArtwork).toHaveBeenCalledTimes(2);
  });

  it("resets the cache when the match changes", async () => {
    const listArtwork = vi.fn(async (id: number) => [asset(id, "portrait")]);
    const api = createTestApi({ listArtwork });
    const { result, rerender } = renderHook(
      ({ gameId }: { gameId: number }) =>
        useArtworkCategoryCache(api, gameId, "portrait", true),
      { initialProps: { gameId: 7 } },
    );

    await waitFor(() => expect(result.current.currentAssets?.[0]?.id).toBe(7));
    rerender({ gameId: 8 });
    await waitFor(() => expect(result.current.currentAssets?.[0]?.id).toBe(8));
  });

  it("clears the category error and retries", async () => {
    const listArtwork = vi
      .fn<() => Promise<ArtworkAsset[]>>()
      .mockRejectedValueOnce(new Error("offline"))
      .mockResolvedValue([asset(3, "portrait")]);
    const api = createTestApi({ listArtwork });
    const { result } = renderHook(() =>
      useArtworkCategoryCache(api, 7, "portrait", true),
    );

    await waitFor(() =>
      expect(result.current.error).toBe("offline"),
    );

    act(() => result.current.retryCategory());
    await waitFor(() => expect(result.current.currentAssets?.[0]?.id).toBe(3));
    expect(result.current.error).toBeNull();
    expect(listArtwork).toHaveBeenCalledTimes(2);
  });
});
