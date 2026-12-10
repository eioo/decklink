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

  it("sends an existing shortcut update with confirmation", async () => {
    const result = {
      appId: 7,
      verified: true,
      shortcut: null,
      warnings: [],
    };
    tauri.invoke.mockResolvedValue(result);
    const update = {
      appId: 7,
      expectedName: "Old name",
      name: "New name",
      executable: "/home/deck/Games/Game/Game",
      startDir: "/home/deck/Games/Game",
      launchOptions: "",
      compatibilityTool: "",
    };

    await expect(api.updateLiveShortcut(update, true)).resolves.toEqual(result);
    expect(tauri.invoke).toHaveBeenCalledWith("update_live_shortcut", {
      update: { ...update, confirm: true },
    });
  });
});
