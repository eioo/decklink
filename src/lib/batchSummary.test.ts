import { describe, expect, it } from "vitest";
import { formatBatchSummary, formatNamedBatchItems } from "./batchSummary";

describe("formatBatchSummary", () => {
  it("formats completed counts with singular and plural games", () => {
    expect(formatBatchSummary({ action: "Added", completed: 2, total: 3 })).toBe(
      "Added 2 of 3 games.",
    );
    expect(
      formatBatchSummary({
        action: "Updated artwork for",
        completed: 1,
        total: 1,
      }),
    ).toBe("Updated artwork for 1 of 1 game.");
  });

  it("keeps detail lines before warning and failure counts", () => {
    expect(
      formatBatchSummary({
        action: "Added",
        completed: 2,
        total: 3,
        extra: ["Artwork applied to 1 of 2 games."],
        warnings: 1,
        failed: 1,
      }),
    ).toBe("Added 2 of 3 games. Artwork applied to 1 of 2 games. 1 with warnings. 1 failed.");
  });

  it("supports summaries without an of-total clause", () => {
    expect(
      formatBatchSummary({
        action: "Applied official artwork to",
        completed: 3,
        total: 3,
        includeTotal: false,
      }),
    ).toBe("Applied official artwork to 3 games.");
  });
});

describe("formatNamedBatchItems", () => {
  it("truncates long name lists after three items", () => {
    expect(formatNamedBatchItems("Failed", ["A", "B", "C", "D"])).toBe(
      "Failed: A, B, C and 1 more.",
    );
  });

  it("omits empty summaries", () => {
    expect(formatNamedBatchItems("Needs a Steam match", [])).toBeNull();
  });
});
