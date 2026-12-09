import {
  useEffect,
  useId,
  useRef,
  useState,
  type FormEvent,
  type KeyboardEvent as ReactKeyboardEvent,
} from "react";
import { Button } from "../../components/Button";
import { Icon } from "../../components/Icon";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import type { Candidate, CandidateEdit } from "../../types/library";

type CandidateEditorProps = {
  api: DeckLinkApi;
  candidate: Candidate;
  onClose: () => void;
  onSave: (edit: CandidateEdit) => Promise<void>;
  onRemoveManual: (id: string) => Promise<void>;
};

const fieldClass =
  "h-10 w-full rounded-md border border-line bg-window px-3 text-[13px] text-fg placeholder:text-fg-faint hover:border-line-hover focus:border-accent";

const pathFieldClass = `${fieldClass} font-mono text-xs`;

export function CandidateEditor({
  api,
  candidate,
  onClose,
  onSave,
  onRemoveManual,
}: CandidateEditorProps) {
  const titleId = useId();
  const headingId = useId();
  const executableId = useId();
  const workingDirectoryId = useId();
  const launchOptionsId = useId();
  const titleRef = useRef<HTMLInputElement>(null);
  const dialogRef = useRef<HTMLDivElement>(null);
  const [title, setTitle] = useState(candidate.title);
  const [executable, setExecutable] = useState(candidate.executable);
  const [workingDirectory, setWorkingDirectory] = useState(
    candidate.workingDirectory,
  );
  const [launchOptions, setLaunchOptions] = useState(candidate.launchOptions);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [browsing, setBrowsing] = useState(false);
  const [confirmRemove, setConfirmRemove] = useState(false);

  useEffect(() => {
    const previous = document.activeElement;
    titleRef.current?.focus();

    function handleKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") {
        onClose();
      }
    }

    document.addEventListener("keydown", handleKeyDown);
    return () => {
      document.removeEventListener("keydown", handleKeyDown);
      if (previous instanceof HTMLElement) {
        previous.focus();
      }
    };
  }, [onClose]);

  async function browseExecutable() {
    setError(null);
    setBrowsing(true);
    try {
      const path = await api.chooseExecutable();
      if (path) {
        setExecutable(path);
      }
    } catch (caught) {
      setError(errorMessage(caught, "Could not open the executable picker."));
    } finally {
      setBrowsing(false);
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
      });
      onClose();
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

  function trapFocus(event: ReactKeyboardEvent<HTMLDivElement>) {
    if (event.key !== "Tab" || !dialogRef.current) {
      return;
    }

    const focusable = Array.from(
      dialogRef.current.querySelectorAll<HTMLElement>(
        'button:not([disabled]), input:not([disabled]), [href], select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])',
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

  const kindLabel =
    candidate.kind === "windows-pe"
      ? "Windows executable"
      : candidate.kind === "linux-elf"
        ? "Linux executable"
        : "Script";

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-window/85 p-4"
      role="presentation"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <div
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby={headingId}
        onKeyDown={trapFocus}
        className="max-h-[calc(100vh-2rem)] w-full max-w-xl overflow-y-auto rounded-lg border border-line bg-raised shadow-[0_18px_48px_rgba(0,0,0,0.5)]"
      >
        <div className="flex items-start justify-between gap-4 border-b border-line-subtle px-5 py-4">
          <div className="min-w-0">
            <h2
              id={headingId}
              className="truncate text-lg font-semibold text-fg"
            >
              Edit {candidate.title}
            </h2>
            <p className="mt-0.5 text-xs text-fg-muted">
              {kindLabel}
              {candidate.manual ? " · Manual selection" : ""}
            </p>
            {candidate.reasons.length > 0 ? (
              <p className="mt-1.5 text-[11px] leading-relaxed text-fg-faint">
                {candidate.reasons.join(" · ")}
              </p>
            ) : null}
          </div>
          <Button
            variant="ghost"
            iconOnly
            onClick={onClose}
            aria-label="Close game details"
            title="Close"
          >
            <Icon name="close" className="size-4" />
          </Button>
        </div>

        <form className="space-y-4 px-5 py-5" onSubmit={(event) => void submit(event)}>
          <div>
            <label
              htmlFor={titleId}
              className="text-xs font-medium text-fg-muted"
            >
              Display name
            </label>
            <input
              ref={titleRef}
              id={titleId}
              value={title}
              onChange={(event) => setTitle(event.target.value)}
              maxLength={120}
              className={`mt-1 ${fieldClass}`}
            />
          </div>

          <div>
            <label
              htmlFor={executableId}
              className="text-xs font-medium text-fg-muted"
            >
              Executable
            </label>
            <div className="mt-1 flex flex-col gap-2 sm:flex-row">
              <input
                id={executableId}
                value={executable}
                onChange={(event) => setExecutable(event.target.value)}
                spellCheck={false}
                className={`min-w-0 flex-1 ${pathFieldClass}`}
              />
              <Button
                variant="secondary"
                onClick={() => void browseExecutable()}
                disabled={browsing || saving}
              >
                {browsing ? "Opening…" : "Browse"}
              </Button>
            </div>
          </div>

          <div>
            <label
              htmlFor={workingDirectoryId}
              className="text-xs font-medium text-fg-muted"
            >
              Working directory
            </label>
            <input
              id={workingDirectoryId}
              value={workingDirectory}
              onChange={(event) => setWorkingDirectory(event.target.value)}
              spellCheck={false}
              className={`mt-1 ${pathFieldClass}`}
            />
          </div>

          <div>
            <label
              htmlFor={launchOptionsId}
              className="text-xs font-medium text-fg-muted"
            >
              Launch arguments{" "}
              <span className="font-normal text-fg-faint">(optional)</span>
            </label>
            <input
              id={launchOptionsId}
              value={launchOptions}
              onChange={(event) => setLaunchOptions(event.target.value)}
              maxLength={1024}
              spellCheck={false}
              placeholder="-windowed"
              className={`mt-1 ${pathFieldClass}`}
            />
          </div>

          {error ? (
            <p
              role="alert"
              className="rounded-md border border-danger/30 bg-danger/10 px-3 py-2 text-xs text-fg-muted"
            >
              {error}
            </p>
          ) : null}

          <div className="flex flex-wrap items-center justify-between gap-3 border-t border-line-subtle pt-4">
            {candidate.manual ? (
              <Button
                variant={confirmRemove ? "danger" : "ghost"}
                onClick={() => void removeManual()}
                disabled={saving}
              >
                {confirmRemove
                  ? "Confirm remove manual selection"
                  : "Remove manual selection"}
              </Button>
            ) : (
              <span />
            )}

            <div className="flex items-center gap-2">
              <Button
                variant="secondary"
                onClick={onClose}
                disabled={saving}
              >
                Cancel
              </Button>
              <Button type="submit" variant="primary" disabled={saving}>
                {saving ? "Saving…" : "Save changes"}
              </Button>
            </div>
          </div>
        </form>
      </div>
    </div>
  );
}
