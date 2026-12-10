import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { mockOfficialArtwork } from "../../lib/ipc/mockArtwork";
import { mockLibrary } from "../../lib/ipc/mockLibrary";
import { createTestApi } from "../../test/api";
import type { CandidateArtwork } from "../../types/artwork";
import type { CandidateEdit } from "../../types/library";
import { LibraryScreen } from "./libraryScreenTestSupport";

async function openInspector(user: ReturnType<typeof userEvent.setup>, title: string) {
  const card = await screen.findByRole("article", { name: title });
  await user.click(
    within(card).getByRole("button", { name: `Open details for ${title}` }),
  );
  return screen.getByRole("complementary", { name: "Game details" });
}

describe("LibraryScreen editing, artwork and report", () => {
  it("edits a candidate's display name and launch arguments in the inspector", async () => {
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

    const inspector = await openInspector(user, "Aster");
    const name = within(inspector).getByRole("textbox", { name: "Display name" });
    await user.clear(name);
    await user.type(name, "Aster Prime");
    await user.type(
      within(inspector).getByRole("textbox", { name: /Launch arguments/ }),
      "-windowed",
    );
    await user.click(
      within(inspector).getByRole("button", { name: "Save changes" }),
    );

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
      await within(
        screen.getByRole("complementary", { name: "Game details" }),
      ).findByRole("heading", { name: "Aster Prime" }),
    ).toBeInTheDocument();
    expect(screen.getByText("Saved Aster Prime.")).toBeInTheDocument();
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

    const aster = await openInspector(user, "Aster");
    const compatibility = within(aster).getByLabelText(
      /Steam compatibility/,
    );
    await waitFor(() =>
      expect(
        within(aster).getByRole("option", { name: "Proton 9.0" }),
      ).toBeInTheDocument(),
    );
    await user.selectOptions(compatibility, "proton_9");
    await user.click(
      within(aster).getByRole("button", { name: "Save changes" }),
    );

    await waitFor(() =>
      expect(updateCandidate).toHaveBeenCalledWith(
        expect.objectContaining({
          id: "candidate-aster",
          compatibilityTool: "proton_9",
        }),
      ),
    );

    await user.click(
      within(aster).getByRole("button", { name: "Close game details" }),
    );
    const lanternfall = await openInspector(user, "Lanternfall");
    expect(
      within(lanternfall).queryByLabelText(/Steam compatibility/),
    ).not.toBeInTheDocument();
  });

  it("applies official Steam Store artwork from the inspector", async () => {
    const user = userEvent.setup();
    const official = mockOfficialArtwork("candidate-aster", "Aster");
    const applyOfficialArtwork = vi.fn(async () => ({
      kind: "applied" as const,
      artworks: [official],
    }));

    render(<LibraryScreen api={createTestApi({ applyOfficialArtwork })} />);

    const inspector = await openInspector(user, "Aster");
    await user.click(
      within(inspector).getByRole("button", { name: "Use official artwork" }),
    );

    await waitFor(() =>
      expect(applyOfficialArtwork).toHaveBeenCalledWith(
        "candidate-aster",
        "Aster",
      ),
    );
    expect(
      await within(
        screen.getByRole("complementary", { name: "Game details" }),
      ).findByText("Steam Store · 5 images selected"),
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

    render(<LibraryScreen api={createTestApi({ applyOfficialArtwork })} />);

    await screen.findByRole("article", { name: "Aster" });
    await user.click(screen.getByRole("button", { name: "Select games" }));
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

    render(<LibraryScreen api={createTestApi({ applyOfficialArtwork })} />);

    await screen.findByRole("article", { name: "Aster" });
    await user.click(screen.getByRole("button", { name: "Select games" }));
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

  it("deletes artwork from the inspector", async () => {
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

    const inspector = await openInspector(user, "Aster");
    expect(
      await within(inspector).findByText("Steam Store · 5 images selected"),
    ).toBeInTheDocument();
    await user.click(
      within(inspector).getByRole("button", { name: "Delete artwork" }),
    );

    await waitFor(() =>
      expect(clearCandidateArtwork).toHaveBeenCalledWith("candidate-aster"),
    );
    expect(
      await within(
        screen.getByRole("complementary", { name: "Game details" }),
      ).findByText("No artwork selected."),
    ).toBeInTheDocument();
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

    const inspector = await openInspector(user, "Aster");
    await user.click(
      within(inspector).getByRole("button", { name: "Use official artwork" }),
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
      await within(
        screen.getByRole("complementary", { name: "Game details" }),
      ).findByText("Steam Store · 5 images selected"),
    ).toBeInTheDocument();
  });

  it("shows the discovery report and saves installation decisions", async () => {
    const user = userEvent.setup();
    const updateInstallation = vi.fn(async () => mockLibrary);
    render(<LibraryScreen api={createTestApi({ updateInstallation })} />);

    await screen.findByRole("article", { name: "Aster" });
    await user.click(
      screen.getByRole("button", { name: "More library actions" }),
    );
    await user.click(
      screen.getByRole("menuitem", { name: "Discovery report" }),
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

    await user.click(
      screen.getAllByRole("button", { name: "Save decisions" })[0],
    );
    await waitFor(() => expect(updateInstallation).toHaveBeenCalledTimes(1));
    expect(updateInstallation).toHaveBeenCalledWith(
      expect.objectContaining({
        id: "aster",
        appId: 1145360,
        confirmed: false,
      }),
    );
  });
});
