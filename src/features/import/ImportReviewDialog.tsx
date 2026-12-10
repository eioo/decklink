import {
  useCallback,
  useEffect,
  useId,
  useMemo,
  useRef,
  useState,
  type KeyboardEvent,
} from "react";
import { Button } from "../../components/Button";
import { GameCover } from "../../components/GameCover";
import { Icon } from "../../components/Icon";
import { ProgressBar } from "../../components/ProgressBar";
import { errorMessage } from "../../lib/errors";
import { executableKey, titleKey } from "../../lib/identity";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import type { CandidateArtwork } from "../../types/artwork";
import type { Candidate } from "../../types/library";
import type {
  LiveShortcut,
  LiveShortcutDraft,
  OfflineImportPlan,
  OfflineSkippedShortcut,
  SteamLiveStatus,
} from "../../types/steam";
import { isSelectable, kindLabel } from "../library/libraryFilters";

type ImportReviewDialogProps = {
  api: DeckLinkApi;
  candidates: Candidate[];
  artworkByCandidateId: ReadonlyMap<string, CandidateArtwork>;
  onImported: (ids: ReadonlySet<string>) => void;
  onClose: () => void;
};

type DuplicateKind = "executable" | "name" | "conflict";

type Duplicate = {
  kind: DuplicateKind;
  shortcut: LiveShortcut | null;
};

type ImportOutcome =
  | { state: "importing" }
  | { state: "added"; appId: number; warnings: string[] }
  | { state: "addedWithWarnings"; appId: number; warnings: string[] }
  | { state: "failed"; message: string }
  | { state: "artworkUpdating" }
  | { state: "artworkUpdated"; appId: number; warnings: string[] }
  | { state: "artworkFailed"; message: string };

type ReviewItem = {
  candidate: Candidate;
  duplicate: Duplicate | null;
  artwork: CandidateArtwork | undefined;
};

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

function duplicateFor(
  candidate: Candidate,
  shortcuts: readonly LiveShortcut[],
): Duplicate | null {
  const executable = executableKey(candidate.executable);
  const executableMatch = shortcuts.find(
    (shortcut) => executableKey(shortcut.executable) === executable,
  );
  if (executableMatch) {
    return { kind: "executable", shortcut: executableMatch };
  }

  const name = titleKey(candidate.title);
  const nameMatch = shortcuts.find(
    (shortcut) => titleKey(shortcut.appName) === name,
  );
  return nameMatch ? { kind: "name", shortcut: nameMatch } : null;
}

function offlineDuplicateFor(
  candidate: Candidate,
  skipped: readonly OfflineSkippedShortcut[],
): Duplicate | null {
  const executable = executableKey(candidate.executable);
  const match = skipped.find(
    (shortcut) =>
      executableKey(shortcut.executable) === executable ||
      titleKey(shortcut.name) === titleKey(candidate.title),
  );
  if (!match) {
    return null;
  }
  let kind: DuplicateKind;
  switch (match.reason) {
    case "already_in_steam":
      kind = "executable";
      break;
    case "name_conflict":
      kind = "name";
      break;
    case "app_id_collision":
    case "duplicate_in_plan":
      kind = "conflict";
      break;
  }
  return { kind, shortcut: null };
}

function importDraft(candidate: Candidate): LiveShortcutDraft {
  return {
    name: candidate.title,
    executable: candidate.executable,
    startDir: candidate.workingDirectory,
    launchOptions: candidate.launchOptions,
    compatibilityTool:
      candidate.kind === "windows-pe" ? (candidate.compatibilityTool ?? "") : "",
  };
}

function ImportState({
  duplicate,
  outcome,
}: {
  duplicate: Duplicate | null;
  outcome?: ImportOutcome;
}) {
  const state = outcome?.state;

  if (state === "importing" || state === "artworkUpdating") {
    return (
      <span className="flex shrink-0 items-center gap-1.5 text-[11px] font-medium text-accent">
        <span
          aria-hidden="true"
          className="size-1.5 animate-pulse rounded-full bg-current motion-reduce:animate-none"
        />
        {state === "importing" ? "Adding…" : "Updating artwork…"}
      </span>
    );
  }
  if (state === "added") {
    return (
      <span className="flex shrink-0 items-center gap-1.5 text-[11px] font-medium text-success">
        <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
        Added
      </span>
    );
  }
  if (outcome?.state === "artworkUpdated") {
    return (
      <span
        className={`flex shrink-0 items-center gap-1.5 text-[11px] font-medium ${
          outcome.warnings.length > 0 ? "text-warning" : "text-success"
        }`}
      >
        <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
        {outcome.warnings.length > 0
          ? "Artwork updated with warnings"
          : "Artwork updated"}
      </span>
    );
  }
  if (state === "addedWithWarnings") {
    return (
      <span className="flex shrink-0 items-center gap-1.5 text-[11px] font-medium text-warning">
        <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
        Added with warnings
      </span>
    );
  }
  if (state === "failed" || state === "artworkFailed") {
    return (
      <span className="flex shrink-0 items-center gap-1.5 text-[11px] font-medium text-danger">
        <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
        {state === "failed" ? "Not added" : "Artwork not updated"}
      </span>
    );
  }
  if (duplicate) {
    return (
      <span
        className={`flex shrink-0 items-center gap-1.5 text-[11px] font-medium ${
          duplicate.kind === "executable" ? "text-success" : "text-warning"
        }`}
        title={
          duplicate.kind === "executable"
            ? "An existing Steam shortcut uses this executable."
            : duplicate.kind === "name"
              ? "A different Steam shortcut already uses this display name."
              : "The shortcut conflicts with an existing Steam entry."
        }
      >
        <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
        {duplicate.kind === "executable"
          ? "Already in Steam"
          : duplicate.kind === "name"
            ? "Name already in Steam"
            : "Shortcut conflict"}
      </span>
    );
  }

  return (
    <span className="flex shrink-0 items-center gap-1.5 text-[11px] font-medium text-accent">
      <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
      Ready
    </span>
  );
}

export function ImportReviewDialog({
  api,
  candidates,
  artworkByCandidateId,
  onImported,
  onClose,
}: ImportReviewDialogProps) {
  const headingId = useId();
  const dialogRef = useRef<HTMLDivElement>(null);
  const onCloseRef = useRef(onClose);
  const [status, setStatus] = useState<SteamLiveStatus | null>(null);
  const [shortcuts, setShortcuts] = useState<LiveShortcut[]>([]);
  const [offlinePlan, setOfflinePlan] = useState<OfflineImportPlan | null>(null);
  const [checking, setChecking] = useState(true);
  const [checkError, setCheckError] = useState<string | null>(null);
  const [outcomes, setOutcomes] = useState<Record<string, ImportOutcome>>({});
  const [importing, setImporting] = useState(false);
  const [artworkUpdating, setArtworkUpdating] = useState(false);
  const [progress, setProgress] = useState<{ completed: number; total: number } | null>(
    null,
  );
  const [summary, setSummary] = useState<string | null>(null);

  const selectableCandidates = useMemo(
    () => candidates.filter(isSelectable),
    [candidates],
  );
  const capabilities = status?.capabilities;
  const busy = importing || artworkUpdating;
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
  const reviewMode = canCreate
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
      selectableCandidates.map((candidate) => ({
        candidate,
        duplicate:
          reviewMode === "offline"
            ? offlineDuplicateFor(candidate, offlinePlan?.skipped ?? [])
            : duplicateFor(candidate, shortcuts),
        artwork: artworkByCandidateId.get(candidate.id),
      })),
    [
      selectableCandidates,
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
            : item.duplicate === null,
        )
        .map((item) => item.candidate.id),
    [items, reviewMode, offlinePlannedIds],
  );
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
    if (
      reviewMode === "offline" &&
      items.some((item) => (item.artwork?.choices.length ?? 0) > 0)
    ) {
      add("Saved artwork is not applied offline. Update it after Steam starts.");
    }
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
  }, [items, offlinePlan, outcomes, reviewMode]);

  useEffect(() => {
    onCloseRef.current = onClose;
  }, [onClose]);

  useEffect(() => {
    const previous = document.activeElement;
    const first = dialogRef.current?.querySelector<HTMLElement>(
      "button:not(:disabled)",
    );
    first?.focus();

    return () => {
      if (previous instanceof HTMLElement) {
        previous.focus();
      }
    };
  }, []);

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
            selectableCandidates.map(importDraft),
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
  }, [api, selectableCandidates]);

  useEffect(() => {
    void loadReview();
  }, [loadReview]);

  async function runOfflineImport(targetIds: string[]) {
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
        itemsToImport.map((item) => importDraft(item.candidate)),
      );
      setOfflinePlan(plan);
      if (plan.shortcuts.length === 0) {
        setSummary("Nothing new to add.");
        return;
      }

      const outcome = await api.applyOfflineImport(plan, true);
      const addedByPath = new Map(
        outcome.added.map((shortcut) => [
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
      const imported = new Set<string>();
      for (const item of itemsToImport) {
        const executable = executableKey(item.candidate.executable);
        const added = addedByPath.get(executable);
        if (added) {
          imported.add(item.candidate.id);
          setOutcomes((previous) => ({
            ...previous,
            [item.candidate.id]:
              outcome.warnings.length > 0
                ? {
                    state: "addedWithWarnings",
                    appId: added.appId,
                    warnings: outcome.warnings,
                  }
                : { state: "added", appId: added.appId, warnings: [] },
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
      const parts = [
        `Added ${outcome.added.length} of ${itemsToImport.length} ${
          itemsToImport.length === 1 ? "game" : "games"
        }.`,
      ];
      if (outcome.warnings.length > 0) {
        parts.push("Review the warnings below.");
      }
      setSummary(parts.join(" "));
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

    const parts = [`Updated artwork for ${updated} of ${total} ${
      total === 1 ? "game" : "games"
    }.`];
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

  function close() {
    if (!busy) {
      onClose();
    }
  }

  function trapFocus(event: KeyboardEvent<HTMLDivElement>) {
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      close();
      return;
    }
    if (event.key !== "Tab" || !dialogRef.current) {
      return;
    }

    const focusable = Array.from(
      dialogRef.current.querySelectorAll<HTMLElement>(
        "button:not(:disabled), input:not(:disabled), [href], select:not(:disabled), textarea:not(:disabled), [tabindex]:not([tabindex='-1'])",
      ),
    ).filter((element) => !element.hasAttribute("hidden"));
    if (focusable.length === 0) {
      return;
    }

    const first = focusable[0];
    const last = focusable[focusable.length - 1];
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
  }

  const liveStatus = checking ? (
    <p role="status" className="flex items-center gap-2 text-xs text-fg-muted">
      <span className="size-2 animate-pulse rounded-full bg-accent motion-reduce:animate-none" />
      Checking the running Steam client…
    </p>
  ) : checkError ? (
    <div
      role="alert"
      className="rounded-md border border-danger/30 bg-danger/10 px-3 py-2.5"
    >
      <p className="text-[13px] font-medium text-danger">
        Steam check failed
      </p>
      <p className="mt-0.5 text-xs leading-relaxed text-fg-muted">
        {checkError}
      </p>
    </div>
  ) : canCreate ? (
    <p className="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-fg-muted">
      <span className="flex items-center gap-1.5 font-medium text-success">
        <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
        Live Steam
      </span>
      <span className="text-fg-faint">
        {status?.targetTitle ?? "Running client"} · changes are verified by
        read-back
      </span>
    </p>
  ) : canPlanOffline ? (
    <p className="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-fg-muted">
      <span className="flex items-center gap-1.5 font-medium text-success">
        <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
        Offline import
      </span>
      <span className="text-fg-faint">
        Steam is closed · shortcuts are backed up and verified
      </span>
    </p>
  ) : (
    <div className="rounded-md border border-warning/30 bg-warning/10 px-3 py-2.5">
      <p className="text-[13px] font-medium text-warning">
        Steam import is not available
      </p>
      <p className="mt-0.5 text-xs leading-relaxed text-fg-muted">
        {status?.mode === "live"
          ? "This Steam client does not expose the shortcut APIs DeckLink needs."
          : status?.message ?? "Steam is not available for live changes."}
      </p>
      {status?.warnings.length ? (
        <ul className="mt-1.5 space-y-0.5 text-[11px] leading-relaxed text-fg-faint">
          {status.warnings.map((warning) => (
            <li key={warning}>{warning}</li>
          ))}
        </ul>
      ) : null}
    </div>
  );

  const primaryLabel = artworkUpdating
    ? "Updating artwork…"
    : importing
      ? progress
        ? `Adding ${Math.max(1, progress.completed)} of ${progress.total}…`
        : "Adding…"
      : hasCompleted
        ? "Done"
        : checking
          ? "Checking Steam…"
          : readyIds.length === 0
            ? "Nothing new to add"
            : `Add ${readyIds.length} ${readyIds.length === 1 ? "game" : "games"} to Steam`;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-window/85 p-4"
      role="presentation"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) {
          close();
        }
      }}
    >
      <div
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby={headingId}
        onKeyDown={trapFocus}
        className="flex max-h-[calc(100vh-2rem)] w-full max-w-[640px] flex-col overflow-hidden rounded-lg border border-line bg-raised shadow-[0_18px_48px_rgba(0,0,0,0.5)]"
      >
        <div className="flex items-start justify-between gap-4 border-b border-line-subtle px-5 py-3">
          <div className="min-w-0">
            <h2 id={headingId} className="text-lg font-semibold text-fg">
              Review import
            </h2>
            <p className="mt-0.5 text-xs text-fg-muted">
              {reviewMode === "offline"
                ? "Add selected games while Steam is closed. DeckLink backs up shortcuts.vdf first."
                : "Add selected games and artwork to Steam. Steam stays open."}
            </p>
          </div>
          <Button
            variant="ghost"
            iconOnly
            onClick={close}
            disabled={busy}
            aria-label="Close import review"
            title="Close"
          >
            <Icon name="close" className="size-4" />
          </Button>
        </div>

        <div className="min-h-0 flex-1 overflow-y-auto px-5 py-4">
          <div className="space-y-3">
            {liveStatus}
            {!checking && checkError ? (
              <div className="flex justify-end">
                <Button variant="secondary" size="sm" onClick={() => void loadReview()}>
                  Check again
                </Button>
              </div>
            ) : null}

            <div>
              <div className="flex items-baseline justify-between gap-3">
                <p className="text-xs font-medium text-fg-muted">
                  {items.length} selected {items.length === 1 ? "game" : "games"}
                </p>
                {readyIds.length > 0 && !hasCompleted ? (
                  <p className="text-[11px] text-fg-faint">
                    {readyIds.length} ready to add
                  </p>
                ) : null}
              </div>
              <ul
                aria-label="Games to import"
                aria-busy={busy}
                className="mt-1.5 divide-y divide-line-subtle overflow-hidden rounded-md border border-line bg-surface"
              >
                {items.map(({ candidate, duplicate, artwork }) => {
                  const outcome = outcomes[candidate.id];
                  return (
                    <li key={candidate.id} className="px-3 py-2.5">
                      <div className="flex items-center gap-3">
                        <div className="w-8 shrink-0 overflow-hidden rounded border border-line bg-sunken">
                          <GameCover
                            candidate={candidate}
                            artwork={artwork}
                            compact
                          />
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
                        <ImportState duplicate={duplicate} outcome={outcome} />
                      </div>
                      {outcome?.state === "failed" ||
                      outcome?.state === "artworkFailed" ? (
                        <p className="mt-1.5 text-[11px] leading-relaxed text-danger">
                          {outcome.message}
                        </p>
                      ) : null}
                    </li>
                  );
                })}
              </ul>
            </div>

            {uniqueWarnings.length > 0 ? (
              <div className="flex items-start gap-1.5 text-[11px] leading-relaxed text-warning">
                <span
                  aria-hidden="true"
                  className="mt-1 size-1.5 shrink-0 rounded-full bg-current"
                />
                <div className="space-y-0.5">
                  {uniqueWarnings.map((warning) => (
                    <p key={warning}>{warning}</p>
                  ))}
                </div>
              </div>
            ) : null}
          </div>
        </div>

        <div className="border-t border-line-subtle px-5 py-3">
          {busy && progress && progress.total > 0 ? (
            <div className="mb-2.5 space-y-1.5">
              <div className="flex items-baseline justify-between gap-3">
                <p className="text-[11px] font-medium text-fg-muted">
                  {artworkUpdating
                    ? "Updating artwork"
                    : "Adding games to Steam"}
                </p>
                <p className="text-[11px] tabular-nums text-fg-faint">
                  {progress.completed} of {progress.total}
                </p>
              </div>
              <ProgressBar
                label={
                  artworkUpdating ? "Artwork update progress" : "Import progress"
                }
                value={progress.completed}
                max={progress.total}
                valueText={`${progress.completed} of ${progress.total} ${
                  progress.total === 1 ? "game" : "games"
                } finished`}
                indeterminate={progress.completed === 0}
              />
            </div>
          ) : null}
          <div className="flex flex-wrap items-center justify-between gap-2">
            <p className="min-w-0 text-[11px] text-fg-faint" aria-live="polite">
              {artworkUpdating
                ? "Updating saved artwork…"
                : importing && progress
                  ? `Adding ${progress.completed} of ${progress.total}…`
                  : summary}
            </p>
            <div className="flex items-center gap-2">
              <Button variant="secondary" onClick={close} disabled={busy}>
                {hasCompleted ? "Close" : "Cancel"}
              </Button>
              {hasCompleted && failedIds.length > 0 && !busy ? (
                <Button
                  variant="secondary"
                  onClick={() => void runImport(failedIds)}
                >
                  Retry failed
                </Button>
              ) : null}
              {artworkDuplicateIds.length > 0 ? (
                <Button
                  variant="secondary"
                  onClick={() => void runArtworkUpdates(artworkDuplicateIds)}
                  disabled={!readyToUpdateArtwork}
                  title={
                    canUpdateArtwork
                      ? "Apply saved artwork to the existing Steam shortcut"
                      : "This Steam client does not expose the artwork APIs DeckLink needs"
                  }
                >
                  {artworkUpdating
                    ? "Updating artwork…"
                    : `Update artwork for ${artworkDuplicateIds.length} ${
                        artworkDuplicateIds.length === 1 ? "game" : "games"
                      }`}
                </Button>
              ) : null}
              <Button
                variant="primary"
                onClick={() =>
                  hasCompleted ? close() : void runImport(readyIds)
                }
                disabled={
                  busy ||
                  (!hasCompleted &&
                    (!readyToImport || readyIds.length === 0))
                }
              >
                {primaryLabel}
              </Button>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
