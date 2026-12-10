import { render, screen, within } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { Candidate } from "../../types/library";
import { LibraryCard } from "./LibraryCard";
import { LibraryRow } from "./LibraryRow";

const candidate: Candidate = {
  id: "candidate-aster",
  rootId: "root-games",
  installationId: "aster",
  role: "game-binary",
  engine: "native",
  recommended: true,
  title: "Aster",
  executable: "/games/Aster/Aster.exe",
  workingDirectory: "/games/Aster",
  kind: "windows-pe",
  reasons: [],
  status: "discovered",
  launchOptions: "",
  compatibilityTool: null,
  manual: false,
};

const sharedProps = {
  candidate,
  selected: false,
  onOpen: vi.fn(),
  onToggle: vi.fn(),
};

describe("shared library item presentation", () => {
  it("renders an artwork-first card without persistent editing controls", () => {
    render(<LibraryCard {...sharedProps} />);

    const card = screen.getByRole("article", { name: "Aster" });
    expect(
      within(card).getByRole("button", { name: "Open details for Aster" }),
    ).toBeInTheDocument();
    expect(within(card).getByText("Not imported")).toBeInTheDocument();
    expect(within(card).queryByText("Native")).not.toBeInTheDocument();
    expect(within(card).queryByText("Recommended")).not.toBeInTheDocument();
    expect(
      within(card).queryByRole("checkbox", { name: "Select Aster" }),
    ).not.toBeInTheDocument();
    expect(
      within(card).queryByLabelText("Launch target for Aster"),
    ).not.toBeInTheDocument();
  });

  it("shows selection controls only in selection mode", () => {
    render(<LibraryCard {...sharedProps} selectionMode />);

    const card = screen.getByRole("article", { name: "Aster" });
    expect(
      within(card).getByRole("checkbox", { name: "Select Aster" }),
    ).toBeInTheDocument();
    expect(
      within(card).getByRole("button", { name: "Select Aster" }),
    ).toBeInTheDocument();
  });

  it("renders an aligned list row with the same action", () => {
    render(
      <ul>
        <LibraryRow {...sharedProps} />
      </ul>,
    );

    const row = screen.getByRole("listitem");
    expect(
      within(row).getByRole("button", { name: "Open details for Aster" }),
    ).toBeInTheDocument();
    expect(within(row).getByText("Not imported")).toBeInTheDocument();
    expect(within(row).getByText("Windows")).toBeInTheDocument();
    expect(within(row).queryByText("Recommended")).not.toBeInTheDocument();
    expect(
      within(row).queryByRole("checkbox", { name: "Select Aster" }),
    ).not.toBeInTheDocument();
  });
});
