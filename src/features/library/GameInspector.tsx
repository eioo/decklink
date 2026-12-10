import { useEffect, useId, useRef, useState, type FormEvent } from "react";
import { Button } from "../../components/Button";
import { ErrorBanner } from "../../components/ErrorBanner";
import { Icon } from "../../components/Icon";
import { Select } from "../../components/Select";
import { ArtworkPicker } from "../artwork/ArtworkPicker";
import { SteamMatchDialog } from "../artwork/SteamMatchDialog";
import { CandidateArtworkPanel } from "./CandidateArtworkPanel";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import type { CandidateArtwork } from "../../types/artwork";
import type {
  Candidate,
  CandidateEdit,
  Installation,
  ShortcutMatch,
} from "../../types/library";
import type { CompatibilityTool, SteamCandidate } from "../../types/steam";
import { groupTargetLabel, type LibraryGroup } from "./libraryGroups";
import { LibraryStatusLine } from "./LibraryItemParts";
import { InspectorDetectionDetails } from "./inspector/InspectorDetectionDetails";
import { InspectorHero } from "./inspector/InspectorHero";
import { InspectorSection } from "./inspector/InspectorParts";
import { InspectorProperties } from "./inspector/InspectorProperties";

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
  onSave: (edit: CandidateEdit) => Promise<void>;
  onRemoveManual: (id: string) => Promise<void>;
  onChangeTarget: (candidateId: string) => void;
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
  onOpenReport,
  onRequestImport,
}: GameInspectorProps) {
  const compatibilityId = useId();
  const closeRef = useRef<HTMLButtonElement>(null);
  const [title, setTitle] = useState(candidate.title);
  const [executable, setExecutable] = useState(candidate.executable);
  const [workingDirectory, setWorkingDirectory] = useState(
    candidate.workingDirectory,
  );
  const [launchOptions, setLaunchOptions] = useState(candidate.launchOptions);
  const [compatibilityTool, setCompatibilityTool] = useState(
    candidate.compatibilityTool ?? "",
  );
  const [compatibilityTools, setCompatibilityTools] = useState<
    CompatibilityTool[]
  >([]);
  const [compatibilityError, setCompatibilityError] = useState<string | null>(
    null,
  );
  const [error, setError] = useState<string | null>(null);
  const [artworkError, setArtworkError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [officialBusy, setOfficialBusy] = useState(false);
  const [deletingArtwork, setDeletingArtwork] = useState(false);
  const [artworkOpen, setArtworkOpen] = useState(false);
  const [steamMatches, setSteamMatches] = useState<SteamCandidate[]>([]);
  const [confirmRemove, setConfirmRemove] = useState(false);
  const windowsExecutable = executable.trim().toLocaleLowerCase().endsWith(".exe");
  const excluded = installationCandidates.filter(
    (value) => value.auxiliary || value.ignored,
  );

  useEffect(() => {
    closeRef.current?.focus();
  }, []);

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
          setCompatibilityError(
            errorMessage(caught, "Could not list installed Proton versions."),
          );
        }
      });

    return () => {
      active = false;
    };
  }, [api, windowsExecutable]);

  async function applyOfficialArtwork() {
    setArtworkError(null);
    setOfficialBusy(true);
    try {
      const outcome = await api.applyOfficialArtwork(candidate.id, title);
      if (outcome.kind === "applied") {
        onArtworkSaved(outcome.artworks);
        setSteamMatches([]);
        return;
      }
      if (outcome.candidates.length === 0) {
        setArtworkError("No plausible Steam match was found for this title.");
        return;
      }
      setSteamMatches(outcome.candidates);
    } catch (caught) {
      setArtworkError(
        errorMessage(caught, "Could not load official artwork."),
      );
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
      setSteamMatches([]);
    } catch (caught) {
      setArtworkError(
        errorMessage(caught, "Could not delete the artwork selection."),
      );
    } finally {
      setDeletingArtwork(false);
    }
  }

  async function chooseSteamMatch(appId: number) {
    setArtworkError(null);
    setOfficialBusy(true);
    try {
      await api.steamConfirmMatch(candidate.id, appId);
      const outcome = await api.applyOfficialArtwork(candidate.id, title);
      if (outcome.kind === "applied") {
        onArtworkSaved(outcome.artworks);
        setSteamMatches([]);
        return;
      }
      setSteamMatches(outcome.candidates);
      setArtworkError(
        "The Steam catalog still returned multiple matches. Choose a different title or use Choose artwork.",
      );
    } catch (caught) {
      setArtworkError(
        errorMessage(caught, "Could not apply the selected Steam match."),
      );
    } finally {
      setOfficialBusy(false);
    }
  }

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setError(null);
    setSaving(true);
    try {
      await onSave({
        id: candidate.id,
        title,
        executable,
        workingDirectory,
        launchOptions,
        compatibilityTool: windowsExecutable ? compatibilityTool : "",
      });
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

  const compatibilityOptions =
    compatibilityTool &&
    !compatibilityTools.some((tool) => tool.id === compatibilityTool)
      ? [
          { id: compatibilityTool, label: `Saved (${compatibilityTool})` },
          ...compatibilityTools,
        ]
      : compatibilityTools;
  const primaryLabel =
    candidate.status === "in-steam"
      ? "Manage shortcut"
      : candidate.status === "conflict"
        ? "Review in Steam"
        : "Add to Steam";

  return (
    <aside
      aria-label="Game details"
      className="flex h-full w-[328px] shrink-0 flex-col border-l border-line bg-surface max-[1099px]:fixed max-[1099px]:inset-y-0 max-[1099px]:right-0 max-[1099px]:top-14 max-[1099px]:z-40 max-[1099px]:w-[min(340px,calc(100vw-64px))] max-[1099px]:shadow-[0_18px_48px_rgba(0,0,0,0.5)]"
      onKeyDown={(event) => {
        if (event.key === "Escape") {
          event.preventDefault();
          onClose();
        }
      }}
    >
      <div className="flex h-12 shrink-0 items-center justify-between gap-2 border-b border-line-subtle px-4">
        <h2 className="text-xs font-semibold text-fg-muted">Game details</h2>
        <Button
          ref={closeRef}
          variant="ghost"
          size="sm"
          iconOnly
          onClick={onClose}
          aria-label="Close game details"
          title="Close"
          className="size-10"
        >
          <Icon name="close" className="size-[18px]" />
        </Button>
      </div>

      <form
        id="game-inspector-form"
        className="min-h-0 flex-1 overflow-y-auto px-4 pb-4"
        onSubmit={(event) => void submit(event)}
      >
        <div className="pt-4">
          <InspectorHero candidate={candidate} artwork={artwork} />
        </div>

        <h2 className="mt-3 text-[22px] font-semibold leading-tight tracking-[-0.03em] text-fg [overflow-wrap:anywhere]">
          {candidate.title}
        </h2>
        <div className="mt-1.5">
          <LibraryStatusLine candidate={candidate} />
        </div>

        {shortcutMatch ? (
          <p className="mt-2 rounded-md border border-line-subtle bg-sunken px-2.5 py-2 text-[11px] text-fg-muted">
            Existing shortcut: {shortcutMatch.appName} · App ID{" "}
            {shortcutMatch.appId}
          </p>
        ) : null}

        <Button
          variant="primary"
          className="mt-4 min-h-11 w-full"
          onClick={() => onRequestImport(candidate)}
          disabled={candidate.status === "unavailable"}
          title={
            candidate.status === "unavailable"
              ? "This executable is not currently readable"
              : "Review the shortcut before DeckLink writes to Steam"
          }
        >
          <Icon
            name={candidate.status === "in-steam" ? "link" : "plus"}
            className="size-[18px]"
          />
          {candidate.status === "unavailable"
            ? "Executable unavailable"
            : primaryLabel}
        </Button>

        <InspectorSection title="Launch target">
          <Select
            aria-label="Launch target"
            value={candidate.id}
            onChange={(event) => onChangeTarget(event.currentTarget.value)}
            disabled={group.targets.length < 2}
          >
            {group.targets.map((target) => (
              <option key={target.id} value={target.id}>
                {groupTargetLabel(target)}
              </option>
            ))}
          </Select>
          <p className="mt-1.5 break-all font-mono text-[11px] leading-relaxed text-fg-faint">
            {candidate.executable}
          </p>
          {group.targets.length > 1 ? (
            <p className="mt-1 text-[11px] text-fg-faint">
              Changing the target also updates the executable used for import.
            </p>
          ) : null}
        </InspectorSection>

        {windowsExecutable ? (
          <InspectorSection title="Compatibility">
            <label htmlFor={compatibilityId} className="sr-only">
              Steam compatibility
            </label>
            <Select
              id={compatibilityId}
              aria-label="Steam compatibility"
              value={compatibilityTool}
              onChange={(event) =>
                setCompatibilityTool(event.currentTarget.value)
              }
              title="Saved with this game and applied when the shortcut is imported into the running Steam client."
            >
              <option value="">Steam default</option>
              {compatibilityOptions.map((tool) => (
                <option key={tool.id} value={tool.id}>
                  {tool.label}
                </option>
              ))}
            </Select>
            {compatibilityError ? (
              <p className="mt-1 text-[11px] leading-relaxed text-danger">
                {compatibilityError}
              </p>
            ) : (
              <p className="mt-1 text-[11px] text-fg-faint">
                Applies when the shortcut is imported. Steam default keeps the
                client's own choice.
              </p>
            )}
          </InspectorSection>
        ) : null}

        <InspectorSection title="Artwork">
          <CandidateArtworkPanel
            artwork={artwork}
            disabled={saving}
            busy={officialBusy}
            deleting={deletingArtwork}
            titleReady={title.trim().length > 0}
            error={artworkError}
            onChoose={() => setArtworkOpen(true)}
            onUseOfficial={() => void applyOfficialArtwork()}
            onDelete={() => void deleteArtwork()}
          />
        </InspectorSection>

        <InspectorSection title="Game properties">
          <InspectorProperties
            title={title}
            executable={executable}
            workingDirectory={workingDirectory}
            launchOptions={launchOptions}
            onTitleChange={setTitle}
            onExecutableChange={(value) => {
              setExecutable(value);
              setCompatibilityError(null);
            }}
            onWorkingDirectoryChange={setWorkingDirectory}
            onLaunchOptionsChange={setLaunchOptions}
          />
        </InspectorSection>

        <InspectorDetectionDetails
          candidate={candidate}
          installation={installation}
          excluded={excluded}
          onOpenReport={onOpenReport}
        />

        {candidate.manual ? (
          <InspectorSection title="Remove from DeckLink">
            <p className="text-[11px] leading-relaxed text-fg-muted">
              Removes this manual selection from DeckLink. Game files are not
              deleted.
            </p>
            <Button
              variant={confirmRemove ? "danger" : "secondary"}
              size="sm"
              className="mt-2"
              onClick={() => void removeManual()}
              disabled={saving}
            >
              <Icon name="trash" className="size-[18px]" />
              {confirmRemove
                ? "Confirm removal"
                : "Remove manual selection"}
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
          </InspectorSection>
        ) : null}

        {error ? (
          <div className="pt-3">
            <ErrorBanner variant="inline" message={error} />
          </div>
        ) : null}
      </form>

      <div className="flex shrink-0 items-center justify-between gap-2 border-t border-line-subtle px-4 py-3">
        <Button variant="ghost" size="sm" onClick={onClose} disabled={saving}>
          Close
        </Button>
        <Button
          type="submit"
          form="game-inspector-form"
          variant="primary"
          size="sm"
          className="min-h-10"
          disabled={saving}
        >
          {saving ? "Saving…" : "Save changes"}
        </Button>
      </div>

      {artworkOpen ? (
        <ArtworkPicker
          api={api}
          candidate={candidate}
          existing={artwork}
          onSaved={onArtworkSaved}
          onClose={() => setArtworkOpen(false)}
        />
      ) : null}

      {steamMatches.length > 0 ? (
        <SteamMatchDialog
          candidates={steamMatches}
          busy={officialBusy}
          onChoose={(appId) => void chooseSteamMatch(appId)}
          onClose={() => setSteamMatches([])}
        />
      ) : null}
    </aside>
  );
}
