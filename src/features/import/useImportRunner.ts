import { useMemo, useState } from "react";
import { formatBatchSummary } from "../../lib/batchSummary";
import { errorMessage } from "../../lib/errors";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import type { OfflineImportPlan } from "../../types/steam";
import { importDraft, shortcutNeedsUpdate, shortcutUpdateDraft } from "./draft";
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
  canUpdateShortcut: boolean;
  canPlanOffline: boolean;
  checking: boolean;
  checkError: string | null;
  planWarnings: string[];
  onImported: (ids: ReadonlySet<string>) => void;
  restartSteamIfNeeded: () => Promise<void>;
};

export function useImportRunner({
  api,
  items,
  reviewMode,
  offlinePlan,
  setOfflinePlan,
  canCreate,
  canUpdateArtwork,
  canUpdateShortcut,
  canPlanOffline,
  checking,
  checkError,
  planWarnings,
  onImported,
  restartSteamIfNeeded,
}: UseImportRunnerArgs) {
  const [outcomes, setOutcomes] = useState<Record<string, ImportOutcome>>({});
  const [importing, setImporting] = useState(false);
  const [updating, setUpdating] = useState(false);
  const [progress, setProgress] = useState<{
    completed: number;
    total: number;
  } | null>(null);
  const [summary, setSummary] = useState<string | null>(null);

  const busy = importing || updating;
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
  const { updateDuplicateIds, updateChangesFields } = useMemo(() => {
    const ids: string[] = [];
    let changesFields = false;
    if (reviewMode === "live" || reviewMode === "offline") {
      for (const item of items) {
        const shortcut =
          item.duplicate?.kind === "executable"
            ? item.duplicate.shortcut
            : null;
        if (!shortcut) {
          continue;
        }
        const needsFieldUpdate = shortcutNeedsUpdate(item.candidate, shortcut);
        const hasArtwork =
          item.artwork !== undefined && item.artwork.choices.length > 0;
        const state = outcomes[item.candidate.id]?.state;
        if (
          (!needsFieldUpdate && !hasArtwork) ||
          state === "updated" ||
          state === "updatedWithWarnings" ||
          state === "artworkUpdated"
        ) {
          continue;
        }
        ids.push(item.candidate.id);
        changesFields ||= needsFieldUpdate;
      }
    }
    return { updateDuplicateIds: ids, updateChangesFields: changesFields };
  }, [items, outcomes, reviewMode]);
  const updatesArtwork = updateDuplicateIds.some((id) => {
    const item = items.find((value) => value.candidate.id === id);
    return item?.artwork !== undefined && item.artwork.choices.length > 0;
  });
  const readyToUpdate =
    (reviewMode === "live" || reviewMode === "offline") &&
    !checking &&
    checkError === null &&
    !busy &&
    (!updateChangesFields || canUpdateShortcut) &&
    (!updatesArtwork || canUpdateArtwork);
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

  function finishWithoutChanges(message: string) {
    setSummary(message);
  }

  async function runImport(targetIds: string[]) {
    if (!readyToImport || targetIds.length === 0) {
      return;
    }
    if (reviewMode === "offline") {
      await runOfflineImport(targetIds);
      await restartSteamIfNeeded();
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
    setSummary(
      formatBatchSummary({
        action: "Added",
        completed: added + warnings,
        total,
        extra:
          artworkGames > 0
            ? [
                formatBatchSummary({
                  action: "Artwork applied to",
                  completed: artworkApplied,
                  total: artworkGames,
                }),
              ]
            : [],
        warnings,
        failed,
      }),
    );
    setProgress(null);
    setImporting(false);
  }

  async function runUpdates(targetIds: string[]) {
    if (!readyToUpdate || targetIds.length === 0) {
      return;
    }
    if (reviewMode === "offline") {
      setUpdating(true);
      try {
        await runOfflineImport(targetIds);
      } finally {
        await restartSteamIfNeeded();
        setUpdating(false);
      }
      return;
    }

    const updatesFields = targetIds.some((id) => {
      const item = items.find((value) => value.candidate.id === id);
      const shortcut =
        item?.duplicate?.kind === "executable"
          ? item.duplicate.shortcut
          : null;
      return item && shortcut
        ? shortcutNeedsUpdate(item.candidate, shortcut)
        : false;
    });
    const artworkTotal = targetIds.filter((id) => {
      const item = items.find((value) => value.candidate.id === id);
      return item?.artwork !== undefined && item.artwork.choices.length > 0;
    }).length;

    setUpdating(true);
    setSummary(null);
    const total = targetIds.length;
    let completed = 0;
    setProgress({ completed, total });
    let updated = 0;
    let warnings = 0;
    let failed = 0;
    let artworkApplied = 0;

    function finish() {
      completed += 1;
      setProgress({ completed, total });
    }

    // Shortcut updates stay sequential so Steam's list and duplicate checks
    // remain consistent. Artwork is applied to the same entry afterwards.
    for (const id of targetIds) {
      const item = items.find((value) => value.candidate.id === id);
      const shortcut =
        item?.duplicate?.kind === "executable"
          ? item.duplicate.shortcut
          : null;
      if (!item || !shortcut) {
        failed += 1;
        setOutcomes((previous) => ({
          ...previous,
          [id]: {
            state: "updateFailed",
            message: "The existing Steam shortcut is no longer available.",
          },
        }));
        finish();
        continue;
      }

      const needsFieldUpdate = shortcutNeedsUpdate(item.candidate, shortcut);
      const hasArtwork =
        item.artwork !== undefined && item.artwork.choices.length > 0;
      setOutcomes((previous) => ({
        ...previous,
        [id]: { state: "updating", fields: needsFieldUpdate },
      }));

      const itemWarnings: string[] = [];
      let appId = shortcut.appId;
      let shortcutVerified = true;

      if (needsFieldUpdate) {
        try {
          const result = await api.updateLiveShortcut(
            shortcutUpdateDraft(item.candidate, shortcut),
            true,
          );
          appId = result.appId;
          shortcutVerified = result.verified;
          itemWarnings.push(...result.warnings);
          if (!result.verified && result.warnings.length === 0) {
            itemWarnings.push("Steam did not confirm the updated shortcut fields.");
          }
        } catch (caught) {
          failed += 1;
          setOutcomes((previous) => ({
            ...previous,
            [id]: {
              state: "updateFailed",
              message: errorMessage(caught, "Steam could not update this game."),
            },
          }));
          finish();
          continue;
        }
      }

      let artworkUpdated = false;
      if (hasArtwork) {
        try {
          const artwork = await api.applyLiveArtwork(
            item.candidate.id,
            appId,
            true,
          );
          artworkUpdated = artwork.applied.length > 0;
          if (artworkUpdated) {
            artworkApplied += 1;
          } else {
            itemWarnings.push("Steam did not confirm any artwork.");
          }
          itemWarnings.push(...artwork.warnings);
          for (const failure of artwork.failed) {
            itemWarnings.push(`${failure.category} artwork: ${failure.message}`);
          }
        } catch (caught) {
          itemWarnings.push(
            errorMessage(caught, "Artwork could not be updated."),
          );
        }
      }

      if (!needsFieldUpdate) {
        if (!artworkUpdated) {
          failed += 1;
          setOutcomes((previous) => ({
            ...previous,
            [id]: {
              state: "artworkFailed",
              message:
                itemWarnings.join(" ") || "Steam did not apply any artwork.",
            },
          }));
        } else {
          updated += 1;
          if (itemWarnings.length > 0) {
            warnings += 1;
          }
          setOutcomes((previous) => ({
            ...previous,
            [id]: {
              state: "artworkUpdated",
              appId,
              warnings: itemWarnings,
            },
          }));
        }
      } else if (shortcutVerified && itemWarnings.length === 0) {
        updated += 1;
        setOutcomes((previous) => ({
          ...previous,
          [id]: { state: "updated", appId, warnings: [] },
        }));
      } else {
        warnings += 1;
        setOutcomes((previous) => ({
          ...previous,
          [id]: {
            state: "updatedWithWarnings",
            appId,
            warnings: itemWarnings,
          },
        }));
      }

      finish();
    }

    setSummary(
      formatBatchSummary({
        action: updatesFields ? "Updated" : "Updated artwork for",
        completed: updated,
        total,
        extra:
          updatesFields && artworkTotal > 0
            ? [
                formatBatchSummary({
                  action: "Artwork applied to",
                  completed: artworkApplied,
                  total: artworkTotal,
                }),
              ]
            : [],
        warnings,
        failed,
      }),
    );
    setProgress(null);
    setUpdating(false);
  }

  return {
    outcomes,
    importing,
    updating,
    busy,
    progress,
    summary,
    failedIds,
    hasCompleted,
    readyToImport,
    readyToUpdate,
    updateDuplicateIds,
    updateChangesFields,
    updatesArtwork,
    uniqueWarnings,
    runImport,
    runUpdates,
    finishWithoutChanges,
  };
}
