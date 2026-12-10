import { Button } from "./Button";
import { Icon } from "./Icon";

type ErrorBannerProps = {
  message: string;
  title?: string;
  onRetry?: () => void;
  retryLabel?: string;
  variant?: "banner" | "inline";
  className?: string;
};

export function ErrorBanner({
  message,
  title,
  onRetry,
  retryLabel = "Try again",
  variant = "banner",
  className = "",
}: ErrorBannerProps) {
  if (variant === "inline") {
    return (
      <div
        role="alert"
        className={`flex items-start gap-2 rounded-md border border-danger/30 bg-danger/10 px-2.5 py-2 ${className}`}
      >
        <Icon name="warning" className="mt-0.5 size-[18px] shrink-0 text-danger" />
        <div className="min-w-0 flex-1">
          {title ? (
            <p className="text-[11px] font-medium text-fg">{title}</p>
          ) : null}
          <p className="text-[11px] leading-relaxed text-fg-muted">{message}</p>
        </div>
        {onRetry ? (
          <Button variant="danger" size="sm" onClick={onRetry}>
            {retryLabel}
          </Button>
        ) : null}
      </div>
    );
  }

  return (
    <div
      role="alert"
      className={`flex flex-col gap-3 rounded-md border border-danger/30 bg-danger/10 px-3 py-2.5 sm:flex-row sm:items-start ${className}`}
    >
      <Icon name="warning" className="mt-0.5 size-[18px] shrink-0 text-danger" />
      <div className="min-w-0 flex-1">
        <p className="text-[13px] font-medium text-fg">
          {title ?? "Something went wrong"}
        </p>
        <p className="mt-0.5 text-xs leading-relaxed text-fg-muted">{message}</p>
      </div>
      {onRetry ? (
        <Button variant="danger" onClick={onRetry}>
          {retryLabel}
        </Button>
      ) : null}
    </div>
  );
}
