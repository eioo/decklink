import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { App } from "../../app/App";
import { mockLibrary } from "../../lib/ipc/mockLibrary";
import { createTestApi } from "../../test/api";
import type { ScanRoot } from "../../types/discovery";
import type { Candidate, LibrarySnapshot } from "../../types/library";
import type { LiveShortcutList } from "../../types/steam";
import {
  apiWith,
  liveShortcut,
  liveShortcutList,
} from "./libraryScreenFixtures";
import { LibraryScreen } from "./libraryScreenTestSupport";

describe("LibraryScreen live status and scanning", () => {
  it("uses the same header button to start and cancel a scan", async () => {
    const user = userEvent.setup();
    const completed = await createTestApi().startScan([]);
    const running = { ...completed, state: "running" as const, snapshot: null };
    let cancelled = false;
    const cancelScan = vi.fn(async () => {});
    render(<LibraryScreen api={createTestApi({
      startScan: async () => running,
      cancelScan,
      getScanStatus: async () => cancelled ? { ...completed, state: "cancelled" } : running,
    })} />);

    await screen.findByRole("article", { name: "Aster" });
    const button = screen.getByRole("button", { name: "Rescan games" });
    expect(screen.queryByText("Protected writes")).not.toBeInTheDocument();
    expect(screen.queryByText("Library ready")).not.toBeInTheDocument();
    await user.click(button);
    expect(await screen.findByRole("button", { name: "Cancel scan" })).toBe(button);
    expect(within(button.closest("header")!).getByText("Scanning…")).toBeVisible();
    await user.keyboard("{Enter}{Enter}");
    expect(cancelScan).toHaveBeenCalledExactlyOnceWith(running.jobId);
    expect(button).toHaveFocus();
    expect(button).toHaveAttribute("aria-disabled", "true");
    cancelled = true;
    expect(await screen.findByText(/Scan cancelled\./)).toBeVisible();
    expect(screen.getByRole("button", { name: "Rescan games" })).toBe(button);
    expect(screen.getByRole("article", { name: "Aster" })).toBeVisible();
  });

  it("restores In Steam status from live shortcuts after loading", async () => {
    const user = userEvent.setup();
    const live = liveShortcutList();

    render(
      <LibraryScreen
        api={createTestApi({ listLiveShortcuts: async () => live })}
      />,
    );

    const aster = await screen.findByRole("article", { name: "Aster" });
    await waitFor(() =>
      expect(within(aster).getByText("In Steam")).toBeInTheDocument(),
    );

    await user.click(screen.getByRole("button", { name: "Select games" }));
    expect(
      within(
        screen.getByRole("article", { name: "Aster" }),
      ).getByRole("checkbox", { name: "Select Aster" }),
    ).toBeDisabled();
  });

  it("keeps In Steam status while a rescan refreshes live data", async () => {
    const user = userEvent.setup();
    const live = liveShortcutList();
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

    await user.click(screen.getByRole("button", { name: "Rescan games" }));
    await waitFor(() => expect(listLiveShortcuts).toHaveBeenCalledTimes(2));

    const refreshed = await screen.findByRole("article", { name: "Aster" });
    expect(within(refreshed).getByText("In Steam")).toBeInTheDocument();

    resolveRefresh?.(live);
  });

  it("clears In Steam when a rescan no longer finds the shortcut", async () => {
    const user = userEvent.setup();
    const asterLive = liveShortcutList();
    const otherLive = liveShortcutList([
      liveShortcut({
        appId: 8,
        appName: "Lanternfall",
        executable: "/home/deck/Games/Lanternfall/Lanternfall",
        startDir: "/home/deck/Games/Lanternfall",
      }),
    ]);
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

    await user.click(screen.getByRole("button", { name: "Rescan games" }));
    await waitFor(() => expect(listLiveShortcuts).toHaveBeenCalledTimes(2));

    const refreshed = await screen.findByRole("article", { name: "Aster" });
    await waitFor(() =>
      expect(within(refreshed).getByText("Not imported")).toBeInTheDocument(),
    );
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

    await screen.findByRole("article", { name: "Aster" });
    await user.click(
      screen.getByRole("button", { name: "More library actions" }),
    );
    await user.click(
      screen.getByRole("menuitem", { name: "Discovery report" }),
    );

    expect(screen.getByText(/1 shortcut match/)).toBeInTheDocument();
    expect(screen.getByText(/1 existing shortcut/)).toBeInTheDocument();
    expect(screen.getByText(/Aster · 7/)).toBeInTheDocument();
  });

  it("adds an approved folder and scans the result", async () => {
    const user = userEvent.setup();
    const addScanRoot = vi.fn(async (path: string) => [{ id: path, path }]);
    const listScanRoots = vi.fn(async () => []);

    render(
      <App
        api={createTestApi({
          chooseScanFolder: async () => "/home/deck/More Games",
          listScanRoots,
          addScanRoot,
        })}
      />,
    );

    await screen.findByRole("article", { name: "Aster" });
    await waitFor(() => expect(listScanRoots).toHaveBeenCalledTimes(1));

    expect(screen.queryByRole("button", { name: "Find local games" })).not.toBeInTheDocument();
    const nav = within(screen.getByRole("navigation", { name: "Main" }));
    await user.click(nav.getByRole("button", { name: "Settings" }));
    await user.click(screen.getByRole("button", { name: "Add folder" }));
    await waitFor(() =>
      expect(addScanRoot).toHaveBeenCalledWith("/home/deck/More Games"),
    );
    expect(await screen.findByText("/home/deck/More Games")).toBeInTheDocument();
    await user.click(nav.getByRole("button", { name: "Library" }));
    expect(await screen.findByText(/1 scan folder/)).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Rescan games" }));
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

    await screen.findByRole("article", { name: "Aster" });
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
    let snapshot = mockLibrary;
    const addManualExecutable = vi.fn(async () => {
      snapshot = { ...mockLibrary, candidates: [...mockLibrary.candidates, manual] };
      return snapshot;
    });

    render(
      <App
        api={createTestApi({
          listLibrary: async () => snapshot,
          chooseExecutable: async () => manual.executable,
          addManualExecutable,
        })}
      />,
    );

    await screen.findByRole("article", { name: "Aster" });
    const nav = within(screen.getByRole("navigation", { name: "Main" }));
    await user.click(nav.getByRole("button", { name: "Settings" }));
    await user.click(screen.getByRole("button", { name: "Add executable" }));

    await waitFor(() =>
      expect(addManualExecutable).toHaveBeenCalledWith(manual.executable),
    );
    expect(
      await screen.findByText("Executable added to the library."),
    ).toBeInTheDocument();
    await user.click(nav.getByRole("button", { name: "Library" }));
    expect(await screen.findByRole("heading", { name: "Manual" })).toBeVisible();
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

    expect(await screen.findByRole("article", { name: "Aster" })).toBeInTheDocument();
    expect(listLibrary).toHaveBeenCalledTimes(2);
  });
});
