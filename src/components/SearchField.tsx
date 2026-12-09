import { Icon } from "./Icon";

type SearchFieldProps = {
  value: string;
  onChange: (value: string) => void;
};

export function SearchField({ value, onChange }: SearchFieldProps) {
  return (
    <div className="relative w-full min-w-0 sm:w-auto sm:flex-1 sm:max-w-xs">
      <label htmlFor="library-search" className="sr-only">
        Search library
      </label>
      <Icon
        name="search"
        className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-fg-faint"
      />
      <input
        id="library-search"
        type="search"
        value={value}
        onChange={(event) => onChange(event.currentTarget.value)}
        placeholder="Search games"
        className="h-10 w-full rounded-md border border-line bg-sunken pr-3 pl-8 text-[13px] text-fg placeholder:text-fg-faint hover:border-line-hover focus:border-accent"
      />
    </div>
  );
}
