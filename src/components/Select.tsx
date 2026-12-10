import type { SelectHTMLAttributes } from "react";
import { Icon } from "./Icon";

type SelectProps = SelectHTMLAttributes<HTMLSelectElement> & {
  controlSize?: "sm" | "md";
};

const sizes = {
  sm: "h-9 text-[11px]",
  md: "h-10 text-[13px]",
};

export function Select({
  className = "",
  controlSize = "md",
  children,
  ...props
}: SelectProps) {
  return (
    <div className="relative min-w-0">
      <select
        className={`${sizes[controlSize]} w-full appearance-none rounded-md border border-line bg-window py-0 pr-9 pl-3 text-fg hover:border-line-hover focus:border-accent disabled:cursor-not-allowed disabled:opacity-60 ${className}`}
        {...props}
      >
        {children}
      </select>
      <Icon
        name="chevron-down"
        className="pointer-events-none absolute top-1/2 right-3 size-[18px] -translate-y-1/2 text-fg-faint"
      />
    </div>
  );
}
