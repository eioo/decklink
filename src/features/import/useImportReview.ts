import { useCallback, useEffect, useMemo, useState } from "react";
import { errorMessage } from "../../lib/errors";
import { isSelectable } from "../library/libraryFilters";
import { executableKey } from "../../lib/identity";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import type { CandidateArtwork } from "../../types/artwork";
import type { Candidate } from "../../types/library";
import type {
  LiveShortcut,
  OfflineImportPlan,
  SteamLiveStatus,
} from "../../types/steam";
import {
  duplicateFor,
  offlineDuplicateFor,
  type Duplicate,
} from "./duplicates";
import { importDraft } from "./draft";

export type ReviewMode = "live" | "offline" | "unavailable";

export type ReviewItem = {
  candidate: Candidate;
  duplicate: Duplicate | null;
  artwork: CandidateArtwork | undefined;
};

type UseImportReviewArgs = {
  api: DeckLinkApi;
  candidates: Candidate[];
  artworkByCandidateId: ReadonlyMap<string, CandidateArtwork>;
};

export function useImportReview({
  api,
  candidates,
  artworkByCandidateId,
}: UseImportReviewArgs) {
  const [status, setStatus] = useState<SteamLiveStatus | null>(null);
  const [shortcuts, setShortcuts] = useState<LiveShortcut[]>([]);
  const [offlinePlan, setOfflinePlan] = useState<OfflineImportPlan | null>(null);
  const [checking, setChecking] = useState(true);
  const [checkError, setCheckError] = useState<string | null>(null);
  const [stoppingSteam, setStoppingSteam] = useState(false);
  const [steamError, setSteamError] = useState<string | null>(null);
  const [steamStoppedByUs, setSteamStoppedByUs] = useState(false);

  // Review may include an existing shortcut when the inspector opens its
  // "Manage shortcut" action; duplicate detection keeps it out of the add set.
  const reviewCandidates = candidates;
  const capabilities = status?.capabilities;
  const canCreate =
    status?.mode === "live" &&
    capabilities?.addShortcut === true &&
    capabilities.updateShortcut === true;
  const canUpdateArtwork =
    status?.mode === "live" &&
    capabilities?.setArtwork === true &&
    capabilities.removeArtwork === true;
  const canPlanOffline =
    status?.mode === "offline" && status.steamRunning === false;
  const canCloseSteamForImport =
    status?.mode === "runningDisconnected" && status.steamRunning === true;
  const reviewMode: ReviewMode = canCreate
    ? "live"
    : canPlanOffline
      ? "offline"
      : "unavailable";
  const offlinePlannedIds = useMemo(
    () =>
      new Set(
        (offlinePlan?.shortcuts ?? []).map((shortcut) =>
          executableKey(shortcut.executable),
        ),
      ),
    [offlinePlan],
  );
  const items = useMemo<ReviewItem[]>(
    () =>
      reviewCandidates.map((candidate) => ({
        candidate,
        duplicate:
          reviewMode === "offline"
            ? offlineDuplicateFor(candidate, offlinePlan?.skipped ?? [])
            : duplicateFor(candidate, shortcuts),
        artwork: artworkByCandidateId.get(candidate.id),
      })),
    [
      reviewCandidates,
      reviewMode,
      offlinePlan,
      shortcuts,
      artworkByCandidateId,
    ],
  );
  const readyIds = useMemo(
    () =>
      items
        .filter((item) =>
          reviewMode === "offline"
            ? offlinePlannedIds.has(executableKey(item.candidate.executable))
            : isSelectable(item.candidate) && item.duplicate === null,
        )
        .map((item) => item.candidate.id),
    [items, reviewMode, offlinePlannedIds],
  );
  const planWarnings = useMemo(() => {
    const seen = new Set<string>();
    const warnings: string[] = [];
    const add = (warning: string) => {
      if (!seen.has(warning)) {
        seen.add(warning);
        warnings.push(warning);
      }
    };
    for (const warning of offlinePlan?.warnings ?? []) {
      add(warning);
    }
    return warnings;
  }, [offlinePlan]);

  const loadReview = useCallback(async () => {
    setChecking(true);
    setCheckError(null);
    setOfflinePlan(null);
    try {
      const nextStatus = await api.getSteamLiveStatus();
      setStatus(nextStatus);
      const nextCapabilities = nextStatus.capabilities;
      const writable =
        nextStatus.mode === "live" &&
        nextCapabilities?.addShortcut === true &&
        nextCapabilities.updateShortcut === true;
      if (!writable) {
        setShortcuts([]);
        if (nextStatus.mode === "offline" && !nextStatus.steamRunning) {
          const plan = await api.planOfflineImport(
            reviewCandidates.map(importDraft),
          );
          setOfflinePlan(plan);
        }
        return;
      }
      const live = await api.listLiveShortcuts();
      setShortcuts(live.shortcuts);
    } catch (caught) {
      setCheckError(errorMessage(caught, "Could not check Steam import."));
    } finally {
      setChecking(false);
    }
  }, [api, reviewCandidates]);

  async function closeSteamForOfflineImport(): Promise<boolean> {
    setStoppingSteam(true);
    setSteamError(null);
    try {
      const outcome = await api.closeSteam(true);
      setSteamStoppedByUs(outcome.wasRunning);
      await loadReview();
      return true;
    } catch (caught) {
      setSteamError(errorMessage(caught, "Steam could not be closed."));
      return false;
    } finally {
      setStoppingSteam(false);
    }
  }

  async function restartSteamIfNeeded() {
    if (!steamStoppedByUs) {
      return;
    }
    try {
      await api.launchSteam(true);
      setSteamStoppedByUs(false);
    } catch (caught) {
      setSteamError(errorMessage(caught, "Steam could not be restarted."));
    }
  }

  useEffect(() => {
    // loadReview resets the initial check state before its first await; on
    // mount those values are already the defaults, matching the original
    // dialog effect.
    // eslint-disable-next-line react-hooks/set-state-in-effect
    void loadReview();
  }, [loadReview]);

  return {
    status,
    offlinePlan,
    setOfflinePlan,
    checking,
    checkError,
    canCreate,
    canUpdateArtwork,
    canPlanOffline,
    canCloseSteamForImport,
    stoppingSteam,
    steamError,
    steamStoppedByUs,
    closeSteamForOfflineImport,
    restartSteamIfNeeded,
    reviewMode,
    items,
    readyIds,
    planWarnings,
    loadReview,
  };
}
