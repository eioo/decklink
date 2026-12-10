import { useEffect, useId, useRef, useState, type FormEvent } from "react";
import { Button } from "../../components/Button";
import { Dialog } from "../../components/Dialog";
import { ErrorBanner } from "../../components/ErrorBanner";
import { Icon } from "../../components/Icon";
import { Select } from "../../components/Select";
import { ArtworkPicker } from "../artwork/ArtworkPicker";
import { SteamMatchDialog } from "../artwork/SteamMatchDialog";
import { CandidateArtworkPanel } from "./CandidateArtworkPanel";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import type { CandidateArtwork } from "../../types/artwork";
import type { Candidate, CandidateEdit, Installation, ShortcutMatch } from "../../types/library";
import type { CompatibilityTool, SteamCandidate } from "../../types/steam";
import { groupTargetLabel, type LibraryGroup } from "./libraryGroups";
import { InspectorCompatibility } from "./inspector/InspectorCompatibility";
import { InspectorDetectionDetails } from "./inspector/InspectorDetectionDetails";
import { InspectorEditFooter } from "./inspector/InspectorEditFooter";
import { InspectorHero } from "./inspector/InspectorHero";
import { InspectorDisclosure, InspectorSection } from "./inspector/InspectorParts";
import { InspectorProperties } from "./inspector/InspectorProperties";
import { InspectorTitle } from "./inspector/InspectorTitle";

type GameInspectorProps = {
  api: DeckLinkApi;
  candidate: Candidate;
  group: LibraryGroup;
  installation: Installation | null;
  installationCandidates: Candidate[];
  shortcutMatch: ShortcutMatch | null;
  artwork: CandidateArtwork | null;
  onArtworkSaved: (artwork: CandidateArtwork[]) => void;
  onClose: () => void;
  onSave: (edit: CandidateEdit) => Promise<Candidate | undefined>;
  onRemoveManual: (id: string) => Promise<void>;
  onChangeTarget: (candidateId: string) => Promise<void>;
  targetError?: string;
  onRetryTarget: () => Promise<void>;
  onOpenReport: () => void;
  onRequestImport: (candidate: Candidate) => void;
};

export function GameInspector({
  api,
  candidate,
  group,
  installation,
  installationCandidates,
  shortcutMatch,
  artwork,
  onArtworkSaved,
  onClose,
  onSave,
  onRemoveManual,
  onChangeTarget,
  targetError,
  onRetryTarget,
  onOpenReport,
  onRequestImport,
}: GameInspectorProps) {
  const headingId = useId();
  const formId = useId();
  const closeRef = useRef<HTMLButtonElement>(null);
  const officialButtonRef = useRef<HTMLButtonElement>(null);
  const beforeDiscardRef = useRef<HTMLElement | null>(null);
  const [confirmDiscard, setConfirmDiscard] = useState(false);
  const [targetBusy, setTargetBusy] = useState(false);
  const [savedNotice, setSavedNotice] = useState("");
  const [steamNameFeedback, setSteamNameFeedback] = useState(0);
  const [title, setTitle] = useState(candidate.title);
  const [executable, setExecutable] = useState(candidate.executable);
  const [workingDirectory, setWorkingDirectory] = useState(candidate.workingDirectory);
  const [launchOptions, setLaunchOptions] = useState(candidate.launchOptions);
  const [compatibilityTool, setCompatibilityTool] = useState(candidate.compatibilityTool ?? "");
  const [compatibilityTools, setCompatibilityTools] = useState<CompatibilityTool[]>([]);
  const [compatibilityError, setCompatibilityError] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [artworkError, setArtworkError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [officialBusy, setOfficialBusy] = useState(false);
  const [deletingArtwork, setDeletingArtwork] = useState(false);
  const [artworkOpen, setArtworkOpen] = useState(false);
  const [steamMatches, setSteamMatches] = useState<SteamCandidate[] | null>(null);
  const [confirmRemove, setConfirmRemove] = useState(false);
  const windowsExecutable = executable.trim().toLocaleLowerCase().endsWith(".exe");
  const dirty =
    title !== candidate.title ||
    executable !== candidate.executable ||
    workingDirectory !== candidate.workingDirectory ||
    launchOptions !== candidate.launchOptions ||
    (windowsExecutable ? compatibilityTool : "") !== (candidate.compatibilityTool ?? "");
  const excluded = installationCandidates.filter((value) => value.auxiliary || value.ignored);

  function finishEditing() {
    window.requestAnimationFrame(() => {
      closeRef.current?.focus({ preventScroll: true });
    });
  }

  function resetEdits() {
    setTitle(candidate.title);
    setExecutable(candidate.executable);
    setWorkingDirectory(candidate.workingDirectory);
    setLaunchOptions(candidate.launchOptions);
    setCompatibilityTool(candidate.compatibilityTool ?? "");
    setError(null);
    setConfirmDiscard(false);
    finishEditing();
  }

  function requestClose() {
    if (officialBusy || steamMatches) return;
    if (dirty && !confirmDiscard) {
      beforeDiscardRef.current =
        document.activeElement instanceof HTMLElement ? document.activeElement : null;
      setConfirmDiscard(true);
    } else if (!dirty) {
      onClose();
    }
  }

  async function saveTarget(action: () => Promise<void>) {
    setTargetBusy(true);
    try {
      await action();
    } finally {
      setTargetBusy(false);
    }
  }

  useEffect(() => {
    if (!windowsExecutable) {
      return;
    }

    let active = true;
    void api
      .listCompatibilityTools()
      .then((tools) => {
        if (active) {
          setCompatibilityTools(tools);
        }
      })
      .catch((caught: unknown) => {
        if (active) {
          setCompatibilityTools([]);
          setCompatibilityError(errorMessage(caught, "Could not list installed Proton versions."));
        }
      });

    return () => {
      active = false;
    };
  }, [api, windowsExecutable]);

  async function applyOfficialArtwork(query = title) {
    setArtworkError(null);
    setOfficialBusy(true);
    setSteamMatches((current) => (current === null ? null : []));
    try {
      const outcome = await api.applyOfficialArtwork(candidate.id, query, true);
      if (outcome.kind === "applied") {
        onArtworkSaved(outcome.artworks);
        setSteamMatches(null);
        return;
      }
      setSteamMatches(outcome.candidates);
      setArtworkError(outcome.error ?? null);
    } catch (caught) {
      setArtworkError(errorMessage(caught, "Could not load official artwork."));
    } finally {
      setOfficialBusy(false);
    }
  }

  async function deleteArtwork() {
    setArtworkError(null);
    setDeletingArtwork(true);
    try {
      const artworks = await api.clearCandidateArtwork(candidate.id);
      onArtworkSaved(artworks);
      setSteamMatches(null);
    } catch (caught) {
      setArtworkError(errorMessage(caught, "Could not delete the artwork selection."));
    } finally {
      setDeletingArtwork(false);
    }
  }

  async function chooseSteamMatch(match: SteamCandidate, updateName: boolean) {
    setArtworkError(null);
    setOfficialBusy(true);
    try {
      await api.steamConfirmMatch(candidate.id, match.appId);
      const outcome = await api.applyOfficialArtwork(candidate.id, match.name);
      if (outcome.kind === "applied") {
        onArtworkSaved(outcome.artworks);
        let renameError: string | null = null;
        if (updateName) {
          try {
            // Save only the name; leave unrelated inspector drafts pending.
            if (match.name === candidate.title) {
              setTitle(candidate.title);
            } else {
              const saved = await onSave({
                id: candidate.id,
                title: match.name,
                executable: candidate.executable,
                workingDirectory: candidate.workingDirectory,
                launchOptions: candidate.launchOptions,
                compatibilityTool: candidate.compatibilityTool ?? "",
              });
              if (!saved) throw new Error("This game is no longer in the library.");
              setTitle(saved.title);
              setSavedNotice("");
              setSteamNameFeedback((count) => count + 1);
            }
          } catch (caught) {
            renameError = `Artwork saved, but the game name wasn't updated. ${errorMessage(caught, "Try editing the display name manually.")}`;
          }
        }
        closeSteamMatches();
        setArtworkError(renameError);
        return;
      }
      setSteamMatches(outcome.candidates);
      setArtworkError(
        "The Steam catalog still returned multiple matches. Try a different title or use SteamGridDB.",
      );
    } catch (caught) {
      setArtworkError(errorMessage(caught, "Could not apply the selected Steam match."));
    } finally {
      setOfficialBusy(false);
    }
  }

  function closeSteamMatches() {
    setSteamMatches(null);
    setArtworkError(null);
    window.requestAnimationFrame(() => officialButtonRef.current?.focus({ preventScroll: true }));
  }

  async function openReview() {
    if (
      candidate.status === "unavailable" ||
      saving ||
      officialBusy ||
      targetBusy ||
      confirmDiscard
    ) {
      return;
    }
    if (candidate.status !== "in-steam" || !dirty) {
      onRequestImport(candidate);
      return;
    }
    if (!title.trim()) {
      setError("Enter a display name before updating Steam.");
      return;
    }

    setError(null);
    setSavedNotice("");
    setSaving(true);
    try {
      const saved = await onSave({
        id: candidate.id,
        title,
        executable,
        workingDirectory,
        launchOptions,
        compatibilityTool: windowsExecutable ? compatibilityTool : "",
      });
      if (!saved) {
        throw new Error("This game is no longer in the library.");
      }
      setTitle(saved.title);
      setExecutable(saved.executable);
      setWorkingDirectory(saved.workingDirectory);
      setLaunchOptions(saved.launchOptions);
      setCompatibilityTool(saved.compatibilityTool ?? "");
      setSavedNotice("Changes saved in DeckLink.");
      setConfirmDiscard(false);
      finishEditing();
      onRequestImport(saved);
    } catch (caught) {
      setError(errorMessage(caught, "Could not save this game."));
    } finally {
      setSaving(false);
    }
  }

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!dirty || saving || officialBusy || targetBusy || confirmDiscard || !title.trim()) return;
    setError(null);
    setSavedNotice("");
    setSaving(true);
    try {
      const saved = await onSave({
        id: candidate.id,
        title,
        executable,
        workingDirectory,
        launchOptions,
        compatibilityTool: windowsExecutable ? compatibilityTool : "",
      });
      if (saved) {
        setTitle(saved.title);
        setExecutable(saved.executable);
        setWorkingDirectory(saved.workingDirectory);
        setLaunchOptions(saved.launchOptions);
        setCompatibilityTool(saved.compatibilityTool ?? "");
      }
      setSavedNotice("Changes saved in DeckLink.");
      setConfirmDiscard(false);
      finishEditing();
    } catch (caught) {
      setError(errorMessage(caught, "Could not save this game."));
    } finally {
      setSaving(false);
    }
  }

  async function removeManual() {
    if (!confirmRemove) {
      setConfirmRemove(true);
      return;
    }

    setError(null);
    setSaving(true);
    try {
      await onRemoveManual(candidate.id);
      onClose();
    } catch (caught) {
      setError(errorMessage(caught, "Could not remove this manual selection."));
    } finally {
      setSaving(false);
    }
  }

  const primaryLabel =
    candidate.status === "in-steam"
      ? "Update in Steam library"
      : candidate.status === "conflict"
        ? "Review in Steam"
        : "Import to Steam";

  return (
    <Dialog
      placement="right"
      labelledBy={headingId}
      initialFocusRef={closeRef}
      onClose={requestClose}
      closeDisabled={saving || officialBusy || targetBusy}
      bodyClassName="min-h-0 flex-1 overflow-y-auto overscroll-contain [scrollbar-gutter:stable]"
      header={
        <div className="flex h-12 shrink-0 items-center justify-between gap-2 border-b border-line-subtle px-4">
          <h2 id={headingId} className="text-xs font-semibold text-fg-muted">
            Game details
          </h2>
          <Button
            ref={closeRef}
            variant="ghost"
            size="sm"
            iconOnly
            onClick={requestClose}
            disabled={saving || officialBusy || targetBusy}
            aria-label="Close game details"
            title="Close"
            className="size-10"
          >
            <Icon name="close" className="size-[18px]" />
          </Button>
        </div>
      }
      footer={
        !steamMatches && (dirty || saving || error || confirmDiscard) ? (
          <InspectorEditFooter
            formId={formId}
            dirty={dirty}
            saving={saving || officialBusy}
            valid={Boolean(title.trim())}
            error={error}
            confirmDiscard={confirmDiscard}
            onReset={resetEdits}
            onKeepEditing={() => {
              setConfirmDiscard(false);
              (beforeDiscardRef.current ?? closeRef.current)?.focus({
                preventScroll: true,
              });
            }}
            onDiscardAndClose={onClose}
          />
        ) : null
      }
    >
      <form
        id={formId}
        inert={steamMatches !== null}
        className="px-4 pb-4"
        onSubmit={(event) => void submit(event)}
      >
        <div className="pt-4">
          <InspectorHero candidate={candidate} artwork={artwork} />
        </div>

        <InspectorTitle
          candidate={candidate}
          title={title}
          steamNameFeedback={steamNameFeedback}
          busy={saving || officialBusy || targetBusy}
          onChange={(value) => {
            setSavedNotice("");
            setTitle(value);
          }}
        />
        <p role="status" className="text-xs text-fg-muted">
          {savedNotice}
        </p>

        {shortcutMatch ? (
          <p className="mt-2 rounded-md border border-line-subtle bg-sunken px-2.5 py-2 text-[11px] text-fg-muted">
            Existing shortcut: {shortcutMatch.appName} · App ID {shortcutMatch.appId}
          </p>
        ) : null}

        <Button
          variant="primary"
          className="mt-2 mb-4 min-h-11 w-full"
          onClick={() => void openReview()}
          disabled={
            candidate.status === "unavailable" ||
            saving ||
            officialBusy ||
            targetBusy ||
            (candidate.status !== "in-steam" && dirty)
          }
          title={
            candidate.status === "unavailable"
              ? "This executable is not currently readable"
              : candidate.status === "in-steam"
                ? "Save changes in DeckLink and review the existing Steam shortcut"
                : dirty
                  ? "Save or discard your edits first"
                  : "Review the shortcut before DeckLink writes to Steam"
          }
        >
          <Icon name={candidate.status === "in-steam" ? "link" : "plus"} className="size-[18px]" />
          {candidate.status === "unavailable" ? "Executable unavailable" : primaryLabel}
        </Button>

        <InspectorDisclosure title="Artwork" icon="image" initiallyOpen>
          <CandidateArtworkPanel
            artwork={artwork}
            gameTitle={candidate.title}
            disabled={saving || targetBusy}
            busy={officialBusy}
            deleting={deletingArtwork}
            titleReady={title.trim().length > 0}
            error={artworkError}
            officialButtonRef={officialButtonRef}
            onChoose={() => setArtworkOpen(true)}
            onUseOfficial={() => void applyOfficialArtwork()}
            onDelete={() => void deleteArtwork()}
          />
        </InspectorDisclosure>

        {group.targets.length > 1 ? (
          <InspectorSection title="Launch target">
            <Select
              aria-label="Launch target"
              value={candidate.id}
              onChange={(event) => {
                const id = event.currentTarget.value;
                void saveTarget(() => onChangeTarget(id));
              }}
              disabled={dirty || saving || officialBusy || targetBusy}
              title={dirty ? "Save or discard your edits first" : undefined}
            >
              {group.targets.map((target) => (
                <option key={target.id} value={target.id}>
                  {groupTargetLabel(target)}
                </option>
              ))}
            </Select>
            {targetError ? (
              <ErrorBanner
                className="mt-2"
                title="Launch target not saved"
                message={targetError}
                onRetry={dirty || targetBusy ? undefined : () => void saveTarget(onRetryTarget)}
              />
            ) : null}
          </InspectorSection>
        ) : null}

        <InspectorDisclosure title="Launch settings" icon="settings">
          <fieldset disabled={saving || officialBusy || targetBusy} className="min-w-0 space-y-3">
            <InspectorProperties
              executable={executable}
              workingDirectory={workingDirectory}
              launchOptions={launchOptions}
              onExecutableChange={(value) => {
                setExecutable(value);
                setCompatibilityError(null);
              }}
              onWorkingDirectoryChange={setWorkingDirectory}
              onLaunchOptionsChange={setLaunchOptions}
            />
            {windowsExecutable ? (
              <InspectorCompatibility
                value={compatibilityTool}
                tools={compatibilityTools}
                error={compatibilityError}
                onChange={setCompatibilityTool}
              />
            ) : null}
          </fieldset>
        </InspectorDisclosure>

        <InspectorDetectionDetails
          candidate={candidate}
          installation={installation}
          excluded={excluded}
          onOpenReport={dirty || saving || officialBusy || targetBusy ? undefined : onOpenReport}
        />

        {candidate.manual ? (
          <InspectorDisclosure title="Remove from DeckLink" icon="trash">
            <p className="text-[11px] leading-relaxed text-fg-muted">
              Removes this manual selection from DeckLink. Game files are not deleted.
            </p>
            <Button
              variant={confirmRemove ? "danger" : "secondary"}
              size="sm"
              className="mt-2"
              onClick={() => void removeManual()}
              disabled={dirty || saving || officialBusy || targetBusy}
            >
              <Icon name="trash" className="size-[18px]" />
              {confirmRemove ? "Confirm removal" : "Remove manual selection"}
            </Button>
            {confirmRemove ? (
              <Button
                variant="ghost"
                size="sm"
                className="mt-2"
                onClick={() => setConfirmRemove(false)}
                disabled={saving}
              >
                Keep selection
              </Button>
            ) : null}
          </InspectorDisclosure>
        ) : null}
      </form>

      {artworkOpen ? (
        <ArtworkPicker
          api={api}
          candidate={candidate}
          existing={artwork}
          onSaved={onArtworkSaved}
          onClose={() => setArtworkOpen(false)}
        />
      ) : null}

      {steamMatches ? (
        <SteamMatchDialog
          candidates={steamMatches}
          busy={officialBusy}
          initialQuery={title}
          error={artworkError}
          onSearch={(query) => void applyOfficialArtwork(query)}
          onChoose={(match, updateName) => void chooseSteamMatch(match, updateName)}
          onClose={closeSteamMatches}
        />
      ) : null}
    </Dialog>
  );
}
