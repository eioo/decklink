import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ComponentProps } from "react";
import { describe, expect, it } from "vitest";
import { mockOfficialArtwork } from "../../lib/ipc/mockArtwork";
import { createTestApi } from "../../test/api";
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

describe("LibraryScreen import review", () => {
  it("opens the review with the selected games and their saved artwork", async () => {
    const user = userEvent.setup();
    const artwork = mockOfficialArtwork("candidate-aster", "Aster");

    render(
      <LibraryScreen
        api={createTestApi({
          listCandidateArtwork: async () => [artwork],
        })}
      />,
    );

    await screen.findByText("Aster");
    await user.click(screen.getByRole("checkbox", { name: "Select Aster" }));
    await user.click(screen.getByRole("button", { name: "Review import" }));

    expect(
      await screen.findByRole("dialog", { name: "Review import" }),
    ).toBeInTheDocument();
    expect(screen.queryByText(/Artwork:/)).not.toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Add 1 game to Steam" }),
    ).toBeInTheDocument();
  });
});
