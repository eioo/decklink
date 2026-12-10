import { Button } from "../../components/Button";
import { GameCover } from "../../components/GameCover";
import { Icon, type IconName } from "../../components/Icon";
import { ProgressBar } from "../../components/ProgressBar";
import type { CandidateArtwork } from "../../types/artwork";
import type { Candidate } from "../../types/library";
import type { ArtworkResult } from "./useBulkOfficialArtwork";

const states: Record<ArtworkResult["status"], { label: string; icon: IconName; tone: string }> = {
  queued: { label: "Waiting", icon: "image", tone: "text-fg-muted" },
  fetching: { label: "Fetching artwork", icon: "refresh", tone: "text-accent" },
  saved: { label: "Artwork saved", icon: "check", tone: "text-success" },
  needsMatch: {
    label: "Needs a Steam match",
    icon: "link",
    tone: "text-warning",
  },
  failed: { label: "Failed", icon: "warning", tone: "text-danger" },
};

export function BulkArtworkResults({
  results,
  running,
  artworkByCandidateId,
  onResolve,
  onChooseGrid,
}: {
  results: ArtworkResult[];
  running: boolean;
  artworkByCandidateId: ReadonlyMap<string, CandidateArtwork>;
  onResolve: (result: ArtworkResult, trigger: HTMLButtonElement) => void;
  onChooseGrid: (candidate: Candidate, trigger: HTMLButtonElement) => void;
}) {
  const total = results.length;
  const saved = results.filter(({ status }) => status === "saved").length;
  const needsMatch = results.filter(({ status }) => status === "needsMatch").length;
  const failed = results.filter(({ status }) => status === "failed").length;
  const completed = saved + needsMatch + failed;
  return (
    <>
      <div className="shrink-0 space-y-2 px-5 py-3">
        <div className="flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1 text-sm tabular-nums">
          <p role="status" className="font-medium text-fg">
            {running
              ? "Fetching official artwork…"
              : `${saved} of ${total} saved · ${needsMatch} need a match · ${failed} failed`}
          </p>
          {running ? (
            <p className="text-xs text-fg-muted">
              {completed} of {total} checked
            </p>
          ) : null}
        </div>
        {running ? (
          <ProgressBar
            label="Artwork progress"
            value={completed}
            max={total}
            valueText={`${completed} of ${total} checked`}
          />
        ) : null}
      </div>
      <ul
        tabIndex={0}
        aria-label="Game artwork status"
        className="min-h-0 overflow-y-auto overscroll-contain divide-y divide-line-subtle border-y border-line-subtle bg-surface"
      >
        {results.map((result) => {
          const { candidate, status } = result;
          const { label, icon, tone } = states[status];
          return (
            <li key={candidate.id} className="flex min-h-16 flex-wrap items-center gap-3 px-5 py-2">
              <GameCover
                candidate={candidate}
                artwork={artworkByCandidateId.get(candidate.id)}
                compact
                allowOtherArtwork
                className="max-w-8 shrink-0 rounded-sm"
              />
              <div className="min-w-0 flex-1">
                <p className="text-sm font-medium break-words text-fg">{candidate.title}</p>
                <p className={`flex items-center gap-1.5 text-xs ${tone}`}>
                  <Icon name={icon} className="size-3.5 shrink-0" />
                  {label}
                </p>
                {"detail" in result && result.detail ? (
                  <p className="mt-0.5 text-xs break-words text-fg-muted">{result.detail}</p>
                ) : null}
              </div>
              {!running ? (
                <div className="ml-auto flex flex-wrap justify-end gap-2">
                  <Button
                    aria-label={`Steam official artwork for ${candidate.title}`}
                    onClick={(event) => onResolve(result, event.currentTarget)}
                  >
                    Steam official
                  </Button>
                  <Button
                    aria-label={`Choose SteamGridDB artwork for ${candidate.title}`}
                    onClick={(event) => onChooseGrid(candidate, event.currentTarget)}
                  >
                    SteamGridDB
                  </Button>
                </div>
              ) : null}
            </li>
          );
        })}
      </ul>
    </>
  );
}
