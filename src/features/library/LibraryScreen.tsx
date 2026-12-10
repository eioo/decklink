import { useEffect, useMemo, useRef, useState } from "react";
import { useCandidateArtwork } from "../artwork/useCandidateArtwork";
import type { ScanRootsController } from "../discovery/useScanRoots";
import { ImportReviewDialog } from "../import/ImportReviewDialog";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import type { Candidate, Installation } from "../../types/library";
import type { SteamCatalogStatus } from "../../types/steam";
import { InstallationReport } from "./InstallationReport";
import { LibraryErrorBanners } from "./LibraryErrorBanners";
import { LibraryHeader } from "./LibraryHeader";
import { LibraryInspector } from "./LibraryInspector";
import { LibraryShelf } from "./LibraryShelf";
import { LibraryStatusBar } from "./LibraryStatusBar";
import { LibraryToolbar } from "./LibraryToolbar";
import { SelectionFooter } from "./SelectionFooter";
import { isSelectable, type LibraryFilter } from "./libraryFilters";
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
};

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
  const contentRef = useRef<HTMLDivElement>(null);
  const inspectorReturnFocusRef = useRef<HTMLElement | null>(null);
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<LibraryFilter>("all");
  const { preferences, setView, setDensity, setSort } =
    useLibraryViewPreferences();
  const {
    applyingArtwork,
    artworkProgress,
    artworkMessage,
    applyOfficialArtwork: applyOfficialArtworkToSelected,
    clearArtworkMessage,
  } = useBulkOfficialArtwork(api, candidateArtwork.replace);
  const [inspectorId, setInspectorId] = useState<string | null>(null);
  const [folderError, setFolderError] = useState<string | null>(null);
  const [executableError, setExecutableError] = useState<string | null>(null);
  const [addingExecutable, setAddingExecutable] = useState(false);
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
        filterGroups(displayGroups, query, filter),
        preferences.sort,
      ),
    [displayGroups, filter, preferences.sort, query],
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
    selectVisible,
    selectUnimported,
    clearSelection,
  } = useLibrarySelection(candidates, visibleGroups);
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
  const filtersActive = query.trim().length > 0 || filter !== "all";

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
  const baseMessage = notice
    ? notice
    : warningMessage
      ? warningMessage
      : roots.length === 0
        ? "Choose a games folder to begin"
        : "Library ready";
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
      window.requestAnimationFrame(() => previous.focus());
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
  }

  function resetFilters() {
    setQuery("");
    setFilter("all");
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

  function reviewImport() {
    requestImport(selectedCandidates);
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

  function retryTargetSave() {
    if (!targetError) {
      return;
    }
    const group = displayGroups.find(
      (value) => value.id === targetError.groupId,
    );
    if (group?.targets.some((target) => target.id === targetError.candidateId)) {
      void changeTarget(group, targetError.candidateId);
    } else {
      setTargetError(null);
    }
  }

  return (
    <div
      className="flex h-full min-h-0 flex-col"
      onKeyDown={(event) => {
        if (
          event.key === "Escape" &&
          selectionMode &&
          !importOpen &&
          !event.defaultPrevented
        ) {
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
        scanning={scanning}
        rootsBusy={rootsBusy}
        addingExecutable={addingExecutable}
        onToggleSelection={() =>
          selectionMode ? cancelSelectionMode() : enterSelectionMode()
        }
        onRescan={() => void startScan()}
        onAddFolder={() => void addFolder()}
        onAddExecutable={() => void addExecutableManually()}
      />
      <LibraryToolbar
        query={query}
        onQueryChange={setQuery}
        filter={filter}
        onFilterChange={setFilter}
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
        filtersActive={filtersActive}
      />

      <div className="flex min-h-0 flex-1">
        <div className="flex min-w-0 flex-1 flex-col">
          <div ref={contentRef} className="min-h-0 flex-1 overflow-y-auto">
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
                folderError={folderError}
                executableError={executableError}
                targetError={targetError}
                rootsError={rootsError}
                artworkError={candidateArtwork.error}
                onRetryLibrary={reload}
                onRetryScan={() => void startScan()}
                onRetryFolder={() => void addFolder()}
                onRetryExecutable={() => void addExecutableManually()}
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
                onAddFolder={() => void addFolder()}
                onAddExecutable={() => void addExecutableManually()}
                onRescan={() => void startScan()}
                onResetFilters={resetFilters}
              />
            </div>
          </div>

          {selectionMode ? (
            <SelectionFooter
              selectedCount={selectedCandidates.length}
              hiddenCount={hiddenSelectedCount}
              selectableCount={selectableCount}
              allVisibleSelected={allVisibleSelected}
              visibleSelectableCount={visibleSelectable.length}
              applyingArtwork={applyingArtwork}
              artworkProgress={artworkProgress}
              artworkLoading={candidateArtwork.loading}
              onToggleVisible={selectVisible}
              onSelectUnimported={selectUnimported}
              onClear={() => {
                clearSelection();
                clearArtworkMessage();
              }}
              onCancel={cancelSelectionMode}
              onReviewImport={reviewImport}
              onApplyOfficialArtwork={() =>
                void applyOfficialArtworkToSelected(selectedCandidates)
              }
              onResetFilters={resetFilters}
            />
          ) : null}

          <LibraryStatusBar
            message={artworkMessage ?? baseMessage}
            warning={secondaryWarning}
            scanning={scanning}
            progress={progress}
            onCancelScan={() => void cancelScan()}
            catalogStatus={catalogStatus}
            onRetryCatalog={onRetryCatalog}
          />
        </div>

        {inspectorGroup && inspectorCandidate ? (
          <LibraryInspector
            api={api}
            candidate={inspectorCandidate}
            group={inspectorGroup}
            installation={inspectorGroup.installation}
            installationCandidates={installationCandidates}
            shortcutMatch={inspectorShortcutMatch}
            artwork={
              candidateArtwork.byCandidateId.get(inspectorCandidate.id) ?? null
            }
            onArtworkSaved={candidateArtwork.replace}
            onClose={closeInspector}
            onSave={saveCandidate}
            onRemoveManual={removeManualCandidate}
            onChangeTarget={(candidateId) =>
              void changeTarget(inspectorGroup, candidateId)
            }
            onOpenReport={openReport}
            onRequestImport={(candidate) => requestImport([candidate])}
          />
        ) : null}
      </div>

      {importOpen ? (
        <ImportReviewDialog
          api={api}
          candidates={importCandidates}
          artworkByCandidateId={candidateArtwork.byCandidateId}
          onImported={finishImport}
          onClose={closeImport}
        />
      ) : null}
    </div>
  );
}
