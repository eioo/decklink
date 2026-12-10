import { act, renderHook } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { useLibraryViewPreferences } from "./libraryViewPreferences";

describe("library view preferences", () => {
  beforeEach(() => {
    window.localStorage.clear();
  });

  it("persists view, density and sort across mounts", () => {
    const first = renderHook(() => useLibraryViewPreferences());

    act(() => {
      first.result.current.setView("list");
      first.result.current.setDensity("large");
      first.result.current.setSort("status");
    });
    first.unmount();

    const second = renderHook(() => useLibraryViewPreferences());
    expect(second.result.current.preferences).toEqual({
      view: "list",
      density: "large",
      sort: "status",
    });
  });

  it("falls back safely when storage contains invalid values", () => {
    window.localStorage.setItem(
      "decklink.library.viewPreferences",
      JSON.stringify({ view: "carousel", density: "huge", sort: "random" }),
    );

    const { result } = renderHook(() => useLibraryViewPreferences());
    expect(result.current.preferences).toEqual({
      view: "grid",
      density: "normal",
      sort: "title-asc",
    });
  });
});
