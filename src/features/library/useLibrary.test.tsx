import { act, renderHook, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { mockLibrary } from "../../lib/ipc/mockLibrary";
import { createTestApi } from "../../test/api";
import type { InstallationEdit, LibrarySnapshot } from "../../types/library";
import { useLibrary } from "./useLibrary";

const emptyLiveShortcuts = {
  endpoint: "test",
  targetTitle: "Test",
  shortcuts: [],
  warnings: ["Live Steam is unavailable in this test."],
};

const installationEdit: InstallationEdit = {
  id: "aster",
  title: "Aster",
  preferredTarget: null,
  alternativeTargetIds: [],
  ignoredTargetIds: [],
  appId: null,
  sgdbGameId: null,
  sgdbName: null,
  confirmed: true,
};

function libraryWithConfirmedTarget(): LibrarySnapshot {
  return {
    ...mockLibrary,
    target: { ...mockLibrary.target, confirmed: true },
  };
}

describe("useLibrary", () => {
  it("keeps an optimistic in-Steam status when a stale mutation result arrives", async () => {
    const api = createTestApi({
      listLibrary: async () => mockLibrary,
      listLiveShortcuts: async () => emptyLiveShortcuts,
      updateInstallation: async () => mockLibrary,
    });
    const { result } = renderHook(() => useLibrary(api));

    await waitFor(() => expect(result.current.library).not.toBeNull());

    act(() => {
      result.current.markImported(new Set(["candidate-aster"]));
    });
    expect(
      result.current.library?.candidates.find(
        (candidate) => candidate.id === "candidate-aster",
      )?.status,
    ).toBe("in-steam");

    await act(async () => {
      await result.current.saveInstallation(installationEdit);
    });

    expect(
      result.current.library?.candidates.find(
        (candidate) => candidate.id === "candidate-aster",
      )?.status,
    ).toBe("in-steam");
  });

  it("keeps live shortcuts and target confirmation when the post-scan read fails", async () => {
    const initial = libraryWithConfirmedTarget();
    const listLibrary = vi
      .fn<() => Promise<LibrarySnapshot>>()
      .mockResolvedValueOnce(initial)
      .mockRejectedValue(new Error("list failed"));
    const api = createTestApi({
      listLibrary,
      listLiveShortcuts: async () => emptyLiveShortcuts,
    });
    const { result } = renderHook(() => useLibrary(api));

    await waitFor(() => expect(result.current.library).not.toBeNull());
    await waitFor(() => expect(result.current.roots.length).toBeGreaterThan(0));

    await act(async () => {
      await result.current.startScan();
    });

    await waitFor(() => expect(listLibrary).toHaveBeenCalledTimes(2));
    expect(result.current.library?.target.confirmed).toBe(true);
    expect(result.current.library?.shortcuts).toEqual(initial.shortcuts);
    expect(result.current.library?.shortcutMatches).toEqual(
      initial.shortcutMatches,
    );
  });
});
