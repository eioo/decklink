import type { CandidateStatus } from "../types/library";
import { statusMeta } from "../features/library/libraryFilters";

type StatusBadgeProps = {
  status: CandidateStatus;
};

export function StatusBadge({ status }: StatusBadgeProps) {
  const meta = statusMeta[status];

  return (
    <span
      className={`inline-flex items-center gap-1.5 text-[11px] font-medium ${meta.tone}`}
      title={meta.description}
    >
      <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
      {meta.label}
    </span>
  );
}
