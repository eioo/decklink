import { useState } from "react";
import { errorMessage } from "../../lib/errors";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import type { CandidateArtwork } from "../../types/artwork";
import type { Candidate } from "../../types/library";
import type { SteamCandidate } from "../../types/steam";

export type ArtworkResult = { candidate: Candidate } & (
  | { status: "queued" | "fetching" }
  | { status: "saved"; detail?: string }
  | { status: "needsMatch"; matches: SteamCandidate[]; detail?: string }
  | { status: "failed"; detail: string }
);

export function useBulkOfficialArtwork(
  api: DeckLinkApi,
  onArtworkSaved: (artworks: CandidateArtwork[]) => void,
) {
  const [results, setResults] = useState<ArtworkResult[]>([]);
  const running = results.some(({ status }) => status === "queued" || status === "fetching");

  function updateResult(result: ArtworkResult) {
    setResults((current) =>
      current.map((row) => (row.candidate.id === result.candidate.id ? result : row)),
    );
  }

  async function apply(targets: readonly Candidate[]) {
    if (results.length || !targets.length) return;
    setResults(targets.map((candidate) => ({ candidate, status: "queued" })));
    for (const candidate of targets) {
      updateResult({ candidate, status: "fetching" });
      try {
        const outcome = await api.applyOfficialArtwork(candidate.id, candidate.title);
        if (outcome.kind === "applied") {
          onArtworkSaved(outcome.artworks);
          updateResult({ candidate, status: "saved" });
        } else {
          updateResult({
            candidate,
            status: "needsMatch",
            matches: outcome.candidates,
            detail: outcome.error,
          });
        }
      } catch (caught) {
        updateResult({
          candidate,
          status: "failed",
          detail: errorMessage(caught, "Could not load official artwork."),
        });
      }
    }
  }

  return { results, running, apply, updateResult };
}
