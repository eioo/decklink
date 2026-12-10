import type { ReactNode } from "react";
import { Icon, type IconName } from "../../../components/Icon";
import type { Confidence } from "../../../types/library";

export const inspectorFieldClass =
  "h-10 w-full rounded-md border border-line bg-window px-3 text-[13px] text-fg hover:border-line-hover focus:border-accent";

const confidenceTone: Record<Confidence, string> = {
  high: "bg-success",
  medium: "bg-warning",
  low: "bg-danger",
  unknown: "bg-fg-faint",
};

export function InspectorDisclosure({
  title,
  icon,
  initiallyOpen,
  children,
}: {
  title: string;
  icon: IconName;
  initiallyOpen?: boolean;
  children: ReactNode;
}) {
  return (
    <details open={initiallyOpen} className="group border-t border-line-subtle">
      <summary className="flex min-h-11 cursor-pointer list-none items-center gap-2 rounded-md text-[13px] font-medium text-fg-muted hover:text-fg [&::-webkit-details-marker]:hidden">
        <Icon name={icon} className="size-4 text-fg-faint" />
        {title}
        <Icon name="chevron-right" className="ml-auto size-4 group-open:rotate-90" />
      </summary>
      <div className="pt-1 pb-4">{children}</div>
    </details>
  );
}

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
