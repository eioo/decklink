import { useEffect, useMemo, useRef, useState } from "react";
import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
import { ErrorBanner } from "../../components/ErrorBanner";
import { Icon } from "../../components/Icon";
import { SearchField } from "../../components/SearchField";
import { useCandidateArtwork } from "../artwork/useCandidateArtwork";
import type { ScanRootsController } from "../discovery/useScanRoots";
import { ImportReviewDialog } from "../import/ImportReviewDialog";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import type { CandidateArtwork } from "../../types/artwork";
import type { Candidate, Installation } from "../../types/library";
import type { SteamCatalogStatus } from "../../types/steam";
import { CandidateEditor } from "./CandidateEditor";
import { InstallationReport } from "./InstallationReport";
import { LibraryCard } from "./LibraryCard";
import { LibraryRow } from "./LibraryRow";
import { LibraryStatusBar } from "./LibraryStatusBar";
import {
  isSelectable,
  libraryFilters,
  toggleSelection,
  type LibraryFilter,
} from "./libraryFilters";
import {
  buildLibraryGroups,
  filterGroups,
  selectableGroupTarget,
  type LibraryGroup,
} from "./libraryGroups";
import { useLibrary } from "./useLibrary";

const noCandidates: Candidate[] = [];
const noInstallations: Installation[] = [];

const scannedAtFormatter = new Intl.DateTimeFormat(undefined, {
  dateStyle: "medium",
  timeStyle: "short",
});

function formatScannedAt(value: string | null | undefined): string | null {
  if (!value) {
    return null;
  }
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? null : scannedAtFormatter.format(date);
}

function pruneSelection(
  selected: ReadonlySet<string>,
  candidates: readonly Candidate[],
): ReadonlySet<string> {
  if (selected.size === 0) {
    return selected;
  }
  const selectableIds = new Set(
    candidates.filter(isSelectable).map((candidate) => candidate.id),
  );
  const next = new Set<string>();
  let pruned = false;
  for (const id of selected) {
    if (selectableIds.has(id)) {
      next.add(id);
    } else {
      pruned = true;
    }
  }
  return pruned ? next : selected;
}

type LibraryView = "grid" | "list";

type FailedTargetSave = {
  message: string;
  groupId: string;
  candidateId: string;
};

const defaultCatalogStatus: SteamCatalogStatus = {
  ready: true,
  count: 0,
  hash: null,
  checkedAt: null,
  refreshing: false,
  phase: "ready",
  downloadedBytes: 0,
  totalBytes: null,
  lastError: null,
};

type LibraryScreenProps = {
  api: DeckLinkApi;
  autoScan?: boolean;
  onAutoScanStarted?: () => void;
  catalogStatus?: SteamCatalogStatus;
  onRetryCatalog?: () => void;
  scanRoots: ScanRootsController;
};

function LibrarySkeleton() {
  return (
    <div
      role="status"
      aria-live="polite"
      className="grid grid-cols-[repeat(auto-fill,minmax(160px,1fr))] gap-x-4 gap-y-5"
    >
      <span className="sr-only">Loading library</span>
      {Array.from({ length: 10 }, (_, index) => (
        <div key={index} className="motion-safe:animate-pulse">
          <div className="aspect-[2/3] rounded-md border border-line bg-surface" />
          <div className="mt-2 h-3 w-2/3 rounded bg-surface" />
          <div className="mt-1.5 h-2.5 w-1/2 rounded bg-surface" />
        </div>
      ))}
    </div>
  );
}

export function LibraryScreen({
  api,
  autoScan = false,
  onAutoScanStarted,
  catalogStatus = defaultCatalogStatus,
  onRetryCatalog = () => {},
  scanRoots,
}: LibraryScreenProps) {
  const {
    library,
    loading,
    error,
    reload,
    roots,
    rootsLoading,
    rootsBusy,
    rootsError,
    clearRootsError,
    addRoot,
    startScan,
    cancelScan,
    addExecutable,
    saveCandidate,
    saveInstallation,
    validateInstallations,
    removeManualCandidate,
    markImported,
    scanning,
    progress,
    scanError,
    notice,
  } = useLibrary(api, scanRoots);
  const candidateArtwork = useCandidateArtwork(api);
  const autoScanRequested = useRef(false);
  const [applyingArtwork, setApplyingArtwork] = useState(false);
  const [artworkProgress, setArtworkProgress] = useState<{
    completed: number;
    total: number;
  } | null>(null);
  const [artworkMessage, setArtworkMessage] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<LibraryFilter>("all");
  const [view, setView] = useState<LibraryView>("grid");
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set());
  const [folderError, setFolderError] = useState<string | null>(null);
  const [executableError, setExecutableError] = useState<string | null>(null);
  const [targetError, setTargetError] = useState<FailedTargetSave | null>(null);
  const [targetChoices, setTargetChoices] = useState<Record<string, string>>(
    {},
  );
  const [addingExecutable, setAddingExecutable] = useState(false);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [importCandidates, setImportCandidates] = useState<Candidate[]>([]);
  const [importOpen, setImportOpen] = useState(false);
  const [reportOpen, setReportOpen] = useState(false);
  const [showAuxiliary, setShowAuxiliary] = useState(false);

  const candidates = library?.candidates ?? noCandidates;
  const installations = library?.installations ?? noInstallations;
  const shortcutMatches = library?.shortcutMatches ?? [];
  const inSteamCount = candidates.filter(
    (candidate) => candidate.status === "in-steam",
  ).length;
  const attentionCount = candidates.filter(
    (candidate) =>
      candidate.status === "conflict" || candidate.status === "unavailable",
  ).length;
  const editing = candidates.find((candidate) => candidate.id === editingId);
  const scannedAt = formatScannedAt(library?.scannedAt);
  const displayGroups = useMemo(
    () =>
      buildLibraryGroups(
        installations,
        candidates,
        targetChoices,
        showAuxiliary,
      ),
    [candidates, installations, showAuxiliary, targetChoices],
  );
  const visibleGroups = useMemo(
    () => filterGroups(displayGroups, query, filter),
    [displayGroups, filter, query],
  );
  const visibleSelectable = useMemo(
    () =>
      visibleGroups
        .map(selectableGroupTarget)
        .filter((candidate): candidate is Candidate => candidate !== null),
    [visibleGroups],
  );
  // Drop remembered ids as soon as their candidate disappears or stops being
  // selectable, so a stale selection cannot keep Review import enabled.
  const [selectionCandidates, setSelectionCandidates] = useState(candidates);
  if (selectionCandidates !== candidates) {
    setSelectionCandidates(candidates);
    setSelected((previous) => pruneSelection(previous, candidates));
  }

  const selectedCandidates = useMemo(
    () =>
      candidates.filter(
        (candidate) => selected.has(candidate.id) && isSelectable(candidate),
      ),
    [candidates, selected],
  );

  const allVisibleSelected =
    visibleSelectable.length > 0 &&
    visibleSelectable.every((candidate) => selected.has(candidate.id));
  const filtersActive = query.trim().length > 0 || filter !== "all";

  const warningMessage =
    library?.warnings
      .filter((warning) => !warning.startsWith("No scan has been run yet"))
      .join(" · ") ?? "";
  const baseMessage = notice
    ? notice
    : warningMessage
      ? warningMessage
      : scannedAt
        ? `Scanned ${scannedAt}`
        : roots.length === 0
          ? "Choose a games folder to begin"
          : "Ready to scan";
  const secondaryWarning = notice && warningMessage ? warningMessage : null;

  useEffect(() => {
    if (!autoScan || autoScanRequested.current || loading || rootsLoading) {
      return;
    }

    autoScanRequested.current = true;
    onAutoScanStarted?.();
    if (roots.length > 0) {
      void startScan();
    }
  }, [
    autoScan,
    loading,
    onAutoScanStarted,
    roots.length,
    rootsLoading,
    startScan,
  ]);

  async function applyOfficialArtworkToSelected() {
    const targets = candidates.filter(
      (candidate) => selected.has(candidate.id) && isSelectable(candidate),
    );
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
      candidateArtwork.replace(latest);
    }

    const parts = [
      applied === 0
        ? "No official artwork was applied."
        : applied === targets.length
          ? `Applied official artwork to ${applied} ${
              applied === 1 ? "game" : "games"
            }.`
          : `Applied official artwork to ${applied} of ${targets.length} games.`,
    ];
    if (ambiguous.length > 0) {
      parts.push(
        `Needs a Steam match: ${ambiguous.slice(0, 3).join(", ")}${
          ambiguous.length > 3 ? ` and ${ambiguous.length - 3} more` : ""
        }.`,
      );
    }
    if (failed.length > 0) {
      parts.push(
        `Failed: ${failed.slice(0, 3).join(", ")}${
          failed.length > 3 ? ` and ${failed.length - 3} more` : ""
        }.`,
      );
    }
    setArtworkMessage(parts.join(" "));
    setApplyingArtwork(false);
    setArtworkProgress(null);
  }

  function toggle(candidate: Candidate) {
    setSelected((previous) => toggleSelection(previous, candidate));
  }

  async function changeTarget(group: LibraryGroup, candidateId: string) {
    const target = group.targets.find(
      (candidate) => candidate.id === candidateId,
    );
    if (!target) {
      return;
    }

    const previousChoice = targetChoices[group.id];
    const previousTargetId = group.target.id;
    const previousTargetSelected = selected.has(previousTargetId);
    const targetWasSelected = selected.has(target.id);

    setTargetChoices((previous) => ({
      ...previous,
      [group.id]: candidateId,
    }));
    setSelected((previous) => {
      if (!previous.has(previousTargetId)) {
        return previous;
      }
      const next = new Set(previous);
      next.delete(previousTargetId);
      if (isSelectable(target)) {
        next.add(target.id);
      }
      return next;
    });

    const installation = group.installation;
    if (!installation) {
      return;
    }

    // The visible group excludes ignored and auxiliary targets while helpers
    // are hidden, so persist decisions from every candidate in the install.
    const installationCandidates = candidates.filter(
      (candidate) => candidate.installationId === installation.id,
    );

    setTargetError(null);
    try {
      await saveInstallation({
        id: installation.id,
        title: installation.title,
        preferredTarget: {
          id: target.id,
          executable: target.executable,
          workingDirectory: target.workingDirectory,
          kind: target.kind,
          title: target.title,
        },
        alternativeTargetIds: installationCandidates
          .filter(
            (candidate) =>
              candidate.id !== target.id &&
              !candidate.auxiliary &&
              !candidate.ignored,
          )
          .map((candidate) => candidate.id),
        ignoredTargetIds: installationCandidates
          .filter((candidate) => candidate.ignored)
          .map((candidate) => candidate.id),
        appId: installation.identity.appId,
        sgdbGameId: installation.identity.sgdbGameId,
        sgdbName: installation.identity.sgdbName,
        confirmed: !installation.provisional,
      });
    } catch (caught) {
      setTargetChoices((previous) => {
        if (previous[group.id] !== candidateId) {
          return previous;
        }
        if (previousChoice === undefined) {
          const next = { ...previous };
          delete next[group.id];
          return next;
        }
        return { ...previous, [group.id]: previousChoice };
      });
      setSelected((previous) => {
        const next = new Set(previous);
        if (previousTargetSelected) {
          next.add(previousTargetId);
        } else {
          next.delete(previousTargetId);
        }
        if (targetWasSelected) {
          next.add(target.id);
        } else {
          next.delete(target.id);
        }
        return next;
      });
      setTargetError({
        message: errorMessage(
          caught,
          "Could not save the selected launch target.",
        ),
        groupId: group.id,
        candidateId,
      });
    }
  }

  function toggleAllVisible() {
    setSelected((previous) => {
      const next = new Set(previous);
      for (const candidate of visibleSelectable) {
        if (allVisibleSelected) {
          next.delete(candidate.id);
        } else {
          next.add(candidate.id);
        }
      }
      return next;
    });
  }

  function resetFilters() {
    setQuery("");
    setFilter("all");
  }

  function reviewImport() {
    if (selectedCandidates.length === 0) {
      return;
    }
    setImportCandidates(selectedCandidates);
    setImportOpen(true);
  }

  function finishImport(ids: ReadonlySet<string>) {
    markImported(ids);
    setSelected((previous) => {
      const next = new Set(previous);
      for (const id of ids) {
        next.delete(id);
      }
      return next;
    });
  }

  function closeImport() {
    setImportOpen(false);
    setImportCandidates([]);
  }

  async function addFolder() {
    setFolderError(null);
    try {
      const path = await api.chooseScanFolder();
      if (path) {
        await addRoot(path);
      }
    } catch (caught) {
      setFolderError(errorMessage(caught, "Could not open the folder picker."));
    }
  }

  async function addExecutableManually() {
    setExecutableError(null);
    setAddingExecutable(true);
    try {
      const path = await api.chooseExecutable();
      if (path) {
        await addExecutable(path);
      }
    } catch (caught) {
      setExecutableError(
        errorMessage(caught, "Could not add that executable."),
      );
    } finally {
      setAddingExecutable(false);
    }
  }

  const hasErrors =
    error ||
    scanError ||
    folderError ||
    executableError ||
    targetError ||
    rootsError ||
    candidateArtwork.error;

  return (
    <div className="flex h-full min-h-0 flex-col">
      <header className="shrink-0 border-b border-line-subtle bg-window px-4 pt-5 pb-4 md:px-6">
        <div className="mx-auto flex w-full max-w-[1500px] flex-wrap items-start justify-between gap-3">
          <div className="min-w-0">
            <h1 className="text-xl font-semibold tracking-tight text-fg">
              Library
            </h1>
            <p className="mt-1 flex flex-wrap items-center gap-x-1.5 gap-y-0.5 text-xs text-fg-muted">
              <span className="text-fg-faint">
                {library?.target.label ?? "Local folders"}
              </span>
              <span aria-hidden="true" className="text-fg-faint">
                ·
              </span>
              <span>
                {displayGroups.length}{" "}
                {displayGroups.length === 1 ? "game" : "games"}
              </span>
              {installations.length > 0 ? (
                <>
                  <span aria-hidden="true" className="text-fg-faint">
                    ·
                  </span>
                  <span>
                    {installations.length}{" "}
                    {installations.length === 1
                      ? "installation"
                      : "installations"}
                  </span>
                </>
              ) : null}
              {inSteamCount > 0 ? (
                <>
                  <span aria-hidden="true" className="text-fg-faint">
                    ·
                  </span>
                  <span>{inSteamCount} in Steam</span>
                </>
              ) : null}
              {attentionCount > 0 ? (
                <>
                  <span aria-hidden="true" className="text-fg-faint">
                    ·
                  </span>
                  <span>{attentionCount} need review</span>
                </>
              ) : null}
              <span aria-hidden="true" className="text-fg-faint">
                ·
              </span>
              <span>
                {roots.length} approved{" "}
                {roots.length === 1 ? "folder" : "folders"}
              </span>
              {scannedAt ? (
                <>
                  <span aria-hidden="true" className="text-fg-faint">
                    ·
                  </span>
                  <span>Scanned {scannedAt}</span>
                </>
              ) : null}
            </p>
          </div>

          <div className="ml-auto flex flex-wrap items-center gap-2">
            <Button
              variant="secondary"
              onClick={() => void addFolder()}
              disabled={rootsBusy}
            >
              <Icon name="folder" className="size-4" />
              {rootsBusy ? "Updating…" : "Add folder"}
            </Button>
            <Button
              variant="secondary"
              onClick={() => void addExecutableManually()}
              disabled={addingExecutable}
            >
              <Icon name="file-plus" className="size-4" />
              {addingExecutable ? "Adding…" : "Add executable"}
            </Button>
            {scanning ? (
              <Button variant="danger" onClick={() => void cancelScan()}>
                <Icon name="close" className="size-4" />
                Cancel scan
              </Button>
            ) : (
              <Button
                variant="primary"
                onClick={() => void startScan()}
                disabled={roots.length === 0}
                title={
                  roots.length === 0
                    ? "Add and approve a games folder first"
                    : "Discover games in the approved folders"
                }
              >
                <Icon name="refresh" className="size-4" />
                Scan games
              </Button>
            )}
          </div>
        </div>
      </header>

      <div className="shrink-0 border-b border-line-subtle bg-window px-4 py-2.5 md:px-6">
        {/* Accent selection: same 40px wells, but the active segment names itself in Steam blue */}
        <div className="mx-auto flex w-full max-w-[1500px] flex-wrap items-center gap-2">
          <SearchField value={query} onChange={setQuery} />

          <div
            role="group"
            aria-label="Filter library"
            className="flex items-center rounded-md border border-line bg-sunken p-0.5"
          >
            {libraryFilters.map((option) => (
              <button
                key={option.id}
                type="button"
                aria-pressed={filter === option.id}
                onClick={() => setFilter(option.id)}
                className={`h-9 rounded px-3 text-xs font-medium transition-colors ${
                  filter === option.id
                    ? "bg-raised text-accent"
                    : "text-fg-muted hover:text-fg"
                }`}
              >
                {option.label}
              </button>
            ))}
          </div>

          <div className="ml-auto flex items-center gap-2">
            {filtersActive ? (
              <p className="text-[11px] text-fg-faint">
                {visibleGroups.length} shown
              </p>
            ) : null}
            <Button
              variant="ghost"
              aria-pressed={showAuxiliary}
              onClick={() => setShowAuxiliary((value) => !value)}
            >
              {showAuxiliary ? "Hide helpers" : "Show helpers"}
            </Button>
            <Button
              variant="ghost"
              aria-pressed={reportOpen}
              onClick={() => setReportOpen((value) => !value)}
            >
              <Icon name="list" className="size-4" />
              Discovery report
            </Button>
            {visibleSelectable.length > 0 ? (
              <Button variant="ghost" onClick={toggleAllVisible}>
                {allVisibleSelected ? "Deselect all" : "Select all new"}
              </Button>
            ) : null}
            <div
              role="group"
              aria-label="Library view"
              className="flex items-center rounded-md border border-line bg-sunken p-0.5"
            >
              <button
                type="button"
                aria-pressed={view === "grid"}
                aria-label="Grid view"
                title="Grid view"
                onClick={() => setView("grid")}
                className={`flex size-9 items-center justify-center rounded transition-colors ${
                  view === "grid"
                    ? "bg-raised text-accent"
                    : "text-fg-muted hover:text-fg"
                }`}
              >
                <Icon name="grid" className="size-4" />
              </button>
              <button
                type="button"
                aria-pressed={view === "list"}
                aria-label="List view"
                title="List view"
                onClick={() => setView("list")}
                className={`flex size-9 items-center justify-center rounded transition-colors ${
                  view === "list"
                    ? "bg-raised text-accent"
                    : "text-fg-muted hover:text-fg"
                }`}
              >
                <Icon name="list" className="size-4" />
              </button>
            </div>
          </div>
        </div>
      </div>

      <div className="min-h-0 flex-1 overflow-y-auto">
        <div className="mx-auto w-full max-w-[1500px] px-4 py-4 md:px-6">
          {reportOpen ? (
            <InstallationReport
              installations={installations}
              candidates={candidates}
              shortcutMatches={shortcutMatches}
              onSave={saveInstallation}
              onValidate={validateInstallations}
              onClose={() => setReportOpen(false)}
            />
          ) : null}
          {hasErrors ? (
            <div className="mb-3 space-y-2">
              {error ? (
                <ErrorBanner
                  title="Library unavailable"
                  message={error}
                  onRetry={reload}
                />
              ) : null}
              {scanError ? (
                <ErrorBanner
                  title="Scan failed"
                  message={scanError}
                  onRetry={() => void startScan()}
                />
              ) : null}
              {folderError ? (
                <ErrorBanner
                  title="Folder action failed"
                  message={folderError}
                  onRetry={() => void addFolder()}
                />
              ) : null}
              {executableError ? (
                <ErrorBanner
                  title="Executable action failed"
                  message={executableError}
                  onRetry={() => void addExecutableManually()}
                />
              ) : null}
              {targetError ? (
                <ErrorBanner
                  title="Launch target not saved"
                  message={targetError.message}
                  onRetry={() => {
                    const group = displayGroups.find(
                      (value) => value.id === targetError.groupId,
                    );
                    if (
                      group?.targets.some(
                        (target) => target.id === targetError.candidateId,
                      )
                    ) {
                      void changeTarget(group, targetError.candidateId);
                    } else {
                      setTargetError(null);
                    }
                  }}
                />
              ) : null}
              {rootsError ? (
                <ErrorBanner
                  title="Scan roots unavailable"
                  message={rootsError}
                  onRetry={clearRootsError}
                  retryLabel="Dismiss"
                />
              ) : null}
              {candidateArtwork.error ? (
                <ErrorBanner
                  title="Artwork selections unavailable"
                  message={candidateArtwork.error}
                  onRetry={candidateArtwork.reload}
                />
              ) : null}
            </div>
          ) : null}

          <div aria-busy={loading}>
            {loading && !library ? (
              <LibrarySkeleton />
            ) : !library ? null : scanning && candidates.length === 0 ? (
              <div
                role="status"
                className="flex items-center justify-center gap-2 py-16 text-sm text-fg-muted"
              >
                <span className="size-2 animate-pulse rounded-full bg-accent motion-reduce:animate-none" />
                Scanning approved folders…
              </div>
            ) : library && candidates.length === 0 ? (
              <EmptyState
                title={
                  roots.length === 0
                    ? "Bring your local games into Steam"
                    : "No games found in these folders"
                }
                description={
                  roots.length === 0
                    ? "Choose a folder you own. DeckLink looks for Windows .exe and Linux executables and never runs them."
                    : "The approved folders did not contain a readable Windows or Linux executable. Add another folder or choose an executable manually."
                }
                icon={roots.length === 0 ? "folder" : "search"}
                action={
                  roots.length === 0 ? (
                    <>
                      <Button
                        variant="primary"
                        onClick={() => void addFolder()}
                      >
                        <Icon name="folder" className="size-4" />
                        Add folder
                      </Button>
                      <Button
                        variant="secondary"
                        onClick={() => void addExecutableManually()}
                      >
                        <Icon name="file-plus" className="size-4" />
                        Add executable
                      </Button>
                    </>
                  ) : (
                    <Button
                      variant="primary"
                      onClick={() => void startScan()}
                      disabled={scanning}
                    >
                      <Icon name="refresh" className="size-4" />
                      Scan games
                    </Button>
                  )
                }
              />
            ) : visibleGroups.length === 0 ? (
              <EmptyState
                title="No games match"
                description="Try a different search or filter."
                icon="search"
                action={
                  <Button
                    variant="secondary"
                    onClick={resetFilters}
                  >
                    Clear filters
                  </Button>
                }
              />
            ) : view === "grid" ? (
              <div className="grid grid-cols-[repeat(auto-fill,minmax(160px,1fr))] gap-x-4 gap-y-5">
                {visibleGroups.map((group) => (
                  <LibraryCard
                    key={group.id}
                    candidate={group.target}
                    targets={group.targets}
                    artwork={candidateArtwork.byCandidateId.get(group.target.id)}
                    selected={selected.has(group.target.id)}
                    onToggle={toggle}
                    onTargetChange={(candidateId) =>
                      void changeTarget(group, candidateId)
                    }
                    onEdit={(value) => setEditingId(value.id)}
                  />
                ))}
              </div>
            ) : (
              <ul
                aria-label="Game list"
                className="overflow-hidden rounded-md border border-line bg-surface"
              >
                {visibleGroups.map((group) => (
                  <LibraryRow
                    key={group.id}
                    candidate={group.target}
                    targets={group.targets}
                    artwork={candidateArtwork.byCandidateId.get(group.target.id)}
                    selected={selected.has(group.target.id)}
                    onToggle={toggle}
                    onTargetChange={(candidateId) =>
                      void changeTarget(group, candidateId)
                    }
                    onEdit={(value) => setEditingId(value.id)}
                  />
                ))}
              </ul>
            )}
          </div>

        </div>
      </div>

      <LibraryStatusBar
        selectedCount={selectedCandidates.length}
        onClear={() => {
          setSelected(new Set());
          setArtworkMessage(null);
        }}
        message={artworkMessage ?? baseMessage}
        warning={secondaryWarning}
        scanning={scanning}
        progress={progress}
        catalogStatus={catalogStatus}
        onRetryCatalog={onRetryCatalog}
        onApplyOfficialArtwork={() => void applyOfficialArtworkToSelected()}
        applyingArtwork={applyingArtwork}
        artworkProgress={artworkProgress}
        artworkLoading={candidateArtwork.loading}
        onReviewImport={reviewImport}
      />

      {importOpen ? (
        <ImportReviewDialog
          api={api}
          candidates={importCandidates}
          artworkByCandidateId={candidateArtwork.byCandidateId}
          onImported={finishImport}
          onClose={closeImport}
        />
      ) : null}

      {editing ? (
        <CandidateEditor
          api={api}
          candidate={editing}
          artwork={candidateArtwork.byCandidateId.get(editing.id) ?? null}
          onArtworkSaved={candidateArtwork.replace}
          onClose={() => setEditingId(null)}
          onSave={saveCandidate}
          onRemoveManual={removeManualCandidate}
        />
      ) : null}
    </div>
  );
}
