import { Icon } from "../../components/Icon";
import type { Candidate } from "../../types/library";
import { kindLabel, libraryStatusMeta } from "../../lib/libraryPresentation";

export function LibraryStatusLine({
  candidate,
  variant = "card",
}: {
  candidate: Candidate;
  variant?: "card" | "row";
}) {
  const meta = libraryStatusMeta[candidate.status];

  return (
    <span
      title={meta.description}
      className={`flex min-w-0 items-center gap-1.5 text-[11px] ${meta.tone}`}
    >
      {candidate.status === "in-steam" ? (
        <Icon name="check" className="size-3 shrink-0" strokeWidth={2.2} />
      ) : candidate.status === "unavailable" ? (
        <Icon name="warning" className="size-3 shrink-0" strokeWidth={1.9} />
      ) : (
        <span aria-hidden="true" className="size-1.5 shrink-0 rounded-full bg-current" />
      )}
      <span className="truncate">{meta.label}</span>
      {variant === "row" ? (
        <>
          <span aria-hidden="true" className="text-fg-faint">
            ·
          </span>
          <span className="shrink-0 text-fg-faint">{kindLabel[candidate.kind]}</span>
          {candidate.manual ? (
            <>
              <span aria-hidden="true" className="text-fg-faint">
                ·
              </span>
              <span className="shrink-0 text-fg-faint">Manual</span>
            </>
          ) : null}
        </>
      ) : null}
    </span>
  );
}
