import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { mockLibrary } from "../../lib/ipc/mockLibrary";
import { InstallationDecision } from "./InstallationDecision";

const installation = mockLibrary.installations![0]!;

function renderDecision(onSave = vi.fn(async () => undefined)) {
  render(
    <InstallationDecision
      installation={installation}
      candidates={mockLibrary.candidates}
      shortcutMatches={[]}
      onSave={onSave}
      onValidate={vi.fn(async () => [])}
    />,
  );
  return onSave;
}

describe("InstallationDecision", () => {
  it("rejects non-numeric App IDs without saving NaN", async () => {
    const user = userEvent.setup();
    const onSave = renderDecision();

    const appId = screen.getByLabelText("Local App ID");
    await user.clear(appId);
    await user.type(appId, "1145360x");
    await user.click(screen.getByRole("button", { name: "Save decisions" }));

    expect(onSave).not.toHaveBeenCalled();
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Enter a numeric local App ID.",
    );
  });

  it("shows the message from an object-shaped save failure", async () => {
    const user = userEvent.setup();
    const onSave = vi.fn(async () => {
      throw { message: "Steam is read-only" };
    });
    renderDecision(onSave);

    await user.click(screen.getByRole("button", { name: "Save decisions" }));

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Steam is read-only",
    );
  });
});
