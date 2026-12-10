import { describe, expect, expectTypeOf, it } from "vitest";
import type { LibrarySnapshot, SteamTarget } from "./library";
import type { ShortcutDraft, SteamTargetSelection } from "./steam";

describe("wire type contracts", () => {
  it("uses one shortcut draft shape for live and offline writes", () => {
    expectTypeOf<ShortcutDraft>().toEqualTypeOf<{
      name: string;
      executable: string;
      startDir: string;
      launchOptions: string;
      compatibilityTool: string;
      candidateId?: string;
      updateExisting?: boolean;
    }>();

    const draft: ShortcutDraft = {
      name: "Aster",
      executable: "/games/Aster/Aster.exe",
      startDir: "/games/Aster",
      launchOptions: "",
      compatibilityTool: "proton_9",
      candidateId: "candidate-aster",
    };
    expect(draft.compatibilityTool).toBe("proton_9");
  });

  it("builds the library target on the shared Steam selection", () => {
    expectTypeOf<SteamTarget>().toMatchTypeOf<SteamTargetSelection>();
    expectTypeOf<SteamTarget["confirmed"]>().toEqualTypeOf<boolean>();

    const selection: SteamTargetSelection = {
      installationId: "mock-native",
      accountId: "preview",
      label: "Preview target",
    };
    const target: SteamTarget = { ...selection, confirmed: true };
    const library: Pick<LibrarySnapshot, "target"> = { target };

    expect(library.target).toEqual({ ...selection, confirmed: true });
  });
});
