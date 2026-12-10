import { act, renderHook, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { mockLibrary } from "../../lib/ipc/mockLibrary";
import { createTestApi } from "../../test/api";
import type { ScanJob } from "../../types/discovery";
import type { InstallationEdit, LibrarySnapshot } from "../../types/library";
import { useScanRoots } from "../discovery/useScanRoots";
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

function useLibraryWithRoots(api: ReturnType<typeof createTestApi>) {
  const roots = useScanRoots(api);
  return useLibrary(api, roots);
}

const runningScan: ScanJob = {
  jobId: "cadence-scan",
  state: "running",
  progress: {
    directoriesVisited: 1,
    entriesVisited: 1,
    filesInspected: 1,
    candidatesFound: 0,
    elapsedMs: 300,
  },
  snapshot: null,
  error: null,
};

describe("useLibrary", () => {
  it("keeps an optimistic in-Steam status when a stale mutation result arrives", async () => {
    const api = createTestApi({
      listLibrary: async () => mockLibrary,
      listLiveShortcuts: async () => emptyLiveShortcuts,
      updateInstallation: async () => mockLibrary,
    });
    const { result } = renderHook(() => useLibraryWithRoots(api));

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
    const { result } = renderHook(() => useLibraryWithRoots(api));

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

  it("keeps the scan poll cadence across status updates", async () => {
    vi.useFakeTimers();
    try {
      const getScanStatus = vi.fn(async () => structuredClone(runningScan));
      const api = createTestApi({
        listLibrary: async () => mockLibrary,
        listScanRoots: async () => [{ id: "/root", path: "/root" }],
        listLiveShortcuts: async () => emptyLiveShortcuts,
        startScan: async () => runningScan,
        getScanStatus,
      });
      const { result } = renderHook(() => useLibraryWithRoots(api));

      await act(async () => {});
      expect(result.current.roots.length).toBeGreaterThan(0);

      await act(async () => {
        await result.current.startScan();
      });
      expect(getScanStatus).not.toHaveBeenCalled();

      await act(async () => {
        await vi.advanceTimersByTimeAsync(300);
      });
      expect(getScanStatus).toHaveBeenCalledTimes(1);

      await act(async () => {
        await vi.advanceTimersByTimeAsync(499);
      });
      expect(getScanStatus).toHaveBeenCalledTimes(1);

      await act(async () => {
        await vi.advanceTimersByTimeAsync(1);
      });
      expect(getScanStatus).toHaveBeenCalledTimes(2);
    } finally {
      vi.useRealTimers();
    }
  });
});
