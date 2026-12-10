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
  description?: string;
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
  description,
}: DropdownMenuProps) {
  const [open, setOpen] = useState(false);
  const containerRef = useRef<HTMLDivElement>(null);
  const triggerRef = useRef<HTMLButtonElement>(null);
  const menuId = useId();
  const descriptionId = useId();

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
    <div
      ref={containerRef}
      className={`relative ${className}`}
      onBlur={(event) => {
        if (event.relatedTarget && !event.currentTarget.contains(event.relatedTarget)) {
          setOpen(false);
        }
      }}
    >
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
          <Icon name="chevron-down" className={`size-4 ${open ? "rotate-180" : ""}`} />
        ) : null}
      </Button>

      {open ? (
        <div
          id={menuId}
          role="menu"
          aria-label={label}
          aria-describedby={description ? descriptionId : undefined}
          className={`absolute z-30 mt-1.5 w-max min-w-56 max-w-[min(17rem,calc(100vw-2rem))] overflow-hidden rounded-lg border border-line bg-raised p-1 shadow-[0_14px_36px_rgba(0,0,0,0.45)] ${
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
              close();
            }
          }}
        >
          {description ? (
            <p
              id={descriptionId}
              role="presentation"
              className="mx-2.5 border-b border-line-subtle py-2 text-xs text-fg-muted"
            >
              {description}
            </p>
          ) : null}
          {items.map((item) => (
            <button
              key={item.id}
              type="button"
              role="menuitem"
              aria-label={item.label}
              aria-describedby={item.detail ? `${menuId}-${item.id}` : undefined}
              tabIndex={-1}
              disabled={item.disabled}
              onClick={() => {
                close();
                item.onSelect();
              }}
              className="flex min-h-10 w-full items-center gap-2.5 rounded-md px-2.5 py-2 text-left text-[13px] text-fg outline-offset-[-2px] hover:bg-surface focus-visible:bg-surface disabled:cursor-not-allowed disabled:opacity-50"
            >
              {item.icon ? (
                <Icon name={item.icon} className="size-[18px] shrink-0 text-fg-faint" />
              ) : null}
              <span className="min-w-0 flex-1">
                <span className="block">{item.label}</span>
                {item.detail ? (
                  <span
                    id={`${menuId}-${item.id}`}
                    className="mt-0.5 block text-[11px] text-fg-muted"
                  >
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
