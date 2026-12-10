import type { Ref } from "react";
import { Icon } from "./Icon";

type SearchFieldProps = {
  value: string;
  onChange: (value: string) => void;
  id?: string;
  label?: string;
  placeholder?: string;
  inputRef?: Ref<HTMLInputElement>;
  className?: string;
  surface?: "sunken" | "window";
};

export function SearchField({
  value,
  onChange,
  id = "library-search",
  label = "Search library",
  placeholder = "Search games",
  inputRef,
  className = "relative w-full min-w-0 sm:w-auto sm:flex-1 sm:max-w-xs",
  surface = "sunken",
}: SearchFieldProps) {
  return (
    <div className={className}>
      <label htmlFor={id} className="sr-only">
        {label}
      </label>
      <Icon
        name="search"
        className="pointer-events-none absolute top-1/2 left-2.5 size-[18px] -translate-y-1/2 text-fg-faint"
      />
      <input
        ref={inputRef}
        id={id}
        type="search"
        value={value}
        onChange={(event) => onChange(event.currentTarget.value)}
        placeholder={placeholder}
        className={`h-10 w-full rounded-md border border-line pr-3 pl-8 text-[13px] text-fg placeholder:text-fg-faint hover:border-line-hover focus:border-accent ${
          surface === "window" ? "bg-window" : "bg-sunken"
        }`}
      />
    </div>
  );
}
