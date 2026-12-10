import { act, renderHook, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { mockOfficialArtwork } from "../../lib/ipc/mockArtwork";
import { mockLibrary } from "../../lib/ipc/mockLibrary";
import { createTestApi } from "../../test/api";
import type { Candidate } from "../../types/library";
import type {
  LiveArtworkResult,
  OfflineImportPlan,
  ShortcutDraft,
} from "../../types/steam";
import { importDraft } from "./draft";
import type { ReviewItem } from "./useImportReview";
import { useImportRunner } from "./useImportRunner";

function candidate(id: string): Candidate {
  const value = mockLibrary.candidates.find((item) => item.id === id);
  if (!value) {
    throw new Error(`Missing fixture candidate ${id}`);
  }
  return value;
}

const aster = candidate("candidate-aster");
const lanternfall = candidate("candidate-lanternfall");

function reviewItem(
  value: Candidate,
  artwork: ReviewItem["artwork"] = undefined,
): ReviewItem {
  return { candidate: value, duplicate: null, artwork };
}

function offlinePlan(drafts: ShortcutDraft[]): OfflineImportPlan {
  return {
    targetPath: "/home/deck/.local/share/Steam/userdata/1/config/shortcuts.vdf",
    expectedFingerprint: "offline-plan",
    shortcuts: drafts.map((draft, index) => ({
      name: draft.name,
      executable: draft.executable,
      startDir: draft.startDir,
      launchOptions: draft.launchOptions,
      storedExecutable: `"${draft.executable}"`,
      appId: 100 + index,
    })),
    updates: [],
    skipped: [],
    warnings: [],
  };
}

function runnerArgs(overrides: Record<string, unknown> = {}) {
  return {
    api: createTestApi(),
    items: [reviewItem(aster), reviewItem(lanternfall)],
    reviewMode: "live" as const,
    offlinePlan: null,
    setOfflinePlan: vi.fn(),
    canCreate: true,
    canUpdateArtwork: true,
    canUpdateShortcut: true,
    canPlanOffline: false,
    checking: false,
    checkError: null,
    planWarnings: [],
    onImported: vi.fn(),
    restartSteamIfNeeded: vi.fn(async () => {}),
    ...overrides,
  };
}

describe("useImportRunner", () => {
  it("maps an offline skipped reason into a failed outcome", async () => {
    const plan = offlinePlan([importDraft(aster)]);
    const planOfflineImport = vi.fn(async () => plan);
    const applyOfflineImport = vi.fn(async () => ({
      backupId: "backup-1",
      targetPath: plan.targetPath,
      added: [],
      skipped: [
        {
          name: aster.title,
          executable: aster.executable,
          reason: "name_conflict" as const,
        },
      ],
      warnings: [],
      artwork: [],
      updated: [],
    }));
    const setOfflinePlan = vi.fn();
    const onImported = vi.fn();

    const { result } = renderHook(() =>
      useImportRunner(
        runnerArgs({
          api: createTestApi({ planOfflineImport, applyOfflineImport }),
          items: [reviewItem(aster)],
          reviewMode: "offline",
          offlinePlan: plan,
          setOfflinePlan,
          canCreate: false,
          canPlanOffline: true,
          onImported,
        }),
      ),
    );

    await act(async () => {
      await result.current.runImport([aster.id]);
    });

    expect(planOfflineImport).toHaveBeenCalledWith([importDraft(aster)]);
    expect(setOfflinePlan).toHaveBeenCalledWith(plan);
    expect(result.current.outcomes[aster.id]).toEqual({
      state: "failed",
      message: "Not added: name conflict.",
    });
    expect(result.current.summary).toBe("Added 0 of 1 game.");
    expect(onImported).toHaveBeenCalledWith(new Set());
  });

  it("reports artwork progress and the final outcome for a live import", async () => {
    let releaseArtwork: (() => void) | undefined;
    const applyLiveArtwork = vi.fn(
      (_candidateId: string, appId: number) =>
        new Promise<LiveArtworkResult>((resolve) => {
          releaseArtwork = () =>
            resolve({
              appId,
              applied: ["Portrait"],
              failed: [],
              verified: true,
              warnings: [],
            });
        }),
    );
    const createLiveShortcut = vi.fn(async () => ({
      appId: 42,
      verified: true,
      shortcut: null,
      warnings: [],
    }));

    const { result } = renderHook(() =>
      useImportRunner(
        runnerArgs({
          api: createTestApi({ createLiveShortcut, applyLiveArtwork }),
          items: [
            reviewItem(
              lanternfall,
              mockOfficialArtwork(lanternfall.id, lanternfall.title),
            ),
          ],
        }),
      ),
    );

    await act(async () => {
      void result.current.runImport([lanternfall.id]);
    });

    await waitFor(() => expect(applyLiveArtwork).toHaveBeenCalledWith(
      lanternfall.id,
      42,
      true,
    ));
    expect(result.current.progress).toEqual({ completed: 0, total: 1 });
    expect(result.current.busy).toBe(true);

    await act(async () => {
      releaseArtwork?.();
    });

    await waitFor(() =>
      expect(result.current.outcomes[lanternfall.id]).toEqual({
        state: "added",
        appId: 42,
        warnings: [],
      }),
    );
    expect(result.current.summary).toBe(
      "Added 1 of 1 game. Artwork applied to 1 of 1 game.",
    );
    expect(result.current.progress).toBeNull();
    expect(result.current.busy).toBe(false);
  });
});
