import { useId, useRef, useState } from "react";
import { Button } from "../../components/Button";
import { Dialog } from "../../components/Dialog";
import type { Candidate } from "../../types/library";

export function BulkArtworkDialog({ all, missing, selected, onClose, onConfirm }: {
  all: Candidate[];
  missing: Candidate[];
  selected: Candidate[];
  onClose: () => void;
  onConfirm: (targets: Candidate[]) => void;
}) {
  const headingId = useId();
  const groupName = useId();
  const cancelRef = useRef<HTMLButtonElement>(null);
  const [scope, setScope] = useState<"selected" | "missing" | "all">(selected.length ? "selected" : "missing");
  const options = [
    { id: "selected", label: "Selected games", targets: selected, detail: "May replace saved artwork for selected games." },
    { id: "missing", label: "Only games missing artwork", targets: missing, detail: missing.length ? "Games with no saved artwork. Leaves partial and custom sets untouched." : "No games without saved artwork." },
    { id: "all", label: "All games", targets: all, detail: "May replace artwork already saved in DeckLink." },
  ] as const;
  const targets = { selected, missing, all }[scope];
  const count = targets.length;
  return (
    <Dialog labelledBy={headingId} onClose={onClose} initialFocusRef={cancelRef} className="flex max-w-[480px] flex-col" bodyClassName="min-h-0 space-y-3 overflow-y-auto px-5 pt-5 pb-4">
      <h2 id={headingId} className="text-lg font-semibold">Apply official artwork</h2>
      <p className="text-sm text-fg-muted">Library-wide options ignore search and filters. Nothing is changed in Steam.</p>
      <fieldset className="space-y-2">
        <legend className="sr-only">Games to update</legend>
        {options.filter(({ id }) => id !== "selected" || selected.length > 0).map(({ id, label, targets: games, detail }) => (
          <label key={id} className={`flex cursor-pointer items-start gap-3 rounded-md border p-3 hover:border-line-hover ${scope === id ? "border-accent bg-surface" : "border-line"}`}>
            <input
              type="radio"
              name={groupName}
              checked={scope === id}
              tabIndex={scope === id ? 0 : -1}
              onChange={() => setScope(id)}
              aria-describedby={`${groupName}-${id}`}
              className="mt-0.5 size-4 shrink-0 accent-accent"
            />
            <span className="min-w-0 flex-1">
              <span className="block text-sm font-medium">{label}</span>
              <span id={`${groupName}-${id}`} className="block text-xs text-fg-muted">{detail}</span>
            </span>
            <span className="shrink-0 text-xs text-fg-muted tabular-nums">{games.length} {games.length === 1 ? "game" : "games"}</span>
          </label>
        ))}
      </fieldset>
      <div className="flex flex-wrap justify-end gap-2 pt-2">
        <Button ref={cancelRef} variant="ghost" onClick={onClose}>Cancel</Button>
        <Button variant="primary" disabled={count === 0} onClick={() => onConfirm(targets)}>Apply to {count} {count === 1 ? "game" : "games"}</Button>
      </div>
    </Dialog>
  );
}
