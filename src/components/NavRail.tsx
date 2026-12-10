import { Button } from "./Button";
import { Icon, type IconName } from "./Icon";

type NavRailProps = {
  active: string;
  onChange: (screen: "library" | "settings") => void;
};

const items: ReadonlyArray<{
  id: "library" | "settings";
  label: string;
  icon: IconName;
}> = [
  { id: "library", label: "Library", icon: "library" },
  { id: "settings", label: "Settings", icon: "settings" },
];

function RailButton({
  id,
  label,
  icon,
  active,
  onChange,
  className = "",
}: {
  id: "library" | "settings";
  label: string;
  icon: IconName;
  active: boolean;
  onChange: NavRailProps["onChange"];
  className?: string;
}) {
  return (
    <Button
      variant="ghost"
      iconOnly
      aria-label={label}
      aria-current={active ? "page" : undefined}
      title={label}
      onClick={() => onChange(id)}
      className={`size-11 rounded-lg ${
        active ? "bg-raised text-accent" : "text-fg-muted hover:text-fg"
      } ${className}`}
    >
      <Icon name={icon} className="size-6" strokeWidth={1.7} />
    </Button>
  );
}

export function NavRail({ active, onChange }: NavRailProps) {
  const library = items.find((item) => item.id === "library");
  const settings = items.find((item) => item.id === "settings");

  return (
    <nav
      aria-label="Main"
      className="hidden w-14 shrink-0 flex-col items-center gap-2 border-r border-line bg-surface py-2 md:flex"
    >
      {library ? (
        <RailButton
          {...library}
          active={active === library.id}
          onChange={onChange}
        />
      ) : null}
      {settings ? (
        <RailButton
          {...settings}
          active={active === settings.id}
          onChange={onChange}
          className="mt-auto"
        />
      ) : null}
    </nav>
  );
}

export function MobileNav({ active, onChange }: NavRailProps) {
  return (
    <nav
      aria-label="Main mobile"
      className="flex h-12 shrink-0 items-center gap-1 border-b border-line bg-surface px-2 md:hidden"
    >
      {items.map((item) => {
        const selected = active === item.id;
        return (
          <Button
            key={item.id}
            variant="ghost"
            aria-current={selected ? "page" : undefined}
            onClick={() => onChange(item.id)}
            className={`min-h-10 ${
              selected ? "bg-raised text-accent" : "text-fg-muted"
            }`}
          >
            <Icon name={item.icon} className="size-5" />
            {item.label}
          </Button>
        );
      })}
    </nav>
  );
}
