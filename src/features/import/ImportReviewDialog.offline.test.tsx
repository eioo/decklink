import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { createTestApi } from "../../test/api";
import type { OfflineImportPlan, ShortcutDraft } from "../../types/steam";
import { ImportReviewDialog } from "./ImportReviewDialog";
import {
  lanternfall,
  aster,
  offlinePlan,
  offlineStatus,
} from "./importReviewTestSupport";

describe("ImportReviewDialog offline import", () => {
  it("updates an existing shortcut while Steam is closed", async () => {
    const user = userEvent.setup();
    const base = createTestApi();
    await base.createLiveShortcut(
      {
        name: aster.title,
        executable: aster.executable,
        startDir: aster.workingDirectory,
        launchOptions: aster.launchOptions,
        compatibilityTool: "",
        candidateId: aster.id,
      },
      true,
    );
    const api = {
      ...base,
      getSteamLiveStatus: async () => offlineStatus,
    };
    const renamed = {
      ...aster,
      status: "in-steam" as const,
      title: "Aster Renamed",
    };

    render(
      <ImportReviewDialog
        api={api}
        candidates={[renamed]}
        artworkByCandidateId={new Map()}
        onImported={vi.fn()}
        onClose={vi.fn()}
      />,
    );

    expect(
      await screen.findByRole("dialog", { name: "Review update" }),
    ).toBeInTheDocument();
    expect(await screen.findByText("Offline update")).toBeInTheDocument();
    expect(await screen.findByText("Ready to update")).toBeVisible();
    const update = screen.getByRole("button", {
      name: "Update 1 game in Steam",
    });
    await waitFor(() => expect(update).toBeEnabled());
    await user.click(update);

    expect(
      await screen.findByText("Updated 1 of 1 game."),
    ).toBeInTheDocument();
    expect(screen.getByText("Updated")).toBeInTheDocument();
    const live = await base.listLiveShortcuts();
    expect(live.shortcuts[0]?.appName).toBe("Aster Renamed");
  });

  it("renames an existing shortcut after closing Steam from the review", async () => {
    const user = userEvent.setup();
    const base = createTestApi();
    await base.createLiveShortcut(
      {
        name: aster.title,
        executable: aster.executable,
        startDir: aster.workingDirectory,
        launchOptions: aster.launchOptions,
        compatibilityTool: "",
        candidateId: aster.id,
      },
      true,
    );
    const live = await base.getSteamLiveStatus();
    let running = true;
    const closeSteam = vi.fn(async () => {
      running = false;
      return { wasRunning: true };
    });
    const launchSteam = vi.fn(async () => {});
    const api = {
      ...base,
      getSteamLiveStatus: async () =>
        running
          ? {
              ...live,
              mode: "runningDisconnected" as const,
              steamRunning: true,
              capabilities: null,
              endpoint: null,
              targetTitle: null,
              message: "Steam is running.",
            }
          : offlineStatus,
      closeSteam,
      launchSteam,
    };
    const renamed = {
      ...aster,
      status: "in-steam" as const,
      title: "Aster Renamed",
    };

    render(
      <ImportReviewDialog
        api={api}
        candidates={[renamed]}
        artworkByCandidateId={new Map()}
        onImported={vi.fn()}
        onClose={vi.fn()}
      />,
    );

    await user.click(
      await screen.findByRole("button", { name: "Close Steam and update" }),
    );

    expect(
      await screen.findByText("Updated 1 of 1 game."),
    ).toBeInTheDocument();
    expect(closeSteam).toHaveBeenCalledWith(true);
    await waitFor(() => expect(launchSteam).toHaveBeenCalledWith(true));
    expect(screen.getByRole("button", { name: "Done" })).toBeEnabled();
    const shortcuts = await base.listLiveShortcuts();
    expect(shortcuts.shortcuts[0]?.appName).toBe("Aster Renamed");
  });

  it("finishes the close-and-import flow when there is nothing new", async () => {
    const user = userEvent.setup();
    const base = createTestApi();
    const live = await base.getSteamLiveStatus();
    let running = true;
    const closeSteam = vi.fn(async () => {
      running = false;
      return { wasRunning: true };
    });
    const launchSteam = vi.fn(async () => {});
    const planOfflineImport = vi.fn(async () => offlinePlan([]));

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
        })}
        candidates={[aster]}
        artworkByCandidateId={new Map()}
        onImported={vi.fn()}
        onClose={vi.fn()}
      />,
    );

    await user.click(
      await screen.findByRole("button", { name: "Close Steam and import" }),
    );

    expect(await screen.findByText("Nothing new to add.")).toBeVisible();
    expect(screen.getByRole("button", { name: "Done" })).toBeEnabled();
    expect(screen.getByRole("button", { name: "Close" })).toBeEnabled();
    await waitFor(() => expect(launchSteam).toHaveBeenCalledWith(true));
  });

  it("plans and applies an offline import while Steam is closed", async () => {
    const user = userEvent.setup();
    const onImported = vi.fn();
    const planOfflineImport = vi.fn(
      async (drafts: ShortcutDraft[]) => offlinePlan(drafts),
    );
    const applyOfflineImport = vi.fn(async (plan: OfflineImportPlan) => ({
      backupId: "backup-1",
      targetPath: plan.targetPath,
      added: plan.shortcuts,
      updated: plan.updates,
      skipped: plan.skipped,
      warnings: [],
      artwork: [],
    }));

    render(
      <ImportReviewDialog
        api={createTestApi({
          getSteamLiveStatus: async () => offlineStatus,
          planOfflineImport,
          applyOfflineImport,
        })}
        candidates={[aster, lanternfall]}
        artworkByCandidateId={new Map()}
        onImported={onImported}
        onClose={vi.fn()}
      />,
    );

    expect(await screen.findByText("Offline import")).toBeInTheDocument();
    const add = screen.getByRole("button", {
      name: "Add 2 games to Steam",
    });
    await waitFor(() => expect(add).toBeEnabled());
    await user.click(add);

    await waitFor(() =>
      expect(applyOfflineImport).toHaveBeenCalledWith(
        expect.objectContaining({
          targetPath:
            "/home/deck/.local/share/Steam/userdata/1/config/shortcuts.vdf",
        }),
        true,
      ),
    );
    expect(onImported).toHaveBeenCalledWith(
      new Set(["candidate-aster", "candidate-lanternfall"]),
    );
    expect(await screen.findByText("Added 2 of 2 games.")).toBeInTheDocument();
    expect(screen.getAllByText("Added")).toHaveLength(2);
  });

  it("shows offline duplicate status and only plans new games", async () => {
    const user = userEvent.setup();
    const planOfflineImport = vi.fn(
      async (drafts: ShortcutDraft[]) =>
        offlinePlan(drafts.filter((draft) => draft.name !== "Aster"), [
          {
            name: "Aster",
            executable: aster.executable,
            reason: "already_in_steam",
          },
        ]),
    );

    render(
      <ImportReviewDialog
        api={createTestApi({
          getSteamLiveStatus: async () => offlineStatus,
          planOfflineImport,
        })}
        candidates={[aster, lanternfall]}
        artworkByCandidateId={new Map()}
        onImported={vi.fn()}
        onClose={vi.fn()}
      />,
    );

    expect(await screen.findByText("Already in Steam")).toBeInTheDocument();
    const add = screen.getByRole("button", {
      name: "Add 1 game to Steam",
    });
    await waitFor(() => expect(add).toBeEnabled());
    await user.click(add);

    await waitFor(() =>
      expect(planOfflineImport).toHaveBeenLastCalledWith([
        {
          name: "Lanternfall",
          executable: lanternfall.executable,
          startDir: lanternfall.workingDirectory,
          launchOptions: "",
          compatibilityTool: "",
          candidateId: lanternfall.id,
        },
      ]),
    );
  });
});
