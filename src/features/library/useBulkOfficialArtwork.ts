import { useState } from "react";
import {
  formatBatchSummary,
  formatNamedBatchItems,
} from "../../lib/batchSummary";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import type { CandidateArtwork } from "../../types/artwork";
import type { Candidate } from "../../types/library";

export type ArtworkProgress = {
  completed: number;
  total: number;
};

/**
 * Applies official artwork to every selected game, preserving the existing
 * per-game success, ambiguity and failure reporting.
 */
export function useBulkOfficialArtwork(
  api: DeckLinkApi,
  onArtworkSaved: (artworks: CandidateArtwork[]) => void,
) {
  const [applyingArtwork, setApplyingArtwork] = useState(false);
  const [artworkProgress, setArtworkProgress] =
    useState<ArtworkProgress | null>(null);
  const [artworkMessage, setArtworkMessage] = useState<string | null>(null);

  async function applyOfficialArtwork(targets: readonly Candidate[]) {
    if (targets.length === 0) {
      return;
    }

    setApplyingArtwork(true);
    setArtworkMessage(null);
    setArtworkProgress({ completed: 0, total: targets.length });
    let applied = 0;
    let latest: CandidateArtwork[] | null = null;
    const ambiguous: string[] = [];
    const failed: string[] = [];

    for (let index = 0; index < targets.length; index += 1) {
      const candidate = targets[index];
      try {
        const outcome = await api.applyOfficialArtwork(
          candidate.id,
          candidate.title,
        );
        if (outcome.kind === "applied") {
          applied += 1;
          latest = outcome.artworks;
        } else {
          ambiguous.push(candidate.title);
        }
      } catch {
        failed.push(candidate.title);
      }
      setArtworkProgress({
        completed: index + 1,
        total: targets.length,
      });
    }

    if (latest) {
      onArtworkSaved(latest);
    }

    const parts = [
      applied === 0
        ? "No official artwork was applied."
        : formatBatchSummary({
            action: "Applied official artwork to",
            completed: applied,
            total: targets.length,
            includeTotal: applied !== targets.length,
          }),
    ];
    const ambiguousSummary = formatNamedBatchItems(
      "Needs a Steam match",
      ambiguous,
    );
    if (ambiguousSummary) {
      parts.push(ambiguousSummary);
    }
    const failedSummary = formatNamedBatchItems("Failed", failed);
    if (failedSummary) {
      parts.push(failedSummary);
    }
    setArtworkMessage(parts.join(" "));
    setApplyingArtwork(false);
    setArtworkProgress(null);
  }

  return {
    applyingArtwork,
    artworkProgress,
    artworkMessage,
    applyOfficialArtwork,
    clearArtworkMessage: () => setArtworkMessage(null),
  };
}
