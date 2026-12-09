import type { SelectHTMLAttributes } from "react";
import { Icon } from "./Icon";

type SelectProps = SelectHTMLAttributes<HTMLSelectElement>;

export function Select({ className = "", children, ...props }: SelectProps) {
  return (
    <div className="relative">
      <select
        className={`h-10 w-full appearance-none rounded-md border border-line bg-window py-0 pr-9 pl-3 text-[13px] text-fg hover:border-line-hover focus:border-accent disabled:cursor-not-allowed disabled:opacity-60 ${className}`}
        {...props}
      >
        {children}
      </select>
      <Icon
        name="chevron-down"
        className="pointer-events-none absolute top-1/2 right-3 size-4 -translate-y-1/2 text-fg-faint"
      />
    </div>
  );
}
