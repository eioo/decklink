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

const alternate: Candidate = {
  ...candidate,
  id: "candidate-aster-alt",
  title: "Aster Alt",
  executable: "/games/Aster/AsterAlt.exe",
  recommended: false,
};

const sharedProps = {
  candidate,
  targets: [candidate, alternate],
  selected: false,
  onToggle: vi.fn(),
  onTargetChange: vi.fn(),
  onEdit: vi.fn(),
};

describe("shared library item presentation", () => {
  it("renders card metadata, launch target and edit action once", () => {
    render(<LibraryCard {...sharedProps} />);

    const card = screen.getByRole("article", { name: "Aster" });
    expect(within(card).getByText("New")).toBeInTheDocument();
    expect(within(card).getByText("Native")).toBeInTheDocument();
    expect(within(card).getAllByText("Windows")).toHaveLength(2);
    expect(within(card).getByText("Recommended")).toBeInTheDocument();
    expect(
      within(card).getByLabelText("Launch target for Aster"),
    ).toBeInTheDocument();
    expect(
      within(card).getByRole("button", { name: "Edit Aster" }),
    ).toBeInTheDocument();
  });

  it("renders row metadata, launch target and edit action once", () => {
    render(
      <ul>
        <LibraryRow {...sharedProps} />
      </ul>,
    );

    const row = screen.getByRole("listitem");
    expect(within(row).getByText("Windows")).toBeInTheDocument();
    expect(within(row).getByText("Native")).toBeInTheDocument();
    expect(within(row).getByText("New")).toBeInTheDocument();
    expect(within(row).getByText("Recommended")).toBeInTheDocument();
    expect(
      within(row).getByLabelText("Launch target for Aster"),
    ).toBeInTheDocument();
    expect(
      within(row).getByRole("button", { name: "Edit Aster" }),
    ).toBeInTheDocument();
  });
});
