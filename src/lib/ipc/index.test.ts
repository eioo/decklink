import { beforeEach, describe, expect, it, vi } from "vitest";

const tauri = vi.hoisted(() => ({
  invoke: vi.fn(),
  isTauri: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: tauri.invoke,
  isTauri: tauri.isTauri,
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: vi.fn(),
}));

import { api } from "./index";

const incompleteSnapshot = {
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

describe("IPC library boundary", () => {
  beforeEach(() => {
    tauri.isTauri.mockReturnValue(true);
    tauri.invoke.mockReset();
  });

  it("normalizes missing library arrays returned by the desktop bridge", async () => {
    tauri.invoke.mockResolvedValue(incompleteSnapshot);

    await expect(api.listLibrary()).resolves.toEqual({
      ...incompleteSnapshot,
      installations: [],
      shortcuts: [],
      shortcutMatches: [],
    });
  });
});
