import { describe, expect, it } from "vitest";
import { mockLibrary } from "../lib/ipc/mockLibrary";
import { createTestApi } from "./api";

describe("createTestApi", () => {
  it("overrides one preview method and keeps the rest of the surface", async () => {
    const custom = {
      ...mockLibrary,
      warnings: ["Test library"],
    };
    const api = createTestApi({ listLibrary: async () => custom });

    expect(await api.listLibrary()).toBe(custom);
    expect(await api.getArtworkPreferences()).toEqual({
      officialSource: "steam",
    });
    expect(await api.listScanRoots()).toEqual([
      { id: "/home/deck/Games", path: "/home/deck/Games" },
    ]);
  });
});
