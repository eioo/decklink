import { describe, expect, it } from "vitest";
import {
  engineLabel,
  kindLabel,
  roleLabel,
  statusMeta,
} from "./libraryPresentation";

describe("library presentation labels", () => {
  it("uses one engine label for the discovery report and library cards", () => {
    expect(engineLabel.unreal).toBe("Unreal");
    expect(engineLabel["mono-game"]).toBe("MonoGame");
    expect(engineLabel.unknown).toBe("Unknown engine");
  });

  it("uses the concise role labels from the library filters", () => {
    expect(roleLabel["bootstrap-launcher"]).toBe("Bootstrap");
    expect(roleLabel["game-launcher"]).toBe("Launcher");
    expect(roleLabel["alternative-edition"]).toBe("Alternative");
    expect(roleLabel["dedicated-server"]).toBe("Server");
    expect(roleLabel.unknown).toBe("Unknown role");
  });

  it("covers every executable kind and candidate status", () => {
    expect(kindLabel).toEqual({
      "windows-pe": "Windows",
      "linux-elf": "Linux",
      appimage: "AppImage",
      script: "Script",
    });
    expect(statusMeta.discovered.label).toBe("Not imported");
    expect(statusMeta["in-steam"].label).toBe("In Steam");
    expect(statusMeta.conflict.label).toBe("Needs review");
    expect(statusMeta.unavailable.label).toBe("Unavailable");
  });
});
