import type { ReactNode } from "react";
import { Icon, type IconName } from "./Icon";

type EmptyStateProps = {
  title: string;
  description: string;
  action?: ReactNode;
  icon?: IconName;
};

export function EmptyState({
  title,
  description,
  action,
  icon = "folder",
}: EmptyStateProps) {
  return (
    <div className="mx-auto flex max-w-md flex-col items-center px-4 py-14 text-center">
      <span className="flex size-11 items-center justify-center rounded-lg border border-line bg-surface text-fg-faint">
        <Icon name={icon} className="size-6" />
      </span>
      <h2 className="mt-4 text-base font-semibold text-fg">{title}</h2>
      <p className="mt-1.5 text-sm leading-relaxed text-fg-muted">
        {description}
      </p>
      {action ? (
        <div className="mt-5 flex flex-wrap items-center justify-center gap-2">
          {action}
        </div>
      ) : null}
    </div>
  );
}
