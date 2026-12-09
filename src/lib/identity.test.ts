import { describe, expect, it } from "vitest";
import fixtureText from "../test/fixtures/identity-keys.json?raw";
import { executableKey, titleKey } from "./identity";

type Case = {
  input: string;
  expected: string;
};

type Fixture = {
  executables: Case[];
  titles: Case[];
  distinctExecutables: string[];
  distinctTitles: string[];
};

const fixture = JSON.parse(fixtureText) as Fixture;

describe("identity keys", () => {
  it.each(fixture.executables)("executable %j", ({ input, expected }) => {
    expect(executableKey(input)).toBe(expected);
  });

  it.each(fixture.titles)("title %j", ({ input, expected }) => {
    expect(titleKey(input)).toBe(expected);
  });

  it("keeps different paths and titles apart", () => {
    const executables = fixture.distinctExecutables.map(executableKey);
    const titles = fixture.distinctTitles.map(titleKey);
    expect(executables[0]).not.toBe(executables[1]);
    expect(titles[0]).not.toBe(titles[1]);
  });

  it("strips one quote pair and preserves internal punctuation", () => {
    expect(executableKey('""/games/game""')).toBe('"/games/game"');
    expect(titleKey("  Game: Part 2!  ")).toBe("game: part 2!");
    expect(titleKey("ÜNÏCODE QUEST")).toBe("ünïcode quest");
  });
});
