type ProgressBarProps = {
  label: string;
  value?: number;
  max?: number;
  valueText?: string;
  indeterminate?: boolean;
  className?: string;
};

export function ProgressBar({
  label,
  value = 0,
  max = 100,
  valueText,
  indeterminate = false,
  className = "",
}: ProgressBarProps) {
  const percent =
    !indeterminate && max > 0
      ? Math.min(100, Math.round((value / max) * 100))
      : 0;

  return (
    <div
      role="progressbar"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={indeterminate ? undefined : 100}
      aria-valuenow={indeterminate ? undefined : percent}
      aria-valuetext={valueText}
      className={`h-1.5 overflow-hidden rounded-sm bg-sunken ${className}`}
    >
      {indeterminate ? (
        <div className="progress-indeterminate h-full w-1/3 rounded-sm bg-accent" />
      ) : (
        <div
          className="h-full rounded-sm bg-accent transition-[width] duration-200"
          style={{ width: `${percent}%` }}
        />
      )}
    </div>
  );
}
