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
  await user.click(within(card).getByRole("button", { name: `Open details for ${title}` }));
  return screen.getByRole("dialog", { name: "Game details" });
}

describe("LibraryScreen editing, artwork and report", () => {
  it("confirms whole-library artwork and includes games hidden by search", async () => {
    const user = userEvent.setup();
    const applyOfficialArtwork = vi.fn(async () => ({
      kind: "applied" as const,
      artworks: [],
    }));
    render(<LibraryScreen api={createTestApi({ applyOfficialArtwork })} />);

    await screen.findByRole("article", { name: "Aster" });
    await user.type(screen.getByRole("searchbox", { name: "Search library" }), "lanternfall");
    const apply = screen.getByRole("button", {
      name: "Apply official artwork",
    });
    await user.click(apply);
    const dialog = screen.getByRole("dialog", {
      name: "Apply official artwork",
    });
    expect(within(dialog).getByText(/ignore search and filters/)).toBeVisible();
    expect(applyOfficialArtwork).not.toHaveBeenCalled();
    await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(applyOfficialArtwork).not.toHaveBeenCalled();
    await user.click(apply);
    await user.click(screen.getByRole("radio", { name: /All games/ }));
    await user.click(screen.getByRole("button", { name: "Apply to 9 games" }));
    await waitFor(() => expect(applyOfficialArtwork).toHaveBeenCalledTimes(9));
    expect(applyOfficialArtwork).toHaveBeenCalledWith("candidate-aster", "Aster");
  });

  it("combines the artwork filter with status and search but targets the whole missing-artwork scope", async () => {
    const user = userEvent.setup();
    const partial = mockOfficialArtwork("candidate-aster", "Aster");
    partial.choices = partial.choices.slice(0, 1);
    const applyOfficialArtwork = vi.fn(async (id: string, title: string) => {
      if (id === "candidate-lanternfall") throw new Error("Unavailable");
      saved.push(mockOfficialArtwork(id, title));
      return { kind: "applied" as const, artworks: [...saved] };
    });
    const saved = [partial];
    render(
      <LibraryScreen
        api={createTestApi({
          applyOfficialArtwork,
          listCandidateArtwork: async () => [...saved],
        })}
      />,
    );

    await screen.findByRole("article", { name: "Aster" });
    await user.selectOptions(screen.getByRole("combobox", { name: "Game status" }), "new");
    await user.click(screen.getByRole("button", { name: "Missing artwork" }));
    expect(screen.queryByRole("article", { name: "Aster" })).not.toBeInTheDocument();
    expect(screen.getByText("5 shown")).toBeVisible();
    await user.type(screen.getByRole("searchbox", { name: "Search library" }), "lanternfall");
    expect(screen.getByText("1 shown")).toBeVisible();
    await user.click(screen.getByRole("button", { name: "Apply official artwork" }));
    expect(screen.getByRole("radio", { name: /Only games missing artwork/ })).toBeChecked();
    expect(applyOfficialArtwork).not.toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "Apply to 8 games" }));
    await waitFor(() => expect(applyOfficialArtwork).toHaveBeenCalledTimes(8));
    expect(applyOfficialArtwork).not.toHaveBeenCalledWith("candidate-aster", "Aster");
    expect(await screen.findByText("7 of 8 saved · 0 need a match · 1 failed")).toBeVisible();
    expect(
      screen.getByRole("button", {
        name: "Steam official artwork for Lanternfall",
      }),
    ).toBeVisible();
    await user.click(screen.getByRole("button", { name: "Done" }));
    await user.clear(screen.getByRole("searchbox", { name: "Search library" }));
    expect(screen.getByText("1 shown")).toBeVisible();
    expect(screen.getByRole("article", { name: "Lanternfall" })).toBeVisible();
  });

  it("keeps a rename draft on Escape until discard is confirmed, then restores focus", async () => {
    const user = userEvent.setup();
    const updateCandidate = vi.fn(async () => mockLibrary);
    render(<LibraryScreen api={createTestApi({ updateCandidate })} />);

    const inspector = await openInspector(user, "Aster");
    const name = within(inspector).getByRole("textbox", {
      name: "Display name",
    });
    expect(name).toHaveValue("Aster");
    await user.clear(name);
    await user.type(name, "Renamed Aster");
    await user.keyboard("{Escape}");
    expect(within(inspector).getByRole("button", { name: "Keep editing" })).toHaveFocus();
    await user.click(within(inspector).getByRole("button", { name: "Keep editing" }));
    expect(name).toHaveValue("Renamed Aster");
    await user.keyboard("{Escape}");
    await user.click(within(inspector).getByRole("button", { name: "Discard and close" }));

    expect(updateCandidate).not.toHaveBeenCalled();
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Open details for Aster" })).toHaveFocus(),
    );
  });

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
    expect(
      within(inspector).queryByRole("button", { name: "Save changes" }),
    ).not.toBeInTheDocument();
    const name = within(inspector).getByRole("textbox", {
      name: "Display name",
    });
    await user.clear(name);
    await user.type(name, "Aster Prime");
    await user.click(within(inspector).getByText("Launch settings"));
    await user.type(
      within(inspector).getByRole("textbox", { name: /Launch arguments/ }),
      "-windowed",
    );
    await user.click(within(inspector).getByRole("button", { name: "Save changes" }));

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
      await within(screen.getByRole("dialog", { name: "Game details" })).findByDisplayValue(
        "Aster Prime",
      ),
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
    await user.click(within(aster).getByText("Launch settings"));
    const compatibility = within(aster).getByLabelText(/Steam compatibility/);
    await waitFor(() =>
      expect(within(aster).getByRole("option", { name: "Proton 9.0" })).toBeInTheDocument(),
    );
    await user.selectOptions(compatibility, "proton_9");
    await user.click(within(aster).getByRole("button", { name: "Save changes" }));

    await waitFor(() =>
      expect(updateCandidate).toHaveBeenCalledWith(
        expect.objectContaining({
          id: "candidate-aster",
          compatibilityTool: "proton_9",
        }),
      ),
    );

    await user.click(within(aster).getByRole("button", { name: "Close game details" }));
    const lanternfall = await openInspector(user, "Lanternfall");
    await user.click(within(lanternfall).getByText("Launch settings"));
    expect(within(lanternfall).queryByLabelText(/Steam compatibility/)).not.toBeInTheDocument();
  });

  it("applies official Steam Store artwork from the inspector", async () => {
    const user = userEvent.setup();
    const official = mockOfficialArtwork("candidate-aster", "Aster");
    const applyOfficialArtwork = vi.fn(async (_id: string, _title: string, review?: boolean) =>
      review
        ? {
            kind: "needsMatch" as const,
            candidates: [
              {
                appId: 1145360,
                name: "Aster",
                score: 1,
                reason: "Exact title",
              },
            ],
          }
        : { kind: "applied" as const, artworks: [official] },
    );
    const updateCandidate = vi.fn(async () => mockLibrary);

    render(<LibraryScreen api={createTestApi({ applyOfficialArtwork, updateCandidate })} />);

    const inspector = await openInspector(user, "Aster");
    await user.click(within(inspector).getByRole("button", { name: "Use official artwork" }));
    const chooser = await screen.findByRole("dialog", {
      name: "Choose Steam match",
    });
    const updateName = within(chooser).getByRole("checkbox", {
      name: "Also update game name",
    });
    expect(updateName).toBeChecked();
    await user.click(updateName);
    expect(updateName).not.toBeChecked();
    await user.click(within(chooser).getByRole("button", { name: /App ID 1145360/ }));

    await waitFor(() =>
      expect(applyOfficialArtwork).toHaveBeenCalledWith("candidate-aster", "Aster"),
    );
    expect(
      await within(screen.getByRole("dialog", { name: "Game details" })).findByText(
        "5 images saved · Steam Store",
      ),
    ).toBeInTheDocument();
    expect(updateCandidate).not.toHaveBeenCalled();
    await user.click(within(inspector).getByRole("button", { name: "Use official artwork" }));
    expect(await screen.findByRole("dialog", { name: "Choose Steam match" })).toBeVisible();
  });

  it("corrects a saved Steam match and highlights the renamed field without saving launch drafts", async () => {
    const user = userEvent.setup();
    const corrected = {
      appId: 1145360,
      name: "Aster: Steam Title",
      score: 1,
      reason: "Exact title",
    };
    const artwork = mockOfficialArtwork("candidate-aster", corrected.name);
    const applyOfficialArtwork = vi.fn(async (_id: string, query: string, review?: boolean) =>
      review
        ? {
            kind: "needsMatch" as const,
            candidates:
              query === "Aster" ? [{ ...corrected, appId: 400, name: "Wrong Game" }] : [corrected],
          }
        : { kind: "applied" as const, artworks: [artwork] },
    );
    const updateCandidate = vi.fn(async (edit: CandidateEdit) => ({
      ...mockLibrary,
      candidates: mockLibrary.candidates.map((game) =>
        game.id === edit.id ? { ...game, title: edit.title } : game,
      ),
    }));
    const api = createTestApi({ applyOfficialArtwork, updateCandidate });
    const confirm = vi.spyOn(api, "steamConfirmMatch");
    await api.steamConfirmMatch("candidate-aster", 400);
    render(<LibraryScreen api={api} />);
    const inspector = await openInspector(user, "Aster");
    await user.click(within(inspector).getByText("Launch settings"));
    const argumentsField = within(inspector).getByRole("textbox", {
      name: /Launch arguments/,
    });
    await user.type(argumentsField, " --draft");
    await user.click(within(inspector).getByRole("button", { name: "Use official artwork" }));
    const chooser = await screen.findByRole("dialog", {
      name: "Choose Steam match",
    });
    const search = within(chooser).getByRole("searchbox", {
      name: "Search Steam by game name",
    });
    await user.clear(search);
    await user.type(search, corrected.name);
    await user.click(within(chooser).getByRole("button", { name: "Search" }));
    expect(within(chooser).getByRole("checkbox", { name: "Also update game name" })).toBeChecked();
    await user.click(await within(chooser).findByRole("button", { name: /App ID 1145360/ }));
    await within(inspector).findByText("Display name updated.");
    expect(inspector.querySelector(".name-update-highlight")).toBeInTheDocument();
    expect(within(inspector).getByRole("textbox", { name: "Display name" })).toHaveValue(
      corrected.name,
    );
    expect((argumentsField as HTMLInputElement).value).toContain("--draft");
    expect(updateCandidate).toHaveBeenCalledWith(
      expect.objectContaining({
        title: corrected.name,
        launchOptions: mockLibrary.candidates.find((game) => game.id === "candidate-aster")
          ?.launchOptions,
      }),
    );
    expect(confirm).toHaveBeenLastCalledWith("candidate-aster", corrected.appId);
  });

  it("previews saved artwork and shows empty slots without leaving game details", async () => {
    const user = userEvent.setup();
    const official = mockOfficialArtwork("candidate-aster", "Aster");
    const artwork = {
      ...official,
      choices: official.choices.filter(({ category }) => category === "hero"),
    };
    render(<LibraryScreen api={createTestApi({ listCandidateArtwork: async () => [artwork] })} />);

    const inspector = await openInspector(user, "Aster");
    const preview = await within(inspector).findByRole("button", {
      name: "View saved artwork",
    });
    await user.click(preview);
    const dialog = screen.getByRole("dialog", { name: "Saved artwork" });
    expect(within(dialog).getByRole("img", { name: "Hero artwork" })).toBeInTheDocument();
    expect(within(dialog).getAllByText("Not saved")).toHaveLength(4);
    await user.keyboard("{Escape}");
    expect(dialog).not.toBeInTheDocument();
    expect(inspector).toBeInTheDocument();
    expect(preview).toHaveFocus();
  });

  it("applies official artwork to selected games and reports the rest", async () => {
    const user = userEvent.setup();
    const aster = mockOfficialArtwork("candidate-aster", "Aster");
    const lanternfall = mockOfficialArtwork("candidate-lanternfall", "Lanternfall");
    const applied: CandidateArtwork[] = [];
    let finishAster!: () => void;
    const firstRequest = new Promise<void>((resolve) => {
      finishAster = resolve;
    });
    const applyOfficialArtwork = vi.fn(async (candidateId: string) => {
      if (candidateId === "candidate-aster") {
        await firstRequest;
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
    await user.click(screen.getByRole("button", { name: "Apply official artwork" }));

    const dialog = screen.getByRole("dialog", {
      name: "Apply official artwork",
    });
    await user.click(within(dialog).getByRole("button", { name: "Apply to 2 games" }));
    const [first, second] = within(dialog).getAllByRole("listitem");
    expect(first).toHaveTextContent("AsterFetching artwork");
    expect(second).toHaveTextContent("LanternfallWaiting");
    expect(within(dialog).getByRole("progressbar", { name: "Artwork progress" })).toHaveAttribute(
      "aria-valuetext",
      "0 of 2 checked",
    );
    await user.keyboard("{Escape}");
    expect(dialog).toBeVisible();
    finishAster();
    await waitFor(() => expect(applyOfficialArtwork).toHaveBeenCalledTimes(2));
    expect(applyOfficialArtwork).toHaveBeenNthCalledWith(1, "candidate-aster", "Aster");
    expect(applyOfficialArtwork).toHaveBeenNthCalledWith(2, "candidate-lanternfall", "Lanternfall");
    expect(
      await within(dialog).findByText("2 of 2 saved · 0 need a match · 0 failed"),
    ).toBeInTheDocument();
    expect(within(dialog).getAllByText("Artwork saved")).toHaveLength(2);
    await user.click(within(dialog).getByRole("button", { name: "Done" }));
    expect(dialog).not.toBeInTheDocument();
    expect(screen.queryByText(/2 of 2 saved|Applying artwork/)).not.toBeInTheDocument();
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Apply official artwork" })).toHaveFocus(),
    );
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
    await user.click(screen.getByRole("button", { name: "Apply official artwork" }));
    await user.click(screen.getByRole("button", { name: "Apply to 1 game" }));

    expect(await screen.findByText("0 of 1 saved · 1 need a match · 0 failed")).toBeInTheDocument();
    const recovery = screen.getByRole("button", {
      name: "Steam official artwork for Aster",
    });
    await user.click(recovery);
    const chooser = screen.getByRole("dialog", { name: "Choose Steam match" });
    expect(within(chooser).getByRole("button", { name: /App ID 1145360/ })).toBeVisible();
    expect(applyOfficialArtwork).toHaveBeenCalledTimes(1);
    await user.keyboard("{Escape}");
    await waitFor(() => expect(recovery).toHaveFocus());
    expect(screen.getByText("Needs a Steam match")).toBeVisible();
  });

  it("recovers a failed row by searching for another name and confirming only that game", async () => {
    const user = userEvent.setup();
    const match = {
      appId: 1145360,
      name: "Aster Steam Title",
      score: 1,
      reason: "Exact title",
    };
    const applyOfficialArtwork = vi.fn(async (id: string, title: string, review?: boolean) => {
      if (review)
        return {
          kind: "needsMatch" as const,
          candidates: title === match.name ? [match] : [],
        };
      if (title !== match.name) throw new Error("Store request timed out.");
      return {
        kind: "applied" as const,
        artworks: [mockOfficialArtwork(id, title)],
      };
    });
    const api = createTestApi({ applyOfficialArtwork });
    const confirm = vi.spyOn(api, "steamConfirmMatch");
    const save = vi.spyOn(api, "updateCandidate");
    render(<LibraryScreen api={api} />);

    await screen.findByRole("article", { name: "Aster" });
    await user.click(screen.getByRole("button", { name: "Select games" }));
    await user.click(screen.getByRole("checkbox", { name: "Select Aster" }));
    await user.click(screen.getByRole("button", { name: "Apply official artwork" }));
    await user.click(screen.getByRole("button", { name: "Apply to 1 game" }));
    expect(await screen.findByText("Store request timed out.")).toBeVisible();
    await user.click(screen.getByRole("button", { name: "Steam official artwork for Aster" }));
    const chooser = screen.getByRole("dialog", { name: "Choose Steam match" });
    await within(chooser).findByText("No plausible Steam matches were found.");
    const field = within(chooser).getByRole("searchbox", {
      name: "Search Steam by game name",
    });
    expect(field).toHaveValue("Aster");
    expect(field).toHaveFocus();
    await user.clear(field);
    await user.type(field, match.name);
    await user.click(within(chooser).getByRole("button", { name: "Search" }));
    expect(confirm).not.toHaveBeenCalled();
    await user.click(await within(chooser).findByRole("button", { name: /App ID 1145360/ }));

    expect(await screen.findByText("1 of 1 saved · 0 need a match · 0 failed")).toBeVisible();
    expect(chooser).not.toBeInTheDocument();
    expect(
      within(screen.getByRole("list", { name: "Game artwork status" })).getByText(match.name),
    ).toBeVisible();
    expect(applyOfficialArtwork).toHaveBeenCalledTimes(4);
    expect(applyOfficialArtwork).toHaveBeenNthCalledWith(
      3,
      "candidate-aster",
      match.name,
      true,
      true,
    );
    expect(applyOfficialArtwork).toHaveBeenLastCalledWith(
      "candidate-aster",
      match.name,
      false,
      true,
    );
    expect(confirm).toHaveBeenCalledExactlyOnceWith("candidate-aster", match.appId);
    expect(save).toHaveBeenCalledWith(
      expect.objectContaining({ id: "candidate-aster", title: match.name }),
    );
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
    expect(await within(inspector).findByText("5 images saved · Steam Store")).toBeInTheDocument();
    await user.click(within(inspector).getByRole("button", { name: "Delete artwork" }));

    await waitFor(() => expect(clearCandidateArtwork).toHaveBeenCalledWith("candidate-aster"));
    expect(
      await within(screen.getByRole("dialog", { name: "Game details" })).findByText(
        "No artwork saved yet.",
      ),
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

    render(<LibraryScreen api={createTestApi({ applyOfficialArtwork, steamConfirmMatch })} />);

    const inspector = await openInspector(user, "Aster");
    await user.click(within(inspector).getByRole("button", { name: "Use official artwork" }));

    const chooser = await screen.findByRole("dialog", {
      name: "Choose Steam match",
    });
    await user.click(within(chooser).getByRole("button", { name: /App ID 1145360/ }));

    await waitFor(() => expect(steamConfirmMatch).toHaveBeenCalledWith("candidate-aster", 1145360));
    expect(applyOfficialArtwork).toHaveBeenCalledTimes(2);
    expect(
      await within(screen.getByRole("dialog", { name: "Game details" })).findByText(
        "5 images saved · Steam Store",
      ),
    ).toBeInTheDocument();
  });

  it("shows the discovery report and saves installation decisions", async () => {
    const user = userEvent.setup();
    const updateInstallation = vi.fn(async () => mockLibrary);
    render(<LibraryScreen api={createTestApi({ updateInstallation })} />);

    await screen.findByRole("article", { name: "Aster" });
    await user.click(screen.getByRole("button", { name: "More library actions" }));
    await user.click(screen.getByRole("menuitem", { name: "Discovery report" }));

    expect(screen.getByRole("heading", { name: "Discovery report" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { level: 3, name: "Aster" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { level: 3, name: "Lanternfall" })).toBeInTheDocument();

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
});
