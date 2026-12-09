import { useEffect, useId, useRef, type KeyboardEvent } from "react";
import { Button } from "../../components/Button";
import { Icon } from "../../components/Icon";
import type { SteamCandidate } from "../../types/steam";

type SteamMatchDialogProps = {
  candidates: SteamCandidate[];
  busy: boolean;
  onChoose: (appId: number) => void;
  onClose: () => void;
};

export function SteamMatchDialog({
  candidates,
  busy,
  onChoose,
  onClose,
}: SteamMatchDialogProps) {
  const headingId = useId();
  const dialogRef = useRef<HTMLDivElement>(null);
  const onCloseRef = useRef(onClose);

  useEffect(() => {
    onCloseRef.current = onClose;
  }, [onClose]);

  useEffect(() => {
    const first = dialogRef.current?.querySelector<HTMLElement>(
      "button:not(:disabled), input:not(:disabled)",
    );
    first?.focus();
  }, []);

  function trapFocus(event: KeyboardEvent<HTMLDivElement>) {
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      if (!busy) {
        onCloseRef.current();
      }
      return;
    }
    if (event.key !== "Tab") {
      return;
    }
    const focusable = Array.from(
      dialogRef.current?.querySelectorAll<HTMLElement>(
        "button:not(:disabled), input:not(:disabled)",
      ) ?? [],
    );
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

  return (
    <div
      className="fixed inset-0 z-[60] flex items-center justify-center bg-window/85 p-4"
      role="presentation"
      onMouseDown={(event) => {
        if (!busy && event.target === event.currentTarget) {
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
        className="max-h-[calc(100vh-2rem)] w-full max-w-[480px] overflow-y-auto rounded-lg border border-line bg-raised shadow-[0_18px_48px_rgba(0,0,0,0.5)]"
      >
        <div className="flex items-start justify-between gap-4 border-b border-line-subtle px-5 py-3">
          <div className="min-w-0">
            <h2 id={headingId} className="text-base font-semibold text-fg">
              Choose Steam match
            </h2>
            <p className="mt-0.5 text-[11px] leading-relaxed text-fg-faint">
              Pick the exact Steam Store game. DeckLink will save the match and
              use its official artwork.
            </p>
          </div>
          <Button
            variant="ghost"
            iconOnly
            onClick={onClose}
            disabled={busy}
            aria-label="Close Steam match chooser"
            title="Close"
          >
            <Icon name="close" className="size-4" />
          </Button>
        </div>

        <div className="px-5 py-4">
          <ul className="space-y-1.5">
            {candidates.map((candidate) => (
              <li key={candidate.appId}>
                <button
                  type="button"
                  onClick={() => onChoose(candidate.appId)}
                  disabled={busy}
                  className="flex min-h-10 w-full items-center justify-between gap-4 rounded-md border border-line-subtle bg-surface px-3 py-2 text-left transition-colors hover:border-line-hover hover:bg-raised disabled:cursor-not-allowed disabled:opacity-60"
                >
                  <span className="min-w-0">
                    <span className="block truncate text-[13px] font-medium text-fg">
                      {candidate.name}
                    </span>
                    <span className="mt-0.5 block text-[11px] text-fg-faint">
                      {candidate.reason} · App ID {candidate.appId}
                    </span>
                  </span>
                  <Icon name="link" className="size-4 shrink-0 text-accent" />
                </button>
              </li>
            ))}
          </ul>

          {candidates.length === 0 ? (
            <p className="text-xs leading-relaxed text-fg-muted">
              No plausible Steam matches were found.
            </p>
          ) : null}
        </div>

        <div className="flex justify-end gap-2 border-t border-line-subtle px-5 py-3">
          <Button variant="secondary" onClick={onClose} disabled={busy}>
            Cancel
          </Button>
        </div>
      </div>
    </div>
  );
}
