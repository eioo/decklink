import { describe, expect, it } from "vitest";
import { normalizeLibrarySnapshot } from "./normalize";

const base = {
  target: {
    installationId: "mock-native",
    accountId: "preview",
    label: "Preview target",
    confirmed: false,
  },
  candidates: [],
  scannedAt: null,
  warnings: [],
};

describe("normalizeLibrarySnapshot", () => {
  it("fills arrays omitted by older preview or test data", () => {
    expect(normalizeLibrarySnapshot(base)).toEqual({
      ...base,
      installations: [],
      shortcuts: [],
      shortcutMatches: [],
    });
  });

  it("keeps arrays that the snapshot already provides", () => {
    const shortcut = {
      appId: 7,
      appName: "Aster",
      executable: "/games/Aster/Aster.exe",
      startDir: "/games/Aster",
      launchOptions: "",
    };
    const snapshot = {
      ...base,
      installations: [],
      shortcuts: [shortcut],
      shortcutMatches: [],
    };

    expect(normalizeLibrarySnapshot(snapshot)).toEqual(snapshot);
  });
});
