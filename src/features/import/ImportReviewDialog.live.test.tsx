import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { mockOfficialArtwork } from "../../lib/ipc/mockArtwork";
import { createTestApi } from "../../test/api";
import type { OfflineImportPlan, ShortcutDraft } from "../../types/steam";
import { ImportReviewDialog } from "./ImportReviewDialog";
import {
  artworkMap,
  lanternfall,
  aster,
  liveShortcutFor,
  offlinePlan,
  offlineStatus,
} from "./importReviewTestSupport";

describe("ImportReviewDialog live import and artwork", () => {
  it("shows saved artwork, duplicates and only imports ready games", async () => {
    const user = userEvent.setup();
    const onImported = vi.fn();
    const onClose = vi.fn();
    const duplicate = liveShortcutFor(aster);
    const createLiveShortcut = vi.fn(async () => ({
      appId: 42,
      verified: true,
      shortcut: null,
      warnings: [],
    }));
    const applyLiveArtwork = vi.fn(
      async (_candidateId: string, appId: number) => ({
        appId,
        applied: ["Portrait", "Wide", "Hero", "Logo", "Icon"],
        failed: [],
        verified: true,
        warnings: [],
      }),
    );

    render(
      <ImportReviewDialog
        api={createTestApi({
          listLiveShortcuts: async () => ({
            endpoint: "http://127.0.0.1:8080",
            targetTitle: "Steam",
            shortcuts: [duplicate],
            warnings: [],
          }),
          createLiveShortcut,
          applyLiveArtwork,
        })}
        candidates={[aster, lanternfall]}
        artworkByCandidateId={artworkMap([
          [lanternfall.id, mockOfficialArtwork(lanternfall.id, lanternfall.title)],
        ])}
        onImported={onImported}
        onClose={onClose}
      />,
    );

    expect(await screen.findByText("Already in Steam")).toBeInTheDocument();

    const add = screen.getByRole("button", {
      name: "Add 1 game to Steam",
    });
    await waitFor(() => expect(add).toBeEnabled());
    await user.click(add);

    await waitFor(() =>
      expect(createLiveShortcut).toHaveBeenCalledWith(
        {
          name: "Lanternfall",
          executable: lanternfall.executable,
          startDir: lanternfall.workingDirectory,
          launchOptions: "",
          compatibilityTool: "",
          candidateId: lanternfall.id,
        },
        true,
      ),
    );
    expect(applyLiveArtwork).toHaveBeenCalledWith(
      "candidate-lanternfall",
      42,
      true,
    );
    expect(onImported).toHaveBeenCalledWith(new Set(["candidate-lanternfall"]));
    expect(
      await screen.findAllByText(
        "Added 1 of 1 game. Artwork applied to 1 of 1 game.",
      ),
    ).not.toHaveLength(0);
    expect(screen.getByText("Added")).toBeInTheDocument();
    expect(onClose).not.toHaveBeenCalled();
  });

  it("applies artwork in parallel and shows total progress", async () => {
    const user = userEvent.setup();
    const releases: Array<() => void> = [];
    let active = 0;
    let maxActive = 0;
    const createLiveShortcut = vi.fn(async () => ({
      appId: 42,
      verified: true,
      shortcut: null,
      warnings: [],
    }));
    const applyLiveArtwork = vi.fn(
      async (_candidateId: string, appId: number) => {
        active += 1;
        maxActive = Math.max(maxActive, active);
        await new Promise<void>((resolve) => releases.push(resolve));
        active -= 1;
        return {
          appId,
          applied: ["Portrait"],
          failed: [],
          verified: true,
          warnings: [],
        };
      },
    );

    render(
      <ImportReviewDialog
        api={createTestApi({ createLiveShortcut, applyLiveArtwork })}
        candidates={[aster, lanternfall]}
        artworkByCandidateId={artworkMap([
          [aster.id, mockOfficialArtwork(aster.id, aster.title)],
          [lanternfall.id, mockOfficialArtwork(lanternfall.id, lanternfall.title)],
        ])}
        onImported={vi.fn()}
        onClose={vi.fn()}
      />,
    );

    const add = await screen.findByRole("button", {
      name: "Add 2 games to Steam",
    });
    await waitFor(() => expect(add).toBeEnabled());
    await user.click(add);

    const progress = await screen.findByRole("progressbar", {
      name: "Import progress",
    });
    expect(progress).toHaveAttribute("aria-valuetext", "0 of 2 games finished");
    await waitFor(() => expect(releases).toHaveLength(2));
    expect(maxActive).toBe(2);

    for (const release of releases.splice(0)) {
      release();
    }

    expect(
      await screen.findAllByText(
        "Added 2 of 2 games. Artwork applied to 2 of 2 games.",
      ),
    ).not.toHaveLength(0);
  });

  it("shows repeated artwork warnings once", async () => {
    const user = userEvent.setup();
    const warning =
      "Steam may need a library refresh or restart to show the new icon.";
    let nextAppId = 40;
    const createLiveShortcut = vi.fn(async () => ({
      appId: nextAppId++,
      verified: true,
      shortcut: null,
      warnings: [],
    }));
    const applyLiveArtwork = vi.fn(
      async (_candidateId: string, appId: number) => ({
        appId,
        applied: ["Portrait"],
        failed: [],
        verified: true,
        warnings: [warning],
      }),
    );

    render(
      <ImportReviewDialog
        api={createTestApi({ createLiveShortcut, applyLiveArtwork })}
        candidates={[aster, lanternfall]}
        artworkByCandidateId={artworkMap([
          [aster.id, mockOfficialArtwork(aster.id, aster.title)],
          [lanternfall.id, mockOfficialArtwork(lanternfall.id, lanternfall.title)],
        ])}
        onImported={vi.fn()}
        onClose={vi.fn()}
      />,
    );

    const add = await screen.findByRole("button", {
      name: "Add 2 games to Steam",
    });
    await waitFor(() => expect(add).toBeEnabled());
    await user.click(add);

    expect(
      await screen.findByText(
        "Added 2 of 2 games. Artwork applied to 2 of 2 games. 2 with warnings.",
      ),
    ).toBeInTheDocument();
    expect(screen.getAllByText(warning)).toHaveLength(1);
    expect(screen.getAllByText("Added with warnings")).toHaveLength(2);
  });

  it("updates saved artwork on an existing executable match without adding a shortcut", async () => {
    const user = userEvent.setup();
    const onImported = vi.fn();
    const duplicate = liveShortcutFor(aster);
    const createLiveShortcut = vi.fn();
    const applyLiveArtwork = vi.fn(
      async (_candidateId: string, appId: number) => ({
        appId,
        applied: ["Portrait", "Wide", "Hero", "Logo", "Icon"],
        failed: [],
        verified: true,
        warnings: [],
      }),
    );

    render(
      <ImportReviewDialog
        api={createTestApi({
          listLiveShortcuts: async () => ({
            endpoint: "http://127.0.0.1:8080",
            targetTitle: "Steam",
            shortcuts: [duplicate],
            warnings: [],
          }),
          createLiveShortcut,
          applyLiveArtwork,
        })}
        candidates={[aster]}
        artworkByCandidateId={artworkMap([
          [aster.id, mockOfficialArtwork(aster.id, aster.title)],
        ])}
        onImported={onImported}
        onClose={() => {}}
      />,
    );

    const update = await screen.findByRole("button", {
      name: "Update artwork for 1 game",
    });
    await waitFor(() => expect(update).toBeEnabled());
    await user.click(update);

    await waitFor(() =>
      expect(applyLiveArtwork).toHaveBeenCalledWith("candidate-aster", 7, true),
    );
    expect(createLiveShortcut).not.toHaveBeenCalled();
    expect(onImported).not.toHaveBeenCalled();
    expect(
      await screen.findAllByText("Updated artwork for 1 of 1 game."),
    ).not.toHaveLength(0);
    expect(screen.getByText("Artwork updated")).toBeInTheDocument();
  });

  it("updates the existing shortcut name and artwork without adding a duplicate", async () => {
    const user = userEvent.setup();
    const renamed = { ...aster, title: "Aster Prime" };
    const duplicate = liveShortcutFor(aster);
    const createLiveShortcut = vi.fn();
    const closeSteam = vi.fn();
    const updateLiveShortcut = vi.fn(async () => ({
      appId: 7,
      verified: true,
      shortcut: liveShortcutFor(renamed),
      warnings: [],
    }));
    const applyLiveArtwork = vi.fn(
      async (_candidateId: string, appId: number) => ({
        appId,
        applied: ["Portrait", "Wide", "Hero", "Logo", "Icon"],
        failed: [],
        verified: true,
        warnings: [],
      }),
    );
    const onImported = vi.fn();

    render(
      <ImportReviewDialog
        api={createTestApi({
          listLiveShortcuts: async () => ({
            endpoint: "http://127.0.0.1:8080",
            targetTitle: "Steam",
            shortcuts: [duplicate],
            warnings: [],
          }),
          createLiveShortcut,
          closeSteam,
          updateLiveShortcut,
          applyLiveArtwork,
        })}
        candidates={[renamed]}
        artworkByCandidateId={artworkMap([
          [renamed.id, mockOfficialArtwork(renamed.id, renamed.title)],
        ])}
        onImported={onImported}
        onClose={() => {}}
      />,
    );

    expect(await screen.findByText("Ready to update")).toBeVisible();
    const update = screen.getByRole("button", {
      name: "Update 1 game in Steam",
    });
    await waitFor(() => expect(update).toBeEnabled());
    await user.click(update);

    await waitFor(() =>
      expect(updateLiveShortcut).toHaveBeenCalledWith(
        {
          appId: 7,
          expectedName: "Aster",
          name: "Aster Prime",
          executable: renamed.executable,
          startDir: renamed.workingDirectory,
          launchOptions: "",
          compatibilityTool: "",
        },
        true,
      ),
    );
    expect(applyLiveArtwork).toHaveBeenCalledWith("candidate-aster", 7, true);
    expect(createLiveShortcut).not.toHaveBeenCalled();
    expect(closeSteam).not.toHaveBeenCalled();
    expect(onImported).not.toHaveBeenCalled();
    expect(
      await screen.findAllByText(
        "Updated 1 of 1 game. Artwork applied to 1 of 1 game.",
      ),
    ).not.toHaveLength(0);
    expect(screen.getByText("Updated")).toBeInTheDocument();
  });

  it("keeps a created shortcut when artwork fails and reports a warning", async () => {
    const user = userEvent.setup();
    const createLiveShortcut = vi.fn(async () => ({
      appId: 43,
      verified: true,
      shortcut: null,
      warnings: [],
    }));
    const applyLiveArtwork = vi.fn(async () => {
      throw new Error("Artwork service unavailable.");
    });

    render(
      <ImportReviewDialog
        api={createTestApi({ createLiveShortcut, applyLiveArtwork })}
        candidates={[lanternfall]}
        artworkByCandidateId={artworkMap([
          [lanternfall.id, mockOfficialArtwork(lanternfall.id, lanternfall.title)],
        ])}
        onImported={() => {}}
        onClose={() => {}}
      />,
    );

    const add = await screen.findByRole("button", {
      name: "Add 1 game to Steam",
    });
    await waitFor(() => expect(add).toBeEnabled());
    await user.click(add);

    expect(
      await screen.findByText("Artwork service unavailable."),
    ).toBeInTheDocument();
    expect(screen.getByText("Added with warnings")).toBeInTheDocument();
    expect(
      screen.getAllByText(/Artwork applied to 0 of 1 game/),
    ).not.toHaveLength(0);
  });

  it("retries a failed shortcut without duplicating successful reads", async () => {
    const user = userEvent.setup();
    const createLiveShortcut = vi
      .fn()
      .mockRejectedValueOnce(new Error("Steam did not answer."))
      .mockResolvedValue({
        appId: 44,
        verified: true,
        shortcut: null,
        warnings: [],
      });
    const onImported = vi.fn();

    render(
      <ImportReviewDialog
        api={createTestApi({ createLiveShortcut })}
        candidates={[lanternfall]}
        artworkByCandidateId={new Map()}
        onImported={onImported}
        onClose={() => {}}
      />,
    );

    const add = await screen.findByRole("button", {
      name: "Add 1 game to Steam",
    });
    await waitFor(() => expect(add).toBeEnabled());
    await user.click(add);

    expect(await screen.findByText("Steam did not answer.")).toBeInTheDocument();
    expect(screen.getByText("Not added")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Retry failed" }));

    await waitFor(() => expect(createLiveShortcut).toHaveBeenCalledTimes(2));
    expect(onImported).toHaveBeenLastCalledWith(
      new Set(["candidate-lanternfall"]),
    );
    expect(
      await screen.findAllByText("Added 1 of 1 game."),
    ).not.toHaveLength(0);
  });

  it("closes Steam for offline import and reopens it afterwards", async () => {
    const user = userEvent.setup();
    const base = createTestApi();
    const live = await base.getSteamLiveStatus();
    let running = true;
    const closeSteam = vi.fn(async () => {
      running = false;
      return { wasRunning: true };
    });
    const launchSteam = vi.fn(async () => {});
    const planOfflineImport = vi.fn(async (drafts: ShortcutDraft[]) =>
      offlinePlan(drafts),
    );
    const applyOfflineImport = vi.fn(
      async (plan: OfflineImportPlan) => ({
        backupId: "backup-1",
        targetPath: plan.targetPath,
        added: plan.shortcuts,
        updated: plan.updates,
        skipped: plan.skipped,
        warnings: [],
        artwork: [],
      }),
    );

    render(
      <ImportReviewDialog
        api={createTestApi({
          getSteamLiveStatus: async () =>
            running
              ? {
                  ...live,
                  mode: "runningDisconnected",
                  steamRunning: true,
                  capabilities: null,
                  endpoint: null,
                  targetTitle: null,
                  message: "Steam is running.",
                }
              : offlineStatus,
          closeSteam,
          launchSteam,
          planOfflineImport,
          applyOfflineImport,
        })}
        candidates={[lanternfall]}
        artworkByCandidateId={new Map()}
        onImported={() => {}}
        onClose={() => {}}
      />,
    );

    await user.click(
      await screen.findByRole("button", { name: "Close Steam and import" }),
    );

    await waitFor(() => expect(closeSteam).toHaveBeenCalledWith(true));
    await waitFor(() => expect(applyOfflineImport).toHaveBeenCalled());
    await waitFor(() => expect(launchSteam).toHaveBeenCalledWith(true));
  });

  it("starts the close-and-import flow when live APIs are unavailable", async () => {
    const user = userEvent.setup();
    const base = createTestApi();
    const live = await base.getSteamLiveStatus();
    const closeSteam = vi.fn(async () => ({ wasRunning: true }));

    render(
      <ImportReviewDialog
        api={createTestApi({
          getSteamLiveStatus: async () => ({
            ...live,
            mode: "runningDisconnected",
            steamRunning: true,
            capabilities: null,
            endpoint: null,
            targetTitle: null,
            message: "Steam is running.",
          }),
          closeSteam,
        })}
        candidates={[lanternfall]}
        artworkByCandidateId={new Map()}
        onImported={() => {}}
        onClose={() => {}}
      />,
    );

    expect(await screen.findByText("Steam is running")).toBeInTheDocument();
    await user.click(
      screen.getByRole("button", { name: "Close Steam and import" }),
    );

    await waitFor(() => expect(closeSteam).toHaveBeenCalledWith(true));
  });
});
