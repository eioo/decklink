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

    const backups = await api.listImportBackups();
    expect(backups).toHaveLength(1);
    expect(backups[0]?.status).toBe("committed");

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
