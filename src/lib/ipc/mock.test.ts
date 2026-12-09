import { describe, expect, it } from "vitest";
import { createMockApi } from "./mock";

describe("mock IPC", () => {
  it("provides a preview library covering every status", async () => {
    const library = await createMockApi().listLibrary();
    const statuses = new Set(
      library.candidates.map((candidate) => candidate.status),
    );

    expect(library.candidates).toHaveLength(9);
    expect(statuses).toEqual(
      new Set(["discovered", "in-steam", "conflict", "unavailable"]),
    );
    expect(library.warnings.length).toBeGreaterThan(0);
  });

  it("reports Steam writes as disabled", async () => {
    const info = await createMockApi().getAppInfo();

    expect(info.steamWritesEnabled).toBe(false);
    expect(info.name).toBe("DeckLink");
  });

  it("provides a preview Steam inventory", async () => {
    const overview = await createMockApi().listSteamTargets();

    expect(overview.installations).toHaveLength(1);
    expect(overview.installations[0]?.accounts[0]?.label).toBe(
      "Preview Player",
    );
    expect(overview.warnings.length).toBeGreaterThan(0);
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
