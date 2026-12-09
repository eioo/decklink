import { Button } from "./Button";
import { Icon } from "./Icon";

type ErrorBannerProps = {
  message: string;
  title?: string;
  onRetry?: () => void;
};

export function ErrorBanner({
  message,
  title = "Something went wrong",
  onRetry,
}: ErrorBannerProps) {
  return (
    <div
      role="alert"
      className="flex flex-col gap-3 rounded-md border border-danger/30 bg-danger/10 px-3 py-2.5 sm:flex-row sm:items-start"
    >
      <Icon name="warning" className="mt-0.5 size-4 shrink-0 text-danger" />
      <div className="min-w-0 flex-1">
        <p className="text-[13px] font-medium text-fg">{title}</p>
        <p className="mt-0.5 text-xs leading-relaxed text-fg-muted">{message}</p>
      </div>
      {onRetry ? (
        <Button variant="danger" onClick={onRetry}>
          Try again
        </Button>
      ) : null}
    </div>
  );
}
