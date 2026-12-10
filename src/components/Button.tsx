import { forwardRef, type ButtonHTMLAttributes } from "react";

export type ButtonVariant = "primary" | "secondary" | "ghost" | "danger";
export type ButtonSize = "sm" | "md";

type ButtonProps = ButtonHTMLAttributes<HTMLButtonElement> & {
  variant?: ButtonVariant;
  size?: ButtonSize;
  iconOnly?: boolean;
};

const variants: Record<ButtonVariant, string> = {
  primary:
    "bg-accent text-accent-ink hover:bg-accent-hover active:bg-accent-pressed disabled:bg-raised disabled:text-fg-faint",
  secondary:
    "border border-line bg-transparent text-fg-muted hover:border-line-hover hover:bg-surface hover:text-fg disabled:text-fg-faint",
  ghost:
    "bg-transparent text-fg-muted hover:bg-surface hover:text-fg disabled:text-fg-faint",
  danger:
    "bg-transparent text-danger hover:bg-danger/10 disabled:text-fg-faint",
};

const sizes: Record<ButtonSize, string> = {
  sm: "h-9 px-3 text-xs",
  md: "h-10 px-4 text-[13px]",
};

export const Button = forwardRef<HTMLButtonElement, ButtonProps>(
  function Button(
    {
      variant = "secondary",
      size = "md",
      iconOnly = false,
      className = "",
      type = "button",
      ...props
    },
    ref,
  ) {
    return (
      <button
        ref={ref}
        type={type}
        className={`inline-flex shrink-0 items-center justify-center gap-2 rounded-md font-medium transition-colors disabled:opacity-60 ${
          iconOnly ? "size-10 p-0" : sizes[size]
        } ${variants[variant]} ${className}`}
        {...props}
      />
    );
  },
);
