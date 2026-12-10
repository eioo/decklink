import { useId } from "react";
import type { Candidate } from "../../../types/library";
import { LibraryStatusLine } from "../LibraryItemParts";
import { inspectorFieldClass } from "./InspectorParts";

export function InspectorTitle({
  candidate,
  title,
  steamNameFeedback,
  busy,
  onChange,
}: {
  candidate: Candidate;
  title: string;
  steamNameFeedback: number;
  busy: boolean;
  onChange: (value: string) => void;
}) {
  const id = useId();

  return (
    <div className="my-3 space-y-1.5">
      <label htmlFor={id} className="block text-xs font-medium text-fg-muted">
        Display name
      </label>
      <div className="relative">
        <input
          id={id}
          value={title}
          onChange={(event) => onChange(event.target.value)}
          maxLength={120}
          disabled={busy}
          className={`${inspectorFieldClass} font-semibold`}
        />
        {steamNameFeedback > 0 ? (
          <span
            key={steamNameFeedback}
            aria-hidden="true"
            className="name-update-highlight pointer-events-none absolute inset-0 rounded-md border border-accent opacity-0"
          />
        ) : null}
      </div>
      <span role="status" className="sr-only">
        {steamNameFeedback > 0 ? <span key={steamNameFeedback}>Display name updated.</span> : null}
      </span>
      <LibraryStatusLine candidate={candidate} />
    </div>
  );
}
