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
