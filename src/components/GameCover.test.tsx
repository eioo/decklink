import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { fallbackToneIndex } from "../lib/coverFallback";
import type { Candidate } from "../types/library";
import { GameCover } from "./GameCover";

const candidate: Candidate = {
  id: "candidate-long",
  rootId: "root",
  title: "A Very Long Title With Ånd Ünicode",
  executable: "/games/long/game.exe",
  workingDirectory: "/games/long",
  kind: "windows-pe",
  reasons: [],
  status: "discovered",
  launchOptions: "",
  compatibilityTool: null,
  manual: false,
};

describe("GameCover", () => {
  it("draws a deterministic title fallback when artwork is missing", () => {
    const { container } = render(<GameCover candidate={candidate} />);
    const fallback = container.querySelector(
      "[data-cover-state='missing']",
    );

    expect(fallback).toBeInTheDocument();
    expect(fallback).toHaveTextContent(candidate.title);
    expect(fallback?.className).toContain(
      `bg-cover-${fallbackToneIndex(candidate.title) + 1}`,
    );
  });

  it("distinguishes loading artwork from missing artwork", () => {
    const { container } = render(
      <GameCover candidate={candidate} loading />,
    );

    expect(
      container.querySelector("[data-cover-state='loading']"),
    ).toBeInTheDocument();
    expect(
      screen.queryByText(candidate.title),
    ).not.toBeInTheDocument();
  });

  it("uses the cached thumbnail in compact list rows", () => {
    const { container } = render(
      <GameCover
        candidate={candidate}
        compact
        artwork={{
          candidateId: candidate.id,
          game: {
            id: 1,
            name: candidate.title,
            releaseDate: null,
            types: [],
            verified: true,
          },
          choices: [
            {
              category: "portrait",
              asset: {
                id: 1,
                score: 1,
                style: "official",
                width: 600,
                height: 900,
                mime: "image/png",
                url: "https://example.test/full.png",
                thumbUrl: "https://example.test/thumb.png",
                author: null,
              },
            },
          ],
        }}
      />,
    );

    const image = container.querySelector("img");
    expect(image?.getAttribute("src")).toBe("https://example.test/thumb.png");
    expect(image?.getAttribute("loading")).toBe("lazy");
  });
});
