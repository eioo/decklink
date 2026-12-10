import { useMemo, useState } from "react";
import { errorMessage } from "../../lib/errors";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import type { OfflineImportPlan } from "../../types/steam";
import { importDraft } from "./draft";
import type { ImportOutcome } from "./outcomes";
import { executeOfflineImport } from "./runOfflineImport";
import type { ReviewItem, ReviewMode } from "./useImportReview";

// Shortcut creation stays sequential so Steam's shortcut list and duplicate
// checks remain consistent. Artwork is independent per App ID and can download
// and apply with a small bound.
const ARTWORK_CONCURRENCY = 3;

function createLimiter(limit: number) {
  let active = 0;
  const waiting: Array<() => void> = [];

  return async function run<T>(task: () => Promise<T>): Promise<T> {
    if (active >= limit) {
      await new Promise<void>((resolve) => waiting.push(resolve));
    } else {
      active += 1;
    }

    try {
      return await task();
    } finally {
      const next = waiting.shift();
      if (next) {
        next();
      } else {
        active -= 1;
      }
    }
  };
}

type UseImportRunnerArgs = {
  api: DeckLinkApi;
  items: ReviewItem[];
  reviewMode: ReviewMode;
  offlinePlan: OfflineImportPlan | null;
  setOfflinePlan: (plan: OfflineImportPlan) => void;
  canCreate: boolean;
  canUpdateArtwork: boolean;
  canPlanOffline: boolean;
  checking: boolean;
  checkError: string | null;
  planWarnings: string[];
  onImported: (ids: ReadonlySet<string>) => void;
};

export function useImportRunner({
  api,
  items,
  reviewMode,
  offlinePlan,
  setOfflinePlan,
  canCreate,
  canUpdateArtwork,
  canPlanOffline,
  checking,
  checkError,
  planWarnings,
  onImported,
}: UseImportRunnerArgs) {
  const [outcomes, setOutcomes] = useState<Record<string, ImportOutcome>>({});
  const [importing, setImporting] = useState(false);
  const [artworkUpdating, setArtworkUpdating] = useState(false);
  const [progress, setProgress] = useState<{
    completed: number;
    total: number;
  } | null>(null);
  const [summary, setSummary] = useState<string | null>(null);

  const busy = importing || artworkUpdating;
  const failedIds = useMemo(
    () =>
      Object.entries(outcomes)
        .filter(([, outcome]) => outcome.state === "failed")
        .map(([id]) => id),
    [outcomes],
  );
  const hasCompleted = Object.values(outcomes).some(
    (outcome) => outcome.state !== "importing",
  );
  const readyToImport =
    (canCreate || (canPlanOffline && offlinePlan !== null)) &&
    !checking &&
    checkError === null &&
    !busy;
  const readyToUpdateArtwork =
    canUpdateArtwork && !checking && checkError === null && !busy;
  const artworkDuplicateIds = useMemo(
    () =>
      reviewMode === "live"
        ? items
            .filter(
              (item) =>
                item.duplicate?.kind === "executable" &&
                item.duplicate.shortcut !== null &&
                item.artwork !== undefined &&
                item.artwork.choices.length > 0 &&
                outcomes[item.candidate.id]?.state !== "artworkUpdated",
            )
            .map((item) => item.candidate.id)
        : [],
    [items, outcomes, reviewMode],
  );
  const uniqueWarnings = useMemo(() => {
    const seen = new Set(planWarnings);
    const warnings = [...planWarnings];
    const add = (warning: string) => {
      if (!seen.has(warning)) {
        seen.add(warning);
        warnings.push(warning);
      }
    };
    for (const outcome of Object.values(outcomes)) {
      if (
        outcome.state !== "added" &&
        outcome.state !== "addedWithWarnings" &&
        outcome.state !== "artworkUpdated"
      ) {
        continue;
      }
      for (const warning of outcome.warnings) {
        add(warning);
      }
    }
    return warnings;
  }, [outcomes, planWarnings]);

  async function runOfflineImport(targetIds: string[]) {
    await executeOfflineImport({
      api,
      items,
      targetIds,
      setOfflinePlan,
      setOutcomes,
      setProgress,
      setImporting,
      setSummary,
      onImported,
    });
  }

  async function runImport(targetIds: string[]) {
    if (!readyToImport || targetIds.length === 0) {
      return;
    }
    if (reviewMode === "offline") {
      await runOfflineImport(targetIds);
      return;
    }

    setImporting(true);
    setSummary(null);
    const total = targetIds.length;
    let completed = 0;
    setProgress({ completed, total });
    const imported: string[] = [];
    let added = 0;
    let warnings = 0;
    let failed = 0;
    let artworkGames = 0;
    let artworkApplied = 0;
    const limitArtwork = createLimiter(ARTWORK_CONCURRENCY);
    const artworkTasks: Promise<void>[] = [];

    function finishCompleted() {
      completed += 1;
      setProgress({ completed, total });
    }

    function finishWithoutArtwork(
      id: string,
      appId: number,
      itemWarnings: string[],
      verified: boolean,
    ) {
      if (verified && itemWarnings.length === 0) {
        added += 1;
        setOutcomes((previous) => ({
          ...previous,
          [id]: { state: "added", appId, warnings: [] },
        }));
      } else {
        warnings += 1;
        setOutcomes((previous) => ({
          ...previous,
          [id]: {
            state: "addedWithWarnings",
            appId,
            warnings: itemWarnings,
          },
        }));
      }
      finishCompleted();
    }

    async function applyArtworkAndFinish(
      id: string,
      appId: number,
      itemWarnings: string[],
      shortcutVerified: boolean,
    ) {
      let artworkVerified: boolean;
      try {
        const artwork = await limitArtwork(() =>
          api.applyLiveArtwork(id, appId, true),
        );
        artworkVerified = artwork.verified;
        if (artwork.applied.length > 0) {
          artworkApplied += 1;
        } else {
          artworkVerified = false;
          itemWarnings.push("Steam did not confirm any artwork.");
        }
        itemWarnings.push(...artwork.warnings);
        for (const failure of artwork.failed) {
          itemWarnings.push(`${failure.category} artwork: ${failure.message}`);
        }
      } catch (caught) {
        artworkVerified = false;
        itemWarnings.push(
          errorMessage(caught, "Artwork could not be applied."),
        );
      }

      if (shortcutVerified && artworkVerified && itemWarnings.length === 0) {
        added += 1;
        setOutcomes((previous) => ({
          ...previous,
          [id]: { state: "added", appId, warnings: [] },
        }));
      } else {
        warnings += 1;
        setOutcomes((previous) => ({
          ...previous,
          [id]: {
            state: "addedWithWarnings",
            appId,
            warnings: itemWarnings,
          },
        }));
      }
      finishCompleted();
    }

    for (const id of targetIds) {
      const item = items.find((value) => value.candidate.id === id);
      if (!item) {
        finishCompleted();
        continue;
      }
      const candidate = item.candidate;

      setOutcomes((previous) => ({
        ...previous,
        [id]: { state: "importing" },
      }));

      try {
        const result = await api.createLiveShortcut(
          importDraft(candidate),
          true,
        );
        imported.push(id);
        const itemWarnings = [...result.warnings];
        if (!result.verified && itemWarnings.length === 0) {
          itemWarnings.push("Steam did not confirm the shortcut fields.");
        }

        if (item.artwork && item.artwork.choices.length > 0) {
          artworkGames += 1;
          artworkTasks.push(
            applyArtworkAndFinish(
              id,
              result.appId,
              itemWarnings,
              result.verified,
            ),
          );
        } else {
          finishWithoutArtwork(id, result.appId, itemWarnings, result.verified);
        }
      } catch (caught) {
        failed += 1;
        setOutcomes((previous) => ({
          ...previous,
          [id]: {
            state: "failed",
            message: errorMessage(caught, "Steam could not add this game."),
          },
        }));
        finishCompleted();
      }
    }

    await Promise.all(artworkTasks);

    onImported(new Set(imported));
    const parts = [
      `Added ${added + warnings} of ${total} ${
        total === 1 ? "game" : "games"
      }.`,
    ];
    if (artworkGames > 0) {
      parts.push(
        `Artwork applied to ${artworkApplied} of ${artworkGames} ${
          artworkGames === 1 ? "game" : "games"
        }.`,
      );
    }
    if (warnings > 0) {
      parts.push(`${warnings} with warnings.`);
    }
    if (failed > 0) {
      parts.push(`${failed} failed.`);
    }
    setSummary(parts.join(" "));
    setProgress(null);
    setImporting(false);
  }

  async function runArtworkUpdates(targetIds: string[]) {
    if (!readyToUpdateArtwork || targetIds.length === 0) {
      return;
    }

    setArtworkUpdating(true);
    setSummary(null);
    const total = targetIds.length;
    let completed = 0;
    setProgress({ completed, total });
    let updated = 0;
    let warnings = 0;
    let failed = 0;
    const limitArtwork = createLimiter(ARTWORK_CONCURRENCY);

    await Promise.all(
      targetIds.map((id) =>
        limitArtwork(async () => {
          const item = items.find((value) => value.candidate.id === id);
          const shortcut =
            item?.duplicate?.kind === "executable"
              ? item.duplicate.shortcut
              : null;
          if (!item || !shortcut) {
            completed += 1;
            setProgress({ completed, total });
            return;
          }

          setOutcomes((previous) => ({
            ...previous,
            [id]: { state: "artworkUpdating" },
          }));

          try {
            const artwork = await api.applyLiveArtwork(
              item.candidate.id,
              shortcut.appId,
              true,
            );
            const artworkWarnings = [
              ...artwork.warnings,
              ...artwork.failed.map(
                (failure) => `${failure.category} artwork: ${failure.message}`,
              ),
            ];
            if (artwork.applied.length === 0) {
              failed += 1;
              setOutcomes((previous) => ({
                ...previous,
                [id]: {
                  state: "artworkFailed",
                  message:
                    artworkWarnings.join(" ") ||
                    "Steam did not apply any artwork.",
                },
              }));
            } else {
              updated += 1;
              if (artworkWarnings.length > 0) {
                warnings += 1;
              }
              setOutcomes((previous) => ({
                ...previous,
                [id]: {
                  state: "artworkUpdated",
                  appId: item.duplicate?.shortcut?.appId ?? artwork.appId,
                  warnings: artworkWarnings,
                },
              }));
            }
          } catch (caught) {
            failed += 1;
            setOutcomes((previous) => ({
              ...previous,
              [id]: {
                state: "artworkFailed",
                message: errorMessage(caught, "Artwork could not be updated."),
              },
            }));
          }

          completed += 1;
          setProgress({ completed, total });
        }),
      ),
    );

    const parts = [
      `Updated artwork for ${updated} of ${total} ${
        total === 1 ? "game" : "games"
      }.`,
    ];
    if (warnings > 0) {
      parts.push(`${warnings} with warnings.`);
    }
    if (failed > 0) {
      parts.push(`${failed} failed.`);
    }
    setSummary(parts.join(" "));
    setProgress(null);
    setArtworkUpdating(false);
  }

  return {
    outcomes,
    importing,
    artworkUpdating,
    busy,
    progress,
    summary,
    failedIds,
    hasCompleted,
    readyToImport,
    readyToUpdateArtwork,
    artworkDuplicateIds,
    uniqueWarnings,
    runImport,
    runArtworkUpdates,
  };
}
