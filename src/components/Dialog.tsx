import { useEffect, useRef, type KeyboardEvent, type ReactNode, type RefObject } from "react";

type OverlayTint = "85" | "90";
type Layer = 50 | 60;

type DialogProps = {
  labelledBy: string;
  onClose: () => void;
  closeDisabled?: boolean;
  initialFocusRef?: RefObject<HTMLElement | null>;
  header?: ReactNode;
  footer?: ReactNode;
  children: ReactNode;
  className?: string;
  bodyClassName?: string;
  overlayTint?: OverlayTint;
  layer?: Layer;
  placement?: "center" | "right";
};

const focusableSelector =
  "button:not(:disabled), input:not(:disabled), [href], select:not(:disabled), textarea:not(:disabled), summary, [tabindex]:not([tabindex='-1'])";

const overlayTints: Record<OverlayTint, string> = {
  "85": "bg-window/85",
  "90": "bg-window/90",
};

const layers: Record<Layer, string> = {
  50: "z-50",
  60: "z-[60]",
};

export function Dialog({
  labelledBy,
  onClose,
  closeDisabled = false,
  initialFocusRef,
  header,
  footer,
  children,
  className = "",
  bodyClassName = "",
  overlayTint = "85",
  layer = 50,
  placement = "center",
}: DialogProps) {
  const surfaceRef = useRef<HTMLDivElement>(null);
  const drawer = placement === "right";

  useEffect(() => {
    const previous = document.activeElement;
    const target = initialFocusRef
      ? (initialFocusRef.current ?? surfaceRef.current)
      : surfaceRef.current?.querySelector<HTMLElement>(focusableSelector);
    target?.focus({ preventScroll: true });

    return () => {
      if (previous instanceof HTMLElement) {
        previous.focus({ preventScroll: true });
      }
    };
  }, [initialFocusRef]);

  function handleKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      if (!closeDisabled) {
        onClose();
      }
      return;
    }
    if (event.key !== "Tab" || event.defaultPrevented) {
      return;
    }
    event.stopPropagation();

    const surface = surfaceRef.current;
    if (!surface) {
      return;
    }

    const focusable = Array.from(surface.querySelectorAll<HTMLElement>(focusableSelector)).filter(
      (element) => {
        if (
          element.tabIndex < 0 ||
          element.matches(":disabled") ||
          element.closest("[hidden], [inert]")
        )
          return false;
        const disclosure = element.closest("details:not([open])");
        return !disclosure || disclosure.firstElementChild === element;
      },
    );
    if (focusable.length === 0) {
      event.preventDefault();
      surface.focus();
      return;
    }

    const first = focusable[0];
    const last = focusable[focusable.length - 1];
    const active = document.activeElement;
    if (!surface.contains(active) || active === surface) {
      event.preventDefault();
      (event.shiftKey ? last : first).focus();
      return;
    }

    if (event.shiftKey && active === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && active === last) {
      event.preventDefault();
      first.focus();
    }
  }

  return (
    <div
      role="presentation"
      className={`fixed inset-0 flex ${drawer ? "top-14 z-40 justify-end bg-window/55 min-[1536px]:top-16" : `items-center justify-center p-4 ${overlayTints[overlayTint]} ${layers[layer]}`}`}
      onMouseDown={(event) => {
        if (!closeDisabled && event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <div
        ref={surfaceRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby={labelledBy}
        tabIndex={-1}
        onKeyDown={handleKeyDown}
        className={`shadow-[0_18px_48px_rgba(0,0,0,0.5)] ${drawer ? "flex h-full w-[min(100%,328px)] flex-col border-l border-line bg-surface" : "max-h-[calc(100vh-2rem)] w-full rounded-lg border border-line bg-raised"} ${className}`}
      >
        {header}
        <div className={bodyClassName}>{children}</div>
        {footer}
      </div>
    </div>
  );
}
