import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ComponentProps } from "react";
import { describe, expect, it, vi } from "vitest";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { mockOfficialArtwork } from "../../lib/ipc/mockArtwork";
import { mockLibrary } from "../../lib/ipc/mockLibrary";
import { createTestApi } from "../../test/api";
import type { CandidateArtwork } from "../../types/artwork";
import type { ScanRoot } from "../../types/discovery";
import type { Candidate, CandidateEdit, LibrarySnapshot } from "../../types/library";
import type { LiveShortcutList } from "../../types/steam";
import { useScanRoots } from "../discovery/useScanRoots";
import { LibraryScreen as LibraryScreenView } from "./LibraryScreen";

type TestLibraryScreenProps = Omit<
  ComponentProps<typeof LibraryScreenView>,
  "scanRoots"
>;

function LibraryScreen(props: TestLibraryScreenProps) {
  const scanRoots = useScanRoots(props.api);
  return <LibraryScreenView {...props} scanRoots={scanRoots} />;
}

function apiWith(
  listLibrary: () => Promise<LibrarySnapshot> = async () => mockLibrary,
): DeckLinkApi {
  return createTestApi({ listLibrary });
}

describe("LibraryScreen", () => {
  it("restores In Steam status from live shortcuts after loading", async () => {
    const live = {
      endpoint: "http://127.0.0.1:8080",
      targetTitle: "SharedJSContext",
      shortcuts: [
        {
          appId: 7,
          appName: "Aster",
          executable: "/home/deck/Games/Aster/Aster.exe",
          storedExecutable: '"/home/deck/Games/Aster/Aster.exe"',
          startDir: "/home/deck/Games/Aster",
          launchOptions: "",
          shortcutPath: "",
        },
      ],
      warnings: [],
    };

    render(
      <LibraryScreen
        api={createTestApi({ listLiveShortcuts: async () => live })}
      />,
    );

    const aster = await screen.findByRole("article", { name: "Aster" });
    await waitFor(() =>
      expect(
        within(aster).getByRole("checkbox", { name: "Select Aster" }),
      ).toBeDisabled(),
    );
    expect(within(aster).getByText("In Steam")).toBeInTheDocument();
  });

  it("keeps In Steam status while a rescan refreshes live data", async () => {
    const user = userEvent.setup();
    const live: LiveShortcutList = {
      endpoint: "http://127.0.0.1:8080",
      targetTitle: "SharedJSContext",
      shortcuts: [
        {
          appId: 7,
          appName: "Aster",
          executable: "/home/deck/Games/Aster/Aster.exe",
          storedExecutable: '"/home/deck/Games/Aster/Aster.exe"',
          startDir: "/home/deck/Games/Aster",
          launchOptions: "",
          shortcutPath: "",
        },
      ],
      warnings: [],
    };
    let calls = 0;
    let resolveRefresh: ((value: LiveShortcutList) => void) | undefined;
    const listLiveShortcuts = vi.fn(() => {
      calls += 1;
      if (calls === 1) {
        return Promise.resolve(live);
      }
      return new Promise<LiveShortcutList>((resolve) => {
        resolveRefresh = resolve;
      });
    });

    render(<LibraryScreen api={createTestApi({ listLiveShortcuts })} />);

    const aster = await screen.findByRole("article", { name: "Aster" });
    await waitFor(() =>
      expect(within(aster).getByText("In Steam")).toBeInTheDocument(),
    );

    await user.click(screen.getByRole("button", { name: "Scan games" }));
    await waitFor(() => expect(listLiveShortcuts).toHaveBeenCalledTimes(2));

    const refreshed = await screen.findByRole("article", { name: "Aster" });
    expect(within(refreshed).getByText("In Steam")).toBeInTheDocument();
    expect(
      within(refreshed).getByRole("checkbox", { name: "Select Aster" }),
    ).toBeDisabled();

    resolveRefresh?.(live);
  });

  it("clears In Steam when a rescan no longer finds the shortcut", async () => {
    const user = userEvent.setup();
    const asterLive: LiveShortcutList = {
      endpoint: "http://127.0.0.1:8080",
      targetTitle: "SharedJSContext",
      shortcuts: [
        {
          appId: 7,
          appName: "Aster",
          executable: "/home/deck/Games/Aster/Aster.exe",
          storedExecutable: '"/home/deck/Games/Aster/Aster.exe"',
          startDir: "/home/deck/Games/Aster",
          launchOptions: "",
          shortcutPath: "",
        },
      ],
      warnings: [],
    };
    const otherLive: LiveShortcutList = {
      ...asterLive,
      shortcuts: [
        {
          appId: 8,
          appName: "Lanternfall",
          executable: "/home/deck/Games/Lanternfall/Lanternfall",
          storedExecutable: '"/home/deck/Games/Lanternfall/Lanternfall"',
          startDir: "/home/deck/Games/Lanternfall",
          launchOptions: "",
          shortcutPath: "",
        },
      ],
    };
    let calls = 0;
    const listLiveShortcuts = vi.fn(async () => {
      calls += 1;
      return calls === 1 ? asterLive : otherLive;
    });

    render(<LibraryScreen api={createTestApi({ listLiveShortcuts })} />);

    const aster = await screen.findByRole("article", { name: "Aster" });
    await waitFor(() =>
      expect(within(aster).getByText("In Steam")).toBeInTheDocument(),
    );

    await user.click(screen.getByRole("button", { name: "Scan games" }));
    await waitFor(() => expect(listLiveShortcuts).toHaveBeenCalledTimes(2));

    const refreshed = await screen.findByRole("article", { name: "Aster" });
    await waitFor(() =>
      expect(
        within(refreshed).getByRole("checkbox", { name: "Select Aster" }),
      ).toBeEnabled(),
    );
    expect(within(refreshed).getByText("New")).toBeInTheDocument();
  });

  it("shows existing shortcut matches in the discovery report", async () => {
    const user = userEvent.setup();
    const library: LibrarySnapshot = {
      ...mockLibrary,
      candidates: mockLibrary.candidates.map((candidate) =>
        candidate.id === "candidate-aster"
          ? { ...candidate, status: "in-steam" }
          : candidate,
      ),
      shortcutMatches: [
        {
          candidateId: "candidate-aster",
          kind: "executable",
          appId: 7,
          appName: "Aster",
          executable: "/home/deck/Games/Aster/Aster.exe",
          startDir: "/home/deck/Games/Aster",
        },
      ],
    };

    render(<LibraryScreen api={apiWith(async () => library)} />);

    await screen.findByText("Aster");
    await user.click(
      screen.getByRole("button", { name: "Discovery report" }),
    );

    expect(screen.getByText(/1 shortcut match/)).toBeInTheDocument();
    expect(screen.getByText(/1 existing shortcut/)).toBeInTheDocument();
    expect(screen.getByText(/Aster · 7/)).toBeInTheDocument();
  });

  it("renders one card per installation and moves selection with the target", async () => {
    const user = userEvent.setup();
    const alternate: Candidate = {
      ...mockLibrary.candidates[0],
      id: "candidate-aster-alt-test",
      title: "Aster Alt Test",
      executable: "/home/deck/Games/Aster/AsterAlt.exe",
      recommended: false,
    };
    const library: LibrarySnapshot = {
      ...mockLibrary,
      candidates: [...mockLibrary.candidates, alternate],
      installations: mockLibrary.installations?.map((installation) =>
        installation.id === "aster"
          ? {
              ...installation,
              targets: [...installation.targets, alternate.id],
            }
          : installation,
      ),
    };
    const updateInstallation = vi.fn(async () => library);

    render(
      <LibraryScreen
        api={createTestApi({
          listLibrary: async () => library,
          updateInstallation,
        })}
      />,
    );

    const card = await screen.findByRole("article", { name: "Aster" });
    expect(
      screen.queryByRole("article", { name: "Aster Alt Test" }),
    ).not.toBeInTheDocument();

    await user.click(
      within(card).getByRole("checkbox", { name: "Select Aster" }),
    );
    const target = within(card).getByLabelText(
      "Launch target for Aster",
    ) as HTMLSelectElement;
    expect(target.value).toBe("candidate-aster");

    await user.selectOptions(target, alternate.id);

    const switched = await screen.findByRole("article", {
      name: "Aster Alt Test",
    });
    expect(
      within(switched).getByRole("checkbox", { name: "Select Aster Alt Test" }),
    ).toBeChecked();
    expect(screen.getByText("1 game selected")).toBeInTheDocument();
    await waitFor(() =>
      expect(updateInstallation).toHaveBeenCalledWith(
        expect.objectContaining({
          id: "aster",
          preferredTarget: expect.objectContaining({
            id: "candidate-aster-alt-test",
          }),
        }),
      ),
    );
  });

  it("keeps ignored target decisions when helpers are hidden", async () => {
    const user = userEvent.setup();
    const ignored: Candidate = {
      ...mockLibrary.candidates[0],
      id: "candidate-aster-helper",
      title: "Aster Helper",
      executable: "/home/deck/Games/Aster/AsterHelper.exe",
      role: "configuration-tool",
      recommended: false,
      ignored: true,
    };
    const library: LibrarySnapshot = {
      ...mockLibrary,
      candidates: [...mockLibrary.candidates, ignored],
      installations: mockLibrary.installations?.map((installation) =>
        installation.id === "aster"
          ? {
              ...installation,
              targets: [...installation.targets, ignored.id],
            }
          : installation,
      ),
    };
    const updateInstallation = vi.fn(async () => library);

    render(
      <LibraryScreen
        api={createTestApi({
          listLibrary: async () => library,
          updateInstallation,
        })}
      />,
    );

    const card = await screen.findByRole("article", { name: "Aster" });
    expect(
      screen.queryByRole("article", { name: "Aster Helper" }),
    ).not.toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Show helpers" }),
    ).toBeInTheDocument();

    const target = within(card).getByLabelText(
      "Launch target for Aster",
    ) as HTMLSelectElement;
    await user.selectOptions(target, "candidate-aster-alt");

    await waitFor(() =>
      expect(updateInstallation).toHaveBeenCalledWith(
        expect.objectContaining({
          id: "aster",
          preferredTarget: expect.objectContaining({
            id: "candidate-aster-alt",
          }),
          ignoredTargetIds: ["candidate-aster-helper"],
        }),
      ),
    );
  });

  it("prunes a selection that disappears after a rescan", async () => {
    const user = userEvent.setup();
    const rescan: LibrarySnapshot = {
      ...mockLibrary,
      candidates: mockLibrary.candidates.filter(
        (candidate) =>
          candidate.id !== "candidate-aster" &&
          candidate.id !== "candidate-aster-alt",
      ),
    };
    const listLibrary = vi
      .fn<() => Promise<LibrarySnapshot>>()
      .mockResolvedValueOnce(mockLibrary)
      .mockResolvedValue(rescan);

    render(<LibraryScreen api={createTestApi({ listLibrary })} />);

    await screen.findByText("Aster");
    await user.click(screen.getByRole("checkbox", { name: "Select Aster" }));
    expect(screen.getByText("1 game selected")).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Review import" }),
    ).toBeEnabled();

    await user.click(screen.getByRole("button", { name: "Scan games" }));

    expect(await screen.findByText("0 games selected")).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Review import" }),
    ).toBeDisabled();
    expect(
      screen.queryByRole("article", { name: "Aster" }),
    ).not.toBeInTheDocument();
  });

  it("restores the previous target and selection when saving fails", async () => {
    const user = userEvent.setup();
    const alternate: Candidate = {
      ...mockLibrary.candidates[0],
      id: "candidate-aster-alt-test",
      title: "Aster Alt Test",
      executable: "/home/deck/Games/Aster/AsterAlt.exe",
      recommended: false,
    };
    const library: LibrarySnapshot = {
      ...mockLibrary,
      candidates: [...mockLibrary.candidates, alternate],
      installations: mockLibrary.installations?.map((installation) =>
        installation.id === "aster"
          ? {
              ...installation,
              targets: [...installation.targets, alternate.id],
            }
          : installation,
      ),
    };
    const updateInstallation = vi.fn(async () => {
      throw new Error("Steam is read-only");
    });

    render(
      <LibraryScreen
        api={createTestApi({
          listLibrary: async () => library,
          updateInstallation,
        })}
      />,
    );

    const card = await screen.findByRole("article", { name: "Aster" });
    await user.click(
      within(card).getByRole("checkbox", { name: "Select Aster" }),
    );
    const target = within(card).getByLabelText(
      "Launch target for Aster",
    ) as HTMLSelectElement;
    expect(target.value).toBe("candidate-aster");

    await user.selectOptions(target, alternate.id);

    expect(await screen.findByText("Steam is read-only")).toBeInTheDocument();
    const restored = await screen.findByRole("article", { name: "Aster" });
    expect(
      within(restored).getByLabelText("Launch target for Aster"),
    ).toHaveValue("candidate-aster");
    expect(
      within(restored).getByRole("checkbox", { name: "Select Aster" }),
    ).toBeChecked();
    expect(screen.getByText("1 game selected")).toBeInTheDocument();
    expect(
      screen.queryByRole("article", { name: "Aster Alt Test" }),
    ).not.toBeInTheDocument();
  });

  it("renders the mock library and reports selection", async () => {
    const user = userEvent.setup();
    render(<LibraryScreen api={apiWith()} />);

    expect(await screen.findByText("Aster")).toBeInTheDocument();
    expect(screen.getByText("9 games")).toBeInTheDocument();

    const aster = screen.getByRole("checkbox", { name: "Select Aster" });
    const hollowKnight = screen.getByRole("checkbox", {
      name: "Select Velvet Comet",
    });

    expect(aster).toBeEnabled();
    expect(hollowKnight).toBeDisabled();

    await user.click(aster);
    expect(screen.getByText("1 game selected")).toBeInTheDocument();

    await user.click(aster);
    expect(screen.getByText("0 games selected")).toBeInTheDocument();
  });

  it("filters with search and clears an empty result", async () => {
    const user = userEvent.setup();
    render(<LibraryScreen api={apiWith()} />);

    await screen.findByText("Aster");
    const search = screen.getByRole("searchbox", { name: "Search library" });

    await user.type(search, "lanternfall");
    expect(screen.queryByText("Aster")).not.toBeInTheDocument();
    expect(screen.getByText("Lanternfall")).toBeInTheDocument();

    await user.clear(search);
    await user.type(search, "no such game");
    expect(await screen.findByText("No games match")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Clear filters" }));
    expect(await screen.findByText("Aster")).toBeInTheDocument();
    expect(search).toHaveValue("");
  });

  it("selects every importable game in the current view", async () => {
    const user = userEvent.setup();
    render(<LibraryScreen api={apiWith()} />);

    await screen.findByText("Aster");
    await user.click(screen.getByRole("button", { name: "Select all new" }));

    expect(screen.getByText("6 games selected")).toBeInTheDocument();
  });

  it("adds an approved folder and scans the result", async () => {
    const user = userEvent.setup();
    const addScanRoot = vi.fn(async (path: string) => [{ id: path, path }]);
    const listScanRoots = vi.fn(async () => []);

    render(
      <LibraryScreen
        api={createTestApi({
          chooseScanFolder: async () => "/home/deck/More Games",
          listScanRoots,
          addScanRoot,
        })}
      />,
    );

    await screen.findByText("Aster");
    await waitFor(() => expect(listScanRoots).toHaveBeenCalledTimes(1));

    await user.click(screen.getByRole("button", { name: "Add folder" }));
    await waitFor(() =>
      expect(addScanRoot).toHaveBeenCalledWith("/home/deck/More Games"),
    );
    expect(await screen.findByText(/1 approved folder/)).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Scan games" }));
    expect(
      await screen.findByText("Scan finished: 10 candidates."),
    ).toBeInTheDocument();
  });

  it("starts one background scan on startup when requested", async () => {
    const base = createTestApi();
    const startScan = vi.fn(base.startScan);

    render(
      <LibraryScreen
        api={createTestApi({ startScan })}
        autoScan
        onAutoScanStarted={() => {}}
      />,
    );

    await screen.findByText("Aster");
    await waitFor(() =>
      expect(startScan).toHaveBeenCalledWith(["/home/deck/Games"]),
    );
    expect(startScan).toHaveBeenCalledTimes(1);
  });

  it("adds a manually selected executable", async () => {
    const user = userEvent.setup();
    const manual: Candidate = {
      id: "/home/deck/Manual/Manual.exe",
      rootId: "manual",
      title: "Manual",
      executable: "/home/deck/Manual/Manual.exe",
      workingDirectory: "/home/deck/Manual",
      kind: "windows-pe",
      reasons: ["Manually selected executable"],
      status: "discovered",
      launchOptions: "",
      compatibilityTool: null,
      manual: true,
    };
    const addManualExecutable = vi.fn(async () => ({
      ...mockLibrary,
      candidates: [...mockLibrary.candidates, manual],
    }));

    render(
      <LibraryScreen
        api={createTestApi({
          chooseExecutable: async () => manual.executable,
          addManualExecutable,
        })}
      />,
    );

    await screen.findByText("Aster");
    await user.click(screen.getByRole("button", { name: "Add executable" }));

    await waitFor(() =>
      expect(addManualExecutable).toHaveBeenCalledWith(manual.executable),
    );
    expect(
      await screen.findByRole("heading", { name: "Manual" }),
    ).toBeInTheDocument();
    expect(
      screen.getByText("Executable added to the library."),
    ).toBeInTheDocument();
  });

  it("edits a candidate's display name and launch arguments", async () => {
    const user = userEvent.setup();
    const updateCandidate = vi.fn(async (edit: CandidateEdit) => ({
      ...mockLibrary,
      candidates: mockLibrary.candidates.map((candidate) =>
        candidate.id === edit.id
          ? {
              ...candidate,
              title: edit.title,
              launchOptions: edit.launchOptions,
            }
          : candidate,
      ),
    }));

    render(<LibraryScreen api={createTestApi({ updateCandidate })} />);

    await screen.findByText("Aster");
    await user.click(screen.getByRole("button", { name: "Edit Aster" }));

    const dialog = screen.getByRole("dialog", { name: "Edit Aster" });
    const name = screen.getByRole("textbox", { name: "Display name" });
    await user.clear(name);
    await user.type(name, "Aster Prime");
    await user.type(
      screen.getByRole("textbox", { name: /Launch arguments/ }),
      "-windowed",
    );
    await user.click(screen.getByRole("button", { name: "Save changes" }));

    await waitFor(() =>
      expect(updateCandidate).toHaveBeenCalledWith(
        expect.objectContaining({
          id: "candidate-aster",
          title: "Aster Prime",
          launchOptions: "-windowed",
          executable: "/home/deck/Games/Aster/Aster.exe",
          workingDirectory: "/home/deck/Games/Aster",
        }),
      ),
    );
    expect(
      await screen.findByRole("heading", { name: "Aster Prime" }),
    ).toBeInTheDocument();
    expect(screen.getByText("Saved Aster Prime.")).toBeInTheDocument();
    expect(dialog).not.toBeInTheDocument();
  });

  it("saves a Steam Play compatibility choice for Windows games only", async () => {
    const user = userEvent.setup();
    const updateCandidate = vi.fn(async (edit: CandidateEdit) => ({
      ...mockLibrary,
      candidates: mockLibrary.candidates.map((candidate) =>
        candidate.id === edit.id
          ? {
              ...candidate,
              compatibilityTool: edit.compatibilityTool || null,
            }
          : candidate,
      ),
    }));

    render(<LibraryScreen api={createTestApi({ updateCandidate })} />);

    await screen.findByText("Aster");
    await user.click(screen.getByRole("button", { name: "Edit Aster" }));

    const compatibility = await screen.findByLabelText(/Steam compatibility/);
    await waitFor(() =>
      expect(
        screen.getByRole("option", { name: "Proton 9.0" }),
      ).toBeInTheDocument(),
    );
    await user.selectOptions(compatibility, "proton_9");
    await user.click(screen.getByRole("button", { name: "Save changes" }));

    await waitFor(() =>
      expect(updateCandidate).toHaveBeenCalledWith(
        expect.objectContaining({
          id: "candidate-aster",
          compatibilityTool: "proton_9",
        }),
      ),
    );
    await waitFor(() =>
      expect(
        screen.queryByRole("dialog", { name: "Edit Aster" }),
      ).not.toBeInTheDocument(),
    );

    await user.click(screen.getByRole("button", { name: "Edit Lanternfall" }));
    expect(
      screen.queryByLabelText(/Steam compatibility/),
    ).not.toBeInTheDocument();
  });

  it("applies official Steam Store artwork from the editor", async () => {
    const user = userEvent.setup();
    const official = mockOfficialArtwork("candidate-aster", "Aster");
    const applyOfficialArtwork = vi.fn(async () => ({
      kind: "applied" as const,
      artworks: [official],
    }));

    render(<LibraryScreen api={createTestApi({ applyOfficialArtwork })} />);

    await screen.findByText("Aster");
    await user.click(screen.getByRole("button", { name: "Edit Aster" }));
    await user.click(
      screen.getByRole("button", { name: "Use official artwork" }),
    );

    await waitFor(() =>
      expect(applyOfficialArtwork).toHaveBeenCalledWith(
        "candidate-aster",
        "Aster",
      ),
    );
    expect(
      await screen.findByText("Steam Store · 5 images selected"),
    ).toBeInTheDocument();
  });

  it("applies official artwork to selected games and reports the rest", async () => {
    const user = userEvent.setup();
    const aster = mockOfficialArtwork("candidate-aster", "Aster");
    const lanternfall = mockOfficialArtwork("candidate-lanternfall", "Lanternfall");
    const applied: CandidateArtwork[] = [];
    const applyOfficialArtwork = vi.fn(async (candidateId: string) => {
      if (candidateId === "candidate-aster") {
        applied.push(aster);
      } else {
        applied.push(lanternfall);
      }
      return { kind: "applied" as const, artworks: [...applied] };
    });

    render(
      <LibraryScreen api={createTestApi({ applyOfficialArtwork })} />,
    );

    await screen.findByText("Aster");
    await user.click(screen.getByRole("checkbox", { name: "Select Aster" }));
    await user.click(screen.getByRole("checkbox", { name: "Select Lanternfall" }));
    await user.click(
      screen.getByRole("button", { name: "Apply official artwork" }),
    );

    await waitFor(() =>
      expect(applyOfficialArtwork).toHaveBeenCalledTimes(2),
    );
    expect(applyOfficialArtwork).toHaveBeenNthCalledWith(
      1,
      "candidate-aster",
      "Aster",
    );
    expect(applyOfficialArtwork).toHaveBeenNthCalledWith(
      2,
      "candidate-lanternfall",
      "Lanternfall",
    );
    expect(
      await screen.findByText("Applied official artwork to 2 games."),
    ).toBeInTheDocument();
  });

  it("reports ambiguous games after a bulk official artwork pass", async () => {
    const user = userEvent.setup();
    const applyOfficialArtwork = vi.fn(async () => ({
      kind: "needsMatch" as const,
      candidates: [
        {
          appId: 1145360,
          name: "Aster",
          score: 1,
          reason: "Exact title",
        },
      ],
    }));

    render(
      <LibraryScreen api={createTestApi({ applyOfficialArtwork })} />,
    );

    await screen.findByText("Aster");
    await user.click(screen.getByRole("checkbox", { name: "Select Aster" }));
    await user.click(
      screen.getByRole("button", { name: "Apply official artwork" }),
    );

    expect(
      await screen.findByText(
        "No official artwork was applied. Needs a Steam match: Aster.",
      ),
    ).toBeInTheDocument();
  });

  it("deletes artwork from the game editor", async () => {
    const user = userEvent.setup();
    const existing = mockOfficialArtwork("candidate-aster", "Aster");
    const clearCandidateArtwork = vi.fn(async () => []);

    render(
      <LibraryScreen
        api={createTestApi({
          listCandidateArtwork: async () => [existing],
          clearCandidateArtwork,
        })}
      />,
    );

    await screen.findByText("Aster");
    await user.click(screen.getByRole("button", { name: "Edit Aster" }));
    expect(
      await screen.findByText("Steam Store · 5 images selected"),
    ).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Delete artwork" }));

    await waitFor(() =>
      expect(clearCandidateArtwork).toHaveBeenCalledWith("candidate-aster"),
    );
    expect(await screen.findByText("No artwork selected.")).toBeInTheDocument();
    expect(
      screen.queryByRole("button", { name: "Delete artwork" }),
    ).not.toBeInTheDocument();
  });

  it("asks before using an ambiguous Steam catalog match", async () => {
    const user = userEvent.setup();
    const official = mockOfficialArtwork("candidate-aster", "Aster");
    const applyOfficialArtwork = vi
      .fn()
      .mockResolvedValueOnce({
        kind: "needsMatch" as const,
        candidates: [
          {
            appId: 1145360,
            name: "Aster",
            score: 1,
            reason: "Exact title",
          },
        ],
      })
      .mockResolvedValueOnce({
        kind: "applied" as const,
        artworks: [official],
      });
    const steamConfirmMatch = vi.fn(async () => {});

    render(
      <LibraryScreen
        api={createTestApi({ applyOfficialArtwork, steamConfirmMatch })}
      />,
    );

    await screen.findByText("Aster");
    await user.click(screen.getByRole("button", { name: "Edit Aster" }));
    await user.click(
      screen.getByRole("button", { name: "Use official artwork" }),
    );

    const chooser = await screen.findByRole("dialog", {
      name: "Choose Steam match",
    });
    await user.click(
      within(chooser).getByRole("button", { name: /App ID 1145360/ }),
    );

    await waitFor(() =>
      expect(steamConfirmMatch).toHaveBeenCalledWith(
        "candidate-aster",
        1145360,
      ),
    );
    expect(applyOfficialArtwork).toHaveBeenCalledTimes(2);
    expect(
      await screen.findByText("Steam Store · 5 images selected"),
    ).toBeInTheDocument();
  });

  it("switches between the cover grid and compact list", async () => {
    const user = userEvent.setup();
    render(<LibraryScreen api={apiWith()} />);

    await screen.findByText("Aster");
    expect(
      screen.queryByRole("list", { name: "Game list" }),
    ).not.toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "List view" }));
    expect(
      screen.getByRole("list", { name: "Game list" }),
    ).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "List view" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );

    await user.click(screen.getByRole("button", { name: "Grid view" }));
    expect(
      screen.queryByRole("list", { name: "Game list" }),
    ).not.toBeInTheDocument();
  });

  it("shows the discovery report and saves installation decisions", async () => {
    const user = userEvent.setup();
    const updateInstallation = vi.fn(async () => mockLibrary);
    render(<LibraryScreen api={createTestApi({ updateInstallation })} />);

    await screen.findByText("Aster");
    await user.click(
      screen.getByRole("button", { name: "Discovery report" }),
    );

    expect(
      screen.getByRole("heading", { name: "Discovery report" }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("heading", { level: 3, name: "Aster" }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("heading", { level: 3, name: "Lanternfall" }),
    ).toBeInTheDocument();

    await user.click(screen.getAllByRole("button", { name: "Save decisions" })[0]);
    await waitFor(() => expect(updateInstallation).toHaveBeenCalledTimes(1));
    expect(updateInstallation).toHaveBeenCalledWith(
      expect.objectContaining({
        id: "aster",
        appId: 1145360,
        confirmed: false,
      }),
    );
  });

  it("retries the failed target save when Try again is pressed", async () => {
    const user = userEvent.setup();
    const alternate: Candidate = {
      ...mockLibrary.candidates[0],
      id: "candidate-aster-alt-retry",
      title: "Aster Alt Retry",
      executable: "/home/deck/Games/Aster/AsterRetry.exe",
      recommended: false,
    };
    const library: LibrarySnapshot = {
      ...mockLibrary,
      candidates: [...mockLibrary.candidates, alternate],
      installations: mockLibrary.installations?.map((installation) =>
        installation.id === "aster"
          ? {
              ...installation,
              targets: [...installation.targets, alternate.id],
            }
          : installation,
      ),
    };
    const updateInstallation = vi
      .fn<DeckLinkApi["updateInstallation"]>()
      .mockRejectedValueOnce(new Error("Steam is read-only"))
      .mockResolvedValue(library);

    render(
      <LibraryScreen
        api={createTestApi({
          listLibrary: async () => library,
          updateInstallation,
        })}
      />,
    );

    const card = await screen.findByRole("article", { name: "Aster" });
    const target = within(card).getByLabelText(
      "Launch target for Aster",
    ) as HTMLSelectElement;

    await user.selectOptions(target, alternate.id);

    expect(await screen.findByText("Steam is read-only")).toBeInTheDocument();
    expect(updateInstallation).toHaveBeenCalledTimes(1);

    await user.click(screen.getByRole("button", { name: "Try again" }));

    await waitFor(() => expect(updateInstallation).toHaveBeenCalledTimes(2));
    await waitFor(() =>
      expect(screen.queryByText("Steam is read-only")).not.toBeInTheDocument(),
    );
    expect(
      within(screen.getByRole("article", { name: "Aster Alt Retry" })).getByLabelText(
        "Launch target for Aster Alt Retry",
      ),
    ).toHaveValue(alternate.id);
  });

  it("dismisses a scan roots failure without opening the folder picker", async () => {
    const user = userEvent.setup();
    const listScanRoots = vi
      .fn<() => Promise<ScanRoot[]>>()
      .mockRejectedValueOnce(new Error("Roots unreadable"))
      .mockResolvedValue([
        { id: "/home/deck/Games", path: "/home/deck/Games" },
      ]);
    const chooseScanFolder = vi.fn(async () => "/home/deck/Games");

    render(
      <LibraryScreen
        api={createTestApi({ listScanRoots, chooseScanFolder })}
      />,
    );

    expect(await screen.findByText("Roots unreadable")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Dismiss" }));

    await waitFor(() =>
      expect(screen.queryByText("Roots unreadable")).not.toBeInTheDocument(),
    );
    expect(chooseScanFolder).not.toHaveBeenCalled();
  });

  it("shows a loading state while the library is pending", () => {
    render(
      <LibraryScreen api={apiWith(() => new Promise<LibrarySnapshot>(() => {}))} />,
    );

    expect(screen.getByText("Loading library")).toBeInTheDocument();
  });

  it("shows an error and retries", async () => {
    const user = userEvent.setup();
    const listLibrary = vi
      .fn<() => Promise<LibrarySnapshot>>()
      .mockRejectedValueOnce(new Error("Preview unavailable"))
      .mockResolvedValue(mockLibrary);

    render(<LibraryScreen api={apiWith(listLibrary)} />);

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Preview unavailable",
    );
    await user.click(screen.getByRole("button", { name: "Try again" }));

    expect(await screen.findByText("Aster")).toBeInTheDocument();
    expect(listLibrary).toHaveBeenCalledTimes(2);
  });
});
