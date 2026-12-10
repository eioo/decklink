import type { ReactNode } from "react";
import type { Confidence } from "../../../types/library";

const confidenceTone: Record<Confidence, string> = {
  high: "bg-success",
  medium: "bg-warning",
  low: "bg-danger",
  unknown: "bg-fg-faint",
};

export function InspectorSection({
  title,
  children,
  action,
}: {
  title: string;
  children: ReactNode;
  action?: ReactNode;
}) {
  return (
    <section className="border-t border-line-subtle py-4">
      <div className="mb-2.5 flex items-center justify-between gap-2">
        <h3 className="text-xs font-semibold text-fg-muted">{title}</h3>
        {action}
      </div>
      {children}
    </section>
  );
}

export function ConfidenceLine({
  label,
  value,
}: {
  label: string;
  value: Confidence | undefined;
}) {
  if (!value) {
    return null;
  }
  return (
    <span className="inline-flex items-center gap-1.5 text-[11px] text-fg-muted">
      <span
        aria-hidden="true"
        className={`size-1.5 rounded-full ${confidenceTone[value]}`}
      />
      {label}: {value}
    </span>
  );
}
