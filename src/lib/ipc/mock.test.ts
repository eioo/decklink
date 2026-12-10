import { describe, expect, it } from "vitest";
import { createMockApi } from "./mock";

describe("mock IPC", () => {
  it("provides a preview library covering every status", async () => {
    const library = await createMockApi().listLibrary();
    const statuses = new Set(
      library.candidates.map((candidate) => candidate.status),
    );

    expect(library.candidates).toHaveLength(10);
    expect(statuses).toEqual(
      new Set(["discovered", "in-steam", "conflict", "unavailable"]),
    );
    expect(library.warnings.length).toBeGreaterThan(0);
  });

  it("reports live Steam writes and a ready preview client", async () => {
    const api = createMockApi();
    const info = await api.getAppInfo();
    const status = await api.getSteamLiveStatus();

    expect(info.steamWritesEnabled).toBe(true);
    expect(info.name).toBe("DeckLink");
    expect(status.mode).toBe("live");
    expect(status.capabilities?.addShortcut).toBe(true);
  });

  it("provides a preview Steam inventory", async () => {
    const overview = await createMockApi().listSteamTargets();

    expect(overview.installations).toHaveLength(1);
    expect(overview.installations[0]?.accounts[0]?.label).toBe(
      "Preview Player",
    );
    expect(overview.warnings.length).toBeGreaterThan(0);
  });

  it("applies preview official artwork without an API key", async () => {
    const api = createMockApi();
    const outcome = await api.applyOfficialArtwork("candidate-aster", "Aster");
    expect(outcome.kind).toBe("applied");
    if (outcome.kind !== "applied") {
      return;
    }
    const aster = outcome.artworks.find(
      (value) => value.candidateId === "candidate-aster",
    );

    expect(aster?.provider).toBe("steam-store");
    expect(aster?.choices).toHaveLength(5);
    expect(aster?.choices.map((choice) => choice.category)).toEqual([
      "portrait",
      "landscape",
      "hero",
      "logo",
      "icon",
    ]);
  });

  it("defaults to Steam artwork and persists a preview source change", async () => {
    const api = createMockApi();
    expect(await api.getArtworkPreferences()).toEqual({
      officialSource: "steam",
    });

    expect(await api.setOfficialArtworkSource("steamgriddb")).toEqual({
      officialSource: "steamgriddb",
    });
    expect(await api.getArtworkPreferences()).toEqual({
      officialSource: "steamgriddb",
    });
  });

  it("requires explicit confirmation for protected preview writes", async () => {
    const api = createMockApi();
    const draft = {
      name: "Confirmation Test",
      executable: "/home/deck/Games/Confirmation Test/game",
      startDir: "/home/deck/Games/Confirmation Test",
      launchOptions: "",
      compatibilityTool: "",
    };

    await expect(api.createLiveShortcut(draft, false)).rejects.toMatchObject({
      code: "steam_shortcut_confirmation",
    });
    await expect(
      api.applyLiveArtwork("candidate-aster", 7, false),
    ).rejects.toMatchObject({
      code: "steam_artwork_confirmation",
    });

    const created = await api.createLiveShortcut(draft, true);
    expect(created.verified).toBe(true);
    expect(created.shortcut?.executable).toBe(draft.executable);

    await api.applyOfficialArtwork("candidate-aster", "Aster");
    const artwork = await api.applyLiveArtwork("candidate-aster", 7, true);
    expect(artwork.verified).toBe(true);
    expect(artwork.applied.length).toBeGreaterThan(0);
  });

  it("updates a preview live shortcut with name confirmation", async () => {
    const api = createMockApi();
    const created = await api.createLiveShortcut(
      {
        name: "Preview Rename",
        executable: "/home/deck/Games/Preview Rename/game",
        startDir: "/home/deck/Games/Preview Rename",
        launchOptions: "",
        compatibilityTool: "",
      },
      true,
    );

    const updated = await api.updateLiveShortcut(
      {
        appId: created.appId,
        expectedName: "Preview Rename",
        name: "Preview Renamed",
        executable: "/home/deck/Games/Preview Rename/game",
        startDir: "/home/deck/Games/Preview Rename",
        launchOptions: "--renamed",
        compatibilityTool: "",
      },
      true,
    );
    expect(updated.verified).toBe(true);
    expect(updated.shortcut?.appName).toBe("Preview Renamed");
    expect(updated.shortcut?.launchOptions).toBe("--renamed");

    const listing = await api.listLiveShortcuts();
    expect(listing.shortcuts[0]?.appName).toBe("Preview Renamed");
  });

  it("plans, applies and restores a preview offline import", async () => {
    const api = createMockApi();
    const plan = await api.planOfflineImport([
      {
        name: "Preview Offline Game",
        executable: "/home/deck/Games/Preview Offline/game",
        startDir: "/home/deck/Games/Preview Offline",
        launchOptions: "",
        compatibilityTool: "",
      },
    ]);

    expect(plan.shortcuts).toHaveLength(1);
    const outcome = await api.applyOfflineImport(plan, true);
    expect(outcome.added).toHaveLength(1);
    expect(outcome.backupId).not.toBeNull();

    const listing = await api.listImportBackups();
    expect(listing.backups).toHaveLength(1);
    expect(listing.backups[0]?.status).toBe("committed");
    expect(listing.unreadable).toEqual([]);

    const restored = await api.restoreImportBackup(
      outcome.backupId ?? "",
      true,
    );
    expect(restored.status).toBe("restored");
  });

  it("lists preview compatibility tools", async () => {
    const tools = await createMockApi().listCompatibilityTools();

    expect(tools.some((tool) => tool.id === "proton_9")).toBe(true);
    expect(tools.some((tool) => tool.label === "Proton 9.0")).toBe(true);
  });

  it("reports app-id collisions and plan duplicates instead of dropping them", async () => {
    const api = createMockApi();
    const created = await api.createLiveShortcut(
      {
        name: "Existing Game",
        executable: "/home/deck/Games/Existing/game",
        startDir: "/home/deck/Games/Existing",
        launchOptions: "",
        compatibilityTool: "",
      },
      true,
    );

    const plan = await api.planOfflineImport([
      {
        name: "Plan Duplicate",
        executable: "/home/deck/Games/Plan/game",
        startDir: "/home/deck/Games/Plan",
        launchOptions: "",
        compatibilityTool: "",
      },
      {
        name: "Plan Duplicate Again",
        executable: "/home/deck/Games/Plan/game",
        startDir: "/home/deck/Games/Plan",
        launchOptions: "",
        compatibilityTool: "",
      },
    ]);
    expect(plan.shortcuts).toHaveLength(1);
    expect(plan.skipped.map((value) => value.reason)).toEqual([
      "duplicate_in_plan",
    ]);

    const outcome = await api.applyOfflineImport(
      {
        targetPath: plan.targetPath,
        expectedFingerprint: plan.expectedFingerprint,
        shortcuts: [
          {
            name: "App Id Collision",
            executable: "/home/deck/Games/Collision/game",
            startDir: "/home/deck/Games/Collision",
            launchOptions: "",
            storedExecutable: '"/home/deck/Games/Collision/game"',
            appId: created.appId,
          },
          {
            name: "First Planned",
            executable: "/home/deck/Games/First/game",
            startDir: "/home/deck/Games/First",
            launchOptions: "",
            storedExecutable: '"/home/deck/Games/First/game"',
            appId: 900,
          },
          {
            name: "Same Executable",
            executable: "/home/deck/Games/First/game",
            startDir: "/home/deck/Games/First",
            launchOptions: "",
            storedExecutable: '"/home/deck/Games/First/game"',
            appId: 901,
          },
        ],
        updates: [],
        skipped: [],
        warnings: [],
      },
      true,
    );

    expect(outcome.added).toHaveLength(1);
    expect(outcome.skipped.map((value) => value.reason)).toEqual([
      "app_id_collision",
      "duplicate_in_plan",
    ]);
  });

  it("uses a confirmed Steam match when applying official artwork", async () => {
    const api = createMockApi();
    const before = await api.applyOfficialArtwork("candidate-aster", "Aster");
    expect(before.kind).toBe("applied");
    if (before.kind === "applied") {
      expect(
        before.artworks.find((value) => value.candidateId === "candidate-aster")
          ?.game.id,
      ).not.toBe(1145360);
    }

    await api.steamConfirmMatch("candidate-aster", 1145360);
    const after = await api.applyOfficialArtwork("candidate-aster", "Aster");
    expect(after.kind).toBe("applied");
    if (after.kind === "applied") {
      expect(
        after.artworks.find((value) => value.candidateId === "candidate-aster")
          ?.game.id,
      ).toBe(1145360);
    }
  });

  it("applies alternative and ignored target decisions to installations", async () => {
    const api = createMockApi();
    const preferredTarget = {
      id: "candidate-aster",
      executable: "/home/deck/Games/Aster/Aster.exe",
      workingDirectory: "/home/deck/Games/Aster",
      kind: "windows-pe" as const,
      title: "Aster",
    };
    const base = {
      id: "aster",
      title: "Aster",
      preferredTarget,
      appId: null,
      sgdbGameId: null,
      sgdbName: null,
      confirmed: true,
    };

    const alternative = await api.updateInstallation({
      ...base,
      alternativeTargetIds: ["candidate-aster-alt"],
      ignoredTargetIds: [],
    });
    const alternativeInstallation = alternative.installations.find(
      (value) => value.id === "aster",
    );
    expect(alternativeInstallation?.targets).toEqual(
      expect.arrayContaining(["candidate-aster", "candidate-aster-alt"]),
    );
    expect(
      alternative.candidates.find(
        (value) => value.id === "candidate-aster-alt",
      ),
    ).toMatchObject({ ignored: false, auxiliary: false, recommended: false });
    expect(
      alternative.candidates.find((value) => value.id === "candidate-aster"),
    ).toMatchObject({ ignored: false, recommended: true });

    const ignored = await api.updateInstallation({
      ...base,
      alternativeTargetIds: [],
      ignoredTargetIds: ["candidate-aster", "candidate-aster-alt"],
    });
    expect(
      ignored.candidates.find((value) => value.id === "candidate-aster"),
    ).toMatchObject({ ignored: false, auxiliary: false, recommended: true });
    expect(
      ignored.candidates.find((value) => value.id === "candidate-aster-alt"),
    ).toMatchObject({ ignored: true, auxiliary: true, recommended: false });
  });

  it("derives installation membership and recommendation from candidates", async () => {
    const api = createMockApi();
    const library = await api.updateInstallation({
      id: "aster",
      title: "Aster",
      preferredTarget: {
        id: "candidate-aster-alt",
        executable: "/home/deck/Games/Aster/AsterAlt.exe",
        workingDirectory: "/home/deck/Games/Aster",
        kind: "windows-pe",
        title: "Aster Alt",
      },
      alternativeTargetIds: [],
      ignoredTargetIds: [],
      appId: null,
      sgdbGameId: null,
      sgdbName: null,
      confirmed: true,
    });

    const installation = library.installations.find(
      (value) => value.id === "aster",
    );
    const targets = library.candidates.filter(
      (candidate) => candidate.installationId === "aster",
    );

    expect(installation?.targets).toEqual(targets.map((value) => value.id));
    expect(installation?.recommendedTarget).toBe("candidate-aster-alt");
    expect(
      targets
        .filter((candidate) => candidate.recommended)
        .map((candidate) => candidate.id),
    ).toEqual(["candidate-aster-alt"]);
    expect(
      targets.find((candidate) => candidate.id === "candidate-aster"),
    ).toMatchObject({ recommended: false });
  });

  it("adds, edits and removes a manual executable in the preview", async () => {
    const api = createMockApi();
    const path = "/home/deck/Games/Manual/Manual.exe";
    const added = await api.addManualExecutable(path);
    const manual = added.candidates.find((candidate) => candidate.id === path);

    expect(manual?.manual).toBe(true);
    expect(manual?.title).toBe("Manual");

    const edited = await api.updateCandidate({
      id: path,
      title: "Manual Prime",
      executable: path,
      workingDirectory: "/home/deck/Games/Manual",
      launchOptions: "-windowed",
      compatibilityTool: "proton_9",
    });
    expect(
      edited.candidates.find((candidate) => candidate.id === path),
    ).toMatchObject({
      title: "Manual Prime",
      launchOptions: "-windowed",
    });

    const removed = await api.removeManualCandidate(path);
    expect(
      removed.candidates.some((candidate) => candidate.id === path),
    ).toBe(false);
  });
});
