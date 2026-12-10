import { useEffect, useId, useRef, useState } from "react";
import { Button, type ButtonSize, type ButtonVariant } from "./Button";
import { Icon, type IconName } from "./Icon";

export type MenuItem = {
  id: string;
  label: string;
  icon?: IconName;
  onSelect: () => void;
  disabled?: boolean;
  detail?: string;
};

type DropdownMenuProps = {
  label: string;
  items: readonly MenuItem[];
  icon?: IconName;
  variant?: ButtonVariant;
  size?: ButtonSize;
  align?: "start" | "end";
  showChevron?: boolean;
  iconOnly?: boolean;
  className?: string;
};

export function DropdownMenu({
  label,
  items,
  icon,
  variant = "secondary",
  size = "md",
  align = "end",
  showChevron = false,
  iconOnly = false,
  className = "",
}: DropdownMenuProps) {
  const [open, setOpen] = useState(false);
  const containerRef = useRef<HTMLDivElement>(null);
  const triggerRef = useRef<HTMLButtonElement>(null);
  const menuId = useId();

  useEffect(() => {
    if (!open) {
      return;
    }

    const onPointerDown = (event: PointerEvent) => {
      if (!containerRef.current?.contains(event.target as Node)) {
        setOpen(false);
      }
    };

    document.addEventListener("pointerdown", onPointerDown);
    const frame = window.requestAnimationFrame(() => {
      containerRef.current
        ?.querySelector<HTMLButtonElement>("[role='menuitem']:not(:disabled)")
        ?.focus();
    });
    return () => {
      document.removeEventListener("pointerdown", onPointerDown);
      window.cancelAnimationFrame(frame);
    };
  }, [open]);

  function close(restoreFocus = true) {
    setOpen(false);
    if (restoreFocus) {
      triggerRef.current?.focus();
    }
  }

  function moveFocus(direction: 1 | -1) {
    const menuItems = Array.from(
      containerRef.current?.querySelectorAll<HTMLButtonElement>(
        "[role='menuitem']:not(:disabled)",
      ) ?? [],
    );
    if (menuItems.length === 0) {
      return;
    }
    const index = menuItems.indexOf(document.activeElement as HTMLButtonElement);
    const next = (index + direction + menuItems.length) % menuItems.length;
    menuItems[next]?.focus();
  }

  return (
    <div ref={containerRef} className={`relative ${className}`}>
      <Button
        ref={triggerRef}
        variant={variant}
        size={size}
        iconOnly={iconOnly}
        aria-label={iconOnly ? label : undefined}
        title={iconOnly ? label : undefined}
        aria-haspopup="menu"
        aria-expanded={open}
        aria-controls={open ? menuId : undefined}
        onClick={() => setOpen((value) => !value)}
        onKeyDown={(event) => {
          if (event.key === "ArrowDown" || event.key === "Enter" || event.key === " ") {
            if (!open) {
              event.preventDefault();
              setOpen(true);
            }
          }
        }}
      >
        {icon ? <Icon name={icon} className="size-[18px]" /> : null}
        {iconOnly ? null : label}
        {showChevron ? (
          <Icon name="chevron-down" className="size-[18px]" />
        ) : null}
      </Button>

      {open ? (
        <div
          id={menuId}
          role="menu"
          aria-label={label}
          className={`absolute z-40 mt-1.5 min-w-56 overflow-hidden rounded-lg border border-line bg-raised p-1 shadow-[0_14px_36px_rgba(0,0,0,0.45)] ${
            align === "end" ? "right-0" : "left-0"
          }`}
          onKeyDown={(event) => {
            if (event.key === "Escape") {
              event.preventDefault();
              close();
            } else if (event.key === "ArrowDown") {
              event.preventDefault();
              moveFocus(1);
            } else if (event.key === "ArrowUp") {
              event.preventDefault();
              moveFocus(-1);
            } else if (event.key === "Tab") {
              close(false);
            }
          }}
        >
          {items.map((item) => (
            <button
              key={item.id}
              type="button"
              role="menuitem"
              aria-label={item.label}
              disabled={item.disabled}
              onClick={() => {
                close(false);
                item.onSelect();
              }}
              className="flex min-h-10 w-full items-center gap-2.5 rounded-md px-2.5 text-left text-[13px] text-fg-muted outline-offset-[-2px] hover:bg-surface hover:text-fg disabled:cursor-not-allowed disabled:opacity-50"
            >
              {item.icon ? (
                <Icon
                  name={item.icon}
                  className="size-[18px] shrink-0 text-fg-faint"
                />
              ) : null}
              <span className="min-w-0 flex-1">
                <span className="block truncate">{item.label}</span>
                {item.detail ? (
                  <span className="mt-0.5 block text-[11px] text-fg-faint">
                    {item.detail}
                  </span>
                ) : null}
              </span>
            </button>
          ))}
        </div>
      ) : null}
    </div>
  );
}
