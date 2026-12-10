import { useId, useRef } from "react";
import { Button } from "../../components/Button";
import { Dialog } from "../../components/Dialog";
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
  const firstCandidateRef = useRef<HTMLButtonElement>(null);

  return (
    <Dialog
      labelledBy={headingId}
      onClose={onClose}
      closeDisabled={busy}
      initialFocusRef={firstCandidateRef}
      layer={60}
      className="max-w-[480px] overflow-y-auto"
      bodyClassName="px-5 py-4"
      header={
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
      }
      footer={
        <div className="flex justify-end gap-2 border-t border-line-subtle px-5 py-3">
          <Button variant="secondary" onClick={onClose} disabled={busy}>
            Cancel
          </Button>
        </div>
      }
    >
      <ul className="space-y-1.5">
        {candidates.map((candidate, index) => (
          <li key={candidate.appId}>
            <button
              ref={index === 0 ? firstCandidateRef : undefined}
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
    </Dialog>
  );
}
