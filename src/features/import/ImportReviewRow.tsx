import { GameCover } from "../../components/GameCover";
import { kindLabel } from "../../lib/libraryPresentation";
import { shortcutNeedsUpdate } from "./draft";
import { ImportState } from "./ImportState";
import type { ImportOutcome } from "./outcomes";
import type { ReviewItem } from "./useImportReview";

export function ImportReviewRow({
  item,
  outcome,
}: {
  item: ReviewItem;
  outcome?: ImportOutcome;
}) {
  const { candidate, duplicate, artwork } = item;
  const updateReady =
    duplicate?.kind === "executable" &&
    duplicate.shortcut !== null &&
    (shortcutNeedsUpdate(candidate, duplicate.shortcut) ||
      (artwork !== undefined && artwork.choices.length > 0));

  return (
    <li className="px-3 py-2.5">
      <div className="flex items-center gap-3">
        <div className="w-8 shrink-0 overflow-hidden rounded border border-line bg-sunken">
          <GameCover candidate={candidate} artwork={artwork} compact />
        </div>
        <div className="min-w-0 flex-1">
          <p className="truncate text-[13px] font-medium text-fg">
            {candidate.title}
          </p>
          <p className="mt-0.5 flex flex-wrap items-center gap-x-1.5 text-[11px] text-fg-faint">
            <span>{kindLabel[candidate.kind]}</span>
            {candidate.kind === "windows-pe" &&
            candidate.compatibilityTool ? (
              <>
                <span aria-hidden="true">·</span>
                <span>Compatibility selected</span>
              </>
            ) : null}
          </p>
        </div>
        <ImportState
          duplicate={duplicate}
          outcome={outcome}
          updateReady={updateReady}
        />
      </div>
      {outcome?.state === "failed" ||
      outcome?.state === "updateFailed" ||
      outcome?.state === "artworkFailed" ? (
        <p className="mt-1.5 text-[11px] leading-relaxed text-danger">
          {outcome.message}
        </p>
      ) : null}
    </li>
  );
}
