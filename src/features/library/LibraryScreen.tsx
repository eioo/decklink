import { useEffect, useMemo, useRef, useState } from "react";
import { useCandidateArtwork } from "../artwork/useCandidateArtwork";
import type { ScanRootsController } from "../discovery/useScanRoots";
import { ImportReviewDialog } from "../import/ImportReviewDialog";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import type { Candidate, Installation } from "../../types/library";
import type { SteamCatalogStatus } from "../../types/steam";
import { InstallationReport } from "./InstallationReport";
import { LibraryErrorBanners } from "./LibraryErrorBanners";
import { LibraryHeader } from "./LibraryHeader";
import { BulkArtworkDialog } from "./BulkArtworkDialog";
import { GameInspector } from "./GameInspector";
import { LibraryShelf } from "./LibraryShelf";
import { LibraryHeaderStatus } from "./LibraryHeaderStatus";
import { LibraryToolbar } from "./LibraryToolbar";
import { SelectionFooter } from "./SelectionFooter";
import { hasNoSavedArtwork, isSelectable, type LibraryFilter } from "./libraryFilters";
import {
  buildLibraryGroups,
  filterGroups,
  sortGroups,
} from "./libraryGroups";
import { useLibraryViewPreferences } from "./libraryViewPreferences";
import { useBulkOfficialArtwork } from "./useBulkOfficialArtwork";
import { useLibrary } from "./useLibrary";
import { useLibrarySelection } from "./useLibrarySelection";
import { useLibraryTargetSave } from "./useLibraryTargetSave";

const noCandidates: Candidate[] = [];
const noInstallations: Installation[] = [];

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
  onOpenSettings?: () => void;
};

export function LibraryScreen({
  api,
  autoScan = false,
  onAutoScanStarted,
  catalogStatus = defaultCatalogStatus,
  onRetryCatalog = () => {},
  scanRoots,
  onOpenSettings,
}: LibraryScreenProps) {
  const {
    library,
    loading,
    error,
    reload,
    roots,
    rootsLoading,
    rootsError,
    clearRootsError,
    startScan,
    cancelScan,
    saveCandidate,
    saveInstallation,
    validateInstallations,
    removeManualCandidate,
    markImported,
    scanning,
    cancellingScan,
    progress,
    scanError,
    notice,
  } = useLibrary(api, scanRoots);
  const candidateArtwork = useCandidateArtwork(api);
  const autoScanRequested = useRef(false);
  const contentRef = useRef<HTMLDivElement>(null);
  const selectionButtonRef = useRef<HTMLButtonElement>(null);
  const artworkButtonRef = useRef<HTMLButtonElement>(null);
  const inspectorReturnFocusRef = useRef<HTMLElement | null>(null);
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<LibraryFilter>("all");
  const [missingArtwork, setMissingArtwork] = useState(false);
  const artworkUnavailable = candidateArtwork.loading || candidateArtwork.error !== null;
  const { preferences, setView, setDensity, setSort } =
    useLibraryViewPreferences();
  const {
    applyingArtwork,
    artworkProgress,
    artworkMessage,
    applyOfficialArtwork,
    clearArtworkMessage,
  } = useBulkOfficialArtwork(api, candidateArtwork.replace);
  const [artworkConfirmation, setArtworkConfirmation] = useState(false);
  const [inspectorId, setInspectorId] = useState<string | null>(null);
  const [importCandidates, setImportCandidates] = useState<Candidate[]>([]);
  const [importOpen, setImportOpen] = useState(false);
  const [reportOpen, setReportOpen] = useState(false);
  const [showAuxiliary, setShowAuxiliary] = useState(false);
  const [targetChoices, setTargetChoices] = useState<Record<string, string>>(
    {},
  );

  const candidates = library?.candidates ?? noCandidates;
  const installations = library?.installations ?? noInstallations;
  const shortcutMatches = library?.shortcutMatches ?? [];
  const selectableCount = candidates.filter(isSelectable).length;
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
    () =>
      sortGroups(
        filterGroups(displayGroups, query, filter).filter(({ target }) =>
          !missingArtwork || (!artworkUnavailable && hasNoSavedArtwork(candidateArtwork.byCandidateId.get(target.id))),
        ),
        preferences.sort,
      ),
    [displayGroups, filter, preferences.sort, query, missingArtwork, artworkUnavailable, candidateArtwork.byCandidateId],
  );
  const {
    selectionMode,
    setSelectionMode,
    selected,
    setSelected,
    selectedCandidates,
    visibleSelectable,
    hiddenSelectedCount,
    allVisibleSelected,
    toggle,
    cancelSelectionMode: resetSelectionMode,
    toggleVisibleSelection,
    clearSelection,
  } = useLibrarySelection(candidates, visibleGroups);
  const reviewTargets = reportOpen ? [] : selectionMode ? selectedCandidates : visibleSelectable;
  const allArtworkTargets = useMemo(() => {
    const groups = showAuxiliary
      ? buildLibraryGroups(installations, candidates, targetChoices, false)
      : displayGroups;
    return groups.map((group) => group.target);
  }, [showAuxiliary, installations, candidates, targetChoices, displayGroups]);
  const missingArtworkTargets = allArtworkTargets.filter(({ id }) => hasNoSavedArtwork(candidateArtwork.byCandidateId.get(id)));
  const artworkStatus = applyingArtwork && artworkProgress
    ? `Applying artwork · ${artworkProgress.completed}/${artworkProgress.total}`
    : artworkMessage ?? notice;
  const { targetError, setTargetError, changeTarget } = useLibraryTargetSave({
    candidates,
    selected,
    setSelected,
    inspectorId,
    setInspectorId,
    saveInstallation,
    targetChoices,
    setTargetChoices,
  });

  const inspectorGroup =
    displayGroups.find(
      (group) =>
        group.target.id === inspectorId ||
        group.targets.some((target) => target.id === inspectorId),
    ) ?? null;
  const inspectorCandidate =
    inspectorGroup?.targets.find((target) => target.id === inspectorId) ??
    inspectorGroup?.target ??
    null;
  const inspectorInstallationId =
    inspectorGroup?.installation?.id ?? inspectorGroup?.id ?? null;
  const installationCandidates = inspectorInstallationId
    ? candidates.filter(
        (candidate) =>
          candidate.installationId === inspectorInstallationId ||
          candidate.id === inspectorInstallationId,
      )
    : [];
  const inspectorShortcutMatch = inspectorCandidate
    ? (shortcutMatches.find(
        (match) => match.candidateId === inspectorCandidate.id,
      ) ?? null)
    : null;

  const warningMessage =
    library?.warnings
      .filter((warning) => !warning.startsWith("No scan has been run yet"))
      .join(" · ") ?? "";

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

  function openInspector(candidate: Candidate) {
    if (selectionMode) {
      return;
    }
    inspectorReturnFocusRef.current =
      document.activeElement instanceof HTMLElement
        ? document.activeElement
        : null;
    setInspectorId(candidate.id);
  }

  function closeInspector() {
    setInspectorId(null);
    const previous = inspectorReturnFocusRef.current;
    inspectorReturnFocusRef.current = null;
    if (previous) {
      window.requestAnimationFrame(() => previous.focus({ preventScroll: true }));
    }
  }

  function enterSelectionMode() {
    setSelectionMode(true);
    setInspectorId(null);
    inspectorReturnFocusRef.current = null;
  }

  function cancelSelectionMode() {
    resetSelectionMode();
    clearArtworkMessage();
    selectionButtonRef.current?.focus({ preventScroll: true });
  }

  function resetFilters() {
    setQuery("");
    setFilter("all");
    setMissingArtwork(false);
  }

  function openReport() {
    setReportOpen(true);
    setInspectorId(null);
    contentRef.current?.scrollTo({ top: 0 });
  }

  function requestImport(targets: Candidate[]) {
    if (targets.length === 0) {
      return;
    }
    setImportCandidates(targets);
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

  async function retryTargetSave() {
    if (!targetError) {
      return;
    }
    const group = displayGroups.find(
      (value) => value.id === targetError.groupId,
    );
    if (group?.targets.some((target) => target.id === targetError.candidateId)) {
      await changeTarget(group, targetError.candidateId);
    } else {
      setTargetError(null);
    }
  }

  return (
    <>
      <div
        className="flex h-full min-h-0 flex-col"
        inert={Boolean(inspectorCandidate) || importOpen || artworkConfirmation}
        onKeyDown={(event) => {
          if (event.key === "Escape" && selectionMode && !event.defaultPrevented) {
            event.preventDefault();
            cancelSelectionMode();
          }
        }}
      >
      <LibraryHeader
        gameCount={displayGroups.length}
        scanFolderCount={roots.length}
        selectableCount={selectableCount}
        selectionMode={selectionMode}
        selectionButtonRef={selectionButtonRef}
        reviewCount={reviewTargets.length}
        artworkLoading={candidateArtwork.loading || applyingArtwork}
        reviewHint={reportOpen ? "Close the discovery report to review games" : selectionMode
          ? "Review selected games before adding to Steam"
          : "Review eligible games shown before adding to Steam"}
        onReviewImport={() => requestImport(reviewTargets)}
        artworkDisabled={(allArtworkTargets.length === 0 && selectedCandidates.length === 0) || applyingArtwork || loading || artworkUnavailable}
        artworkButtonRef={artworkButtonRef}
        onApplyArtwork={() => setArtworkConfirmation(true)}
        scanning={scanning}
        cancellingScan={cancellingScan}
        status={
          <LibraryHeaderStatus
            message={artworkStatus}
            warning={warningMessage}
            scanning={scanning}
            cancellingScan={cancellingScan}
            progress={progress}
            catalogStatus={catalogStatus}
            onRetryCatalog={onRetryCatalog}
          />
        }
        onToggleSelection={() =>
          selectionMode ? cancelSelectionMode() : enterSelectionMode()
        }
        onRescan={() => {
          clearArtworkMessage();
          void startScan();
        }}
        onCancelScan={() => void cancelScan()}
      />
      <LibraryToolbar
        query={query}
        onQueryChange={setQuery}
        filter={filter}
        onFilterChange={setFilter}
        missingArtwork={missingArtwork}
        artworkFilterUnavailable={artworkUnavailable}
        onToggleMissingArtwork={() => setMissingArtwork((value) => !value)}
        view={preferences.view}
        onViewChange={setView}
        density={preferences.density}
        onDensityChange={setDensity}
        sort={preferences.sort}
        onSortChange={setSort}
        showAuxiliary={showAuxiliary}
        onToggleAuxiliary={() => setShowAuxiliary((value) => !value)}
        reportOpen={reportOpen}
        onToggleReport={() => setReportOpen((value) => !value)}
        shownCount={visibleGroups.length}
      />

        <div className="flex min-h-0 min-w-0 flex-1 flex-col">
          <div ref={contentRef} className="min-h-0 flex-1 overflow-y-auto overscroll-contain [scrollbar-gutter:stable]">
            <div className="mx-auto w-full max-w-[1500px] px-4 py-5 md:px-6">
              {reportOpen ? (
                <InstallationReport
                  installations={installations}
                  candidates={candidates}
                  shortcutMatches={shortcutMatches}
                  scannedAt={library?.scannedAt}
                  scanFolderCount={roots.length}
                  onSave={saveInstallation}
                  onValidate={validateInstallations}
                  onClose={() => setReportOpen(false)}
                />
              ) : null}
              <LibraryErrorBanners
                libraryError={error}
                scanError={scanError}
                targetError={inspectorGroup?.id === targetError?.groupId ? null : targetError}
                rootsError={rootsError}
                artworkError={candidateArtwork.error}
                onRetryLibrary={reload}
                onRetryScan={() => void startScan()}
                onRetryTarget={retryTargetSave}
                onDismissRoots={clearRootsError}
                onRetryArtwork={candidateArtwork.reload}
              />

              <LibraryShelf
                loading={loading}
                hasLibrary={library !== null}
                scanning={scanning}
                candidateCount={candidates.length}
                rootsCount={roots.length}
                visibleGroups={visibleGroups}
                view={preferences.view}
                density={preferences.density}
                selected={selected}
                activeCandidateId={inspectorId}
                selectionMode={selectionMode}
                artworkByCandidateId={candidateArtwork.byCandidateId}
                artworkLoading={candidateArtwork.loading}
                onOpen={openInspector}
                onToggle={toggle}
                onOpenSettings={onOpenSettings}
                onRescan={() => void startScan()}
                onResetFilters={resetFilters}
              />
            </div>
          </div>

          {selectionMode ? (
            <SelectionFooter
              selectedCount={selectedCandidates.length}
              hiddenCount={hiddenSelectedCount}
              allVisibleSelected={allVisibleSelected}
              visibleSelectableCount={visibleSelectable.length}
              onToggleVisible={toggleVisibleSelection}
              onClear={() => {
                clearSelection();
                clearArtworkMessage();
              }}
              onResetFilters={resetFilters}
            />
          ) : null}

        </div>
      </div>

      {inspectorGroup && inspectorCandidate ? (
        <GameInspector
          key={inspectorCandidate.id}
          api={api}
          candidate={inspectorCandidate}
          group={inspectorGroup}
          installation={inspectorGroup.installation}
          installationCandidates={installationCandidates}
          shortcutMatch={inspectorShortcutMatch}
          artwork={candidateArtwork.byCandidateId.get(inspectorCandidate.id) ?? null}
          onArtworkSaved={candidateArtwork.replace}
          onClose={closeInspector}
          onSave={saveCandidate}
          onRemoveManual={removeManualCandidate}
          onChangeTarget={(candidateId) => changeTarget(inspectorGroup, candidateId)}
          targetError={targetError?.groupId === inspectorGroup.id ? targetError.message : undefined}
          onRetryTarget={retryTargetSave}
          onOpenReport={openReport}
          onRequestImport={(candidate) => requestImport([candidate])}
        />
      ) : null}

      {artworkConfirmation ? (
        <BulkArtworkDialog
          all={allArtworkTargets}
          missing={missingArtworkTargets}
          selected={selectedCandidates}
          onClose={() => {
            setArtworkConfirmation(false);
            window.requestAnimationFrame(() => artworkButtonRef.current?.focus({ preventScroll: true }));
          }}
          onConfirm={(targets) => {
            setArtworkConfirmation(false);
            if (!artworkUnavailable) void applyOfficialArtwork(targets);
          }}
        />
      ) : null}

      {importOpen ? (
        <ImportReviewDialog
          api={api}
          candidates={importCandidates}
          artworkByCandidateId={candidateArtwork.byCandidateId}
          onImported={finishImport}
          onClose={closeImport}
        />
      ) : null}
    </>
  );
}
