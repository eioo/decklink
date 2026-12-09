import type { AppScreen } from "../app/navigation";
import { Icon, type IconName } from "./Icon";

type NavRailProps = {
  active: AppScreen;
  onChange: (screen: AppScreen) => void;
};

const items: ReadonlyArray<{
  id: AppScreen;
  label: string;
  icon: IconName;
}> = [
  { id: "library", label: "Library", icon: "library" },
  { id: "settings", label: "Settings", icon: "settings" },
];

export function BrandMark({ className = "size-7" }: { className?: string }) {
  return (
    <span
      className={`flex shrink-0 items-center justify-center rounded-md border border-accent/25 bg-accent/10 text-accent ${className}`}
    >
      <Icon name="link" className="size-[17px]" strokeWidth={1.8} />
    </span>
  );
}

export function NavRail({ active, onChange }: NavRailProps) {
  return (
    <aside className="hidden w-[200px] shrink-0 flex-col border-r border-line bg-window md:flex">
      <div className="flex items-center gap-2.5 px-4 pt-5 pb-7">
        <BrandMark />
        <div className="min-w-0">
          <p className="truncate text-base font-semibold tracking-tight text-fg">
            DeckLink
          </p>
          <p className="truncate text-[11px] text-fg-faint">
            Steam companion
          </p>
        </div>
      </div>

      <nav aria-label="Main" className="space-y-0.5 px-2">
        {items.map((item) => {
          const selected = active === item.id;
          return (
            <button
              key={item.id}
              type="button"
              onClick={() => onChange(item.id)}
              aria-current={selected ? "page" : undefined}
              className={`flex min-h-10 w-full items-center gap-2.5 rounded-md px-2.5 text-[13px] font-medium transition-colors ${
                selected
                  ? "bg-raised text-fg"
                  : "text-fg-muted hover:bg-surface hover:text-fg"
              }`}
            >
              <Icon
                name={item.icon}
                className={`size-[18px] shrink-0 ${
                  selected ? "text-accent" : "text-fg-faint"
                }`}
              />
              {item.label}
            </button>
          );
        })}
      </nav>
    </aside>
  );
}

export function MobileNav({ active, onChange }: NavRailProps) {
  return (
    <header className="flex items-center gap-2 border-b border-line bg-window px-4 py-2.5 md:hidden">
      <BrandMark className="size-6" />
      <span className="text-sm font-semibold tracking-tight text-fg">
        DeckLink
      </span>
      <nav aria-label="Main mobile" className="ml-auto flex gap-1">
        {items.map((item) => {
          const selected = active === item.id;
          return (
            <button
              key={item.id}
              type="button"
              onClick={() => onChange(item.id)}
              aria-current={selected ? "page" : undefined}
              className={`flex min-h-10 items-center gap-1.5 rounded-md px-2.5 text-xs font-medium transition-colors ${
                selected
                  ? "bg-raised text-fg"
                  : "text-fg-muted hover:bg-surface hover:text-fg"
              }`}
            >
              <Icon
                name={item.icon}
                className={`size-4 ${selected ? "text-accent" : "text-fg-faint"}`}
              />
              {item.label}
            </button>
          );
        })}
      </nav>
    </header>
  );
}
