import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { mockOfficialArtwork } from "../../lib/ipc/mockArtwork";
import { mockLibrary } from "../../lib/ipc/mockLibrary";
import { createTestApi } from "../../test/api";
import type { CandidateArtwork } from "../../types/artwork";
import type { Candidate } from "../../types/library";
import type {
  LiveShortcut,
  OfflineImportPlan,
  OfflineShortcutDraft,
  SteamLiveStatus,
} from "../../types/steam";
import { ImportReviewDialog } from "./ImportReviewDialog";

function candidate(id: string): Candidate {
  const value = mockLibrary.candidates.find((item) => item.id === id);
  if (!value) {
    throw new Error(`Missing fixture candidate ${id}`);
  }
  return value;
}

const aster = candidate("candidate-aster");
const lanternfall = candidate("candidate-lanternfall");

function artworkMap(
  entries: Array<[string, CandidateArtwork]>,
): ReadonlyMap<string, CandidateArtwork> {
  return new Map(entries);
}

const offlineStatus: SteamLiveStatus = {
  mode: "offline",
  steamRunning: false,
  debuggingEnabled: false,
  endpoint: null,
  targetTitle: null,
  capabilities: null,
  warnings: [],
  message: "Steam is not running.",
};

function offlinePlan(
  drafts: OfflineShortcutDraft[],
  skipped: OfflineImportPlan["skipped"] = [],
): OfflineImportPlan {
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
    skipped,
    warnings: [],
  };
}

describe("ImportReviewDialog", () => {
  it("shows saved artwork, duplicates and only imports ready games", async () => {
    const user = userEvent.setup();
    const onImported = vi.fn();
    const onClose = vi.fn();
    const duplicate: LiveShortcut = {
      appId: 7,
      appName: "Aster",
      executable: aster.executable,
      storedExecutable: `"${aster.executable}"`,
      startDir: aster.workingDirectory,
      launchOptions: "",
      shortcutPath: "",
    };
    const createLiveShortcut = vi.fn(async () => ({
      appId: 42,
      verified: true,
      shortcut: null,
      warnings: [],
    }));
    const applyLiveArtwork = vi.fn(async (_candidateId: string, appId: number) => ({
      appId,
      applied: ["Portrait", "Wide", "Hero", "Logo", "Icon"],
      failed: [],
      verified: true,
      warnings: [],
    }));

    render(
      <ImportReviewDialog
        api={createTestApi({
          listLiveShortcuts: async () => ({
            endpoint: "http://127.0.0.1:8080",
            targetTitle: "SharedJSContext",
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

  it("plans and applies an offline import while Steam is closed", async () => {
    const user = userEvent.setup();
    const onImported = vi.fn();
    const planOfflineImport = vi.fn(
      async (drafts: OfflineShortcutDraft[]) => offlinePlan(drafts),
    );
    const applyOfflineImport = vi.fn(async (plan: OfflineImportPlan) => ({
      backupId: "backup-1",
      targetPath: plan.targetPath,
      added: plan.shortcuts,
      skipped: plan.skipped,
      warnings: [],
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
      async (drafts: OfflineShortcutDraft[]) =>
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
        },
      ]),
    );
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
    const duplicate: LiveShortcut = {
      appId: 7,
      appName: "Aster",
      executable: aster.executable,
      storedExecutable: `"${aster.executable}"`,
      startDir: aster.workingDirectory,
      launchOptions: "",
      shortcutPath: "",
    };
    const createLiveShortcut = vi.fn();
    const applyLiveArtwork = vi.fn(async (_candidateId: string, appId: number) => ({
      appId,
      applied: ["Portrait", "Wide", "Hero", "Logo", "Icon"],
      failed: [],
      verified: true,
      warnings: [],
    }));

    render(
      <ImportReviewDialog
        api={createTestApi({
          listLiveShortcuts: async () => ({
            endpoint: "http://127.0.0.1:8080",
            targetTitle: "SharedJSContext",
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

  it("disables adding when Steam is running without live APIs", async () => {
    const base = createTestApi();
    const live = await base.getSteamLiveStatus();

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
            message: "Steam is running without debugging.",
          }),
        })}
        candidates={[lanternfall]}
        artworkByCandidateId={new Map()}
        onImported={() => {}}
        onClose={() => {}}
      />,
    );

    expect(
      await screen.findByText("Steam import is not available"),
    ).toBeInTheDocument();
    expect(
      screen.getByText("Steam is running without debugging."),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Add 1 game to Steam" }),
    ).toBeDisabled();
  });
});
