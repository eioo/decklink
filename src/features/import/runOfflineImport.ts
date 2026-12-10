import type { Dispatch, SetStateAction } from "react";
import { formatBatchSummary } from "../../lib/batchSummary";
import { errorMessage } from "../../lib/errors";
import { executableKey } from "../../lib/identity";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import type { OfflineImportPlan } from "../../types/steam";
import { importDraft } from "./draft";
import type { ImportOutcome } from "./outcomes";
import type { ReviewItem } from "./useImportReview";

type RunOfflineImportArgs = {
  api: DeckLinkApi;
  items: ReviewItem[];
  targetIds: string[];
  setOfflinePlan: (plan: OfflineImportPlan) => void;
  setOutcomes: Dispatch<SetStateAction<Record<string, ImportOutcome>>>;
  setProgress: Dispatch<
    SetStateAction<{ completed: number; total: number } | null>
  >;
  setImporting: Dispatch<SetStateAction<boolean>>;
  setSummary: Dispatch<SetStateAction<string | null>>;
  onImported: (ids: ReadonlySet<string>) => void;
};

export async function executeOfflineImport({
  api,
  items,
  targetIds,
  setOfflinePlan,
  setOutcomes,
  setProgress,
  setImporting,
  setSummary,
  onImported,
}: RunOfflineImportArgs) {
  const itemsToImport = targetIds
    .map((id) => items.find((item) => item.candidate.id === id))
    .filter((item): item is ReviewItem => item !== undefined);
  if (itemsToImport.length === 0) {
    return;
  }

  setImporting(true);
  setSummary(null);
  setProgress({ completed: 0, total: itemsToImport.length });
  try {
    const plan = await api.planOfflineImport(
      itemsToImport.map((item) =>
        importDraft(
          item.candidate,
          (item.artwork?.choices.length ?? 0) > 0,
        ),
      ),
    );
    setOfflinePlan(plan);
    if (plan.shortcuts.length === 0 && plan.updates.length === 0) {
      setSummary("Nothing new to add or update.");
      return;
    }

    const outcome = await api.applyOfflineImport(plan, true);
    const addedByPath = new Map(
      outcome.added.map((shortcut) => [
        executableKey(shortcut.executable),
        shortcut,
      ]),
    );
    const updatedByCandidateId = new Map(
      outcome.updated.map((shortcut) => [
        shortcut.candidateId,
        shortcut,
      ]),
    );
    const updatedByPath = new Map(
      outcome.updated.map((shortcut) => [
        executableKey(shortcut.executable),
        shortcut,
      ]),
    );
    const skippedByPath = new Map(
      outcome.skipped.map((shortcut) => [
        executableKey(shortcut.executable),
        shortcut,
      ]),
    );
    const artworkByAppId = new Map(
      outcome.artwork.map((artwork) => [artwork.appId, artwork]),
    );
    const imported = new Set<string>();
    const updated = new Set<string>();
    let artworkGames = 0;
    let artworkApplied = 0;
    for (const item of itemsToImport) {
      const executable = executableKey(item.candidate.executable);
      const added = addedByPath.get(executable);
      if (added) {
        imported.add(item.candidate.id);
        const itemWarnings = [...outcome.warnings];
        const artwork = artworkByAppId.get(added.appId);
        if (artwork) {
          artworkGames += 1;
          if (artwork.applied.length > 0) {
            artworkApplied += 1;
          }
          itemWarnings.push(...artwork.warnings);
          for (const failure of artwork.failed) {
            itemWarnings.push(`${failure.category} artwork: ${failure.message}`);
          }
        }
        setOutcomes((previous) => ({
          ...previous,
          [item.candidate.id]:
            itemWarnings.length > 0
              ? {
                  state: "addedWithWarnings",
                  appId: added.appId,
                  warnings: itemWarnings,
                }
              : { state: "added", appId: added.appId, warnings: [] },
        }));
        continue;
      }

      const updatedShortcut =
        updatedByCandidateId.get(item.candidate.id) ??
        updatedByPath.get(executable);
      if (updatedShortcut) {
        updated.add(item.candidate.id);
        const itemWarnings = [...outcome.warnings];
        const artwork = artworkByAppId.get(updatedShortcut.appId);
        if (artwork) {
          artworkGames += 1;
          if (artwork.applied.length > 0) {
            artworkApplied += 1;
          }
          itemWarnings.push(...artwork.warnings);
          for (const failure of artwork.failed) {
            itemWarnings.push(`${failure.category} artwork: ${failure.message}`);
          }
        }
        setOutcomes((previous) => ({
          ...previous,
          [item.candidate.id]:
            itemWarnings.length > 0
              ? {
                  state: "updatedWithWarnings",
                  appId: updatedShortcut.appId,
                  warnings: itemWarnings,
                }
              : {
                  state: "updated",
                  appId: updatedShortcut.appId,
                  warnings: [],
                },
        }));
        continue;
      }

      const skipped = skippedByPath.get(executable);
      setOutcomes((previous) => ({
        ...previous,
        [item.candidate.id]: {
          state: "failed",
          message: skipped
            ? `Not added: ${skipped.reason.replaceAll("_", " ")}.`
            : "Steam did not confirm this shortcut.",
        },
      }));
    }
    onImported(imported);
    setProgress({
      completed: itemsToImport.length,
      total: itemsToImport.length,
    });
    const summaries: string[] = [];
    if (outcome.added.length > 0) {
      summaries.push(
        formatBatchSummary({
          action: "Added",
          completed: outcome.added.length,
          total: itemsToImport.length,
        }),
      );
    }
    if (outcome.updated.length > 0) {
      summaries.push(
        formatBatchSummary({
          action: "Updated",
          completed: outcome.updated.length,
          total: itemsToImport.length,
        }),
      );
    }
    if (artworkGames > 0) {
      summaries.push(
        formatBatchSummary({
          action: "Artwork applied to",
          completed: artworkApplied,
          total: artworkGames,
        }),
      );
    }
    if (outcome.warnings.length > 0) {
      summaries.push("Review the warnings below.");
    }
    if (summaries.length === 0) {
      summaries.push(
        formatBatchSummary({
          action: updated.size > 0 ? "Updated" : "Added",
          completed: 0,
          total: itemsToImport.length,
        }),
      );
    }
    setSummary(summaries.join(" "));
  } catch (caught) {
    const message = errorMessage(caught, "Offline import failed.");
    for (const item of itemsToImport) {
      setOutcomes((previous) => ({
        ...previous,
        [item.candidate.id]: { state: "failed", message },
      }));
    }
    setSummary(message);
  } finally {
    setProgress(null);
    setImporting(false);
  }
}
