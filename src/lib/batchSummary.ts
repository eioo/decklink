function gameCount(count: number): string {
  return `${count} ${count === 1 ? "game" : "games"}`;
}

export type BatchSummaryInput = {
  action: string;
  completed: number;
  total: number;
  /** Omit "of total" for copy such as "Applied official artwork to 3 games." */
  includeTotal?: boolean;
  /** Detail lines that sit before warning and failure counts. */
  extra?: readonly string[];
  warnings?: number;
  failed?: number;
};

export function formatBatchSummary({
  action,
  completed,
  total,
  includeTotal = true,
  extra = [],
  warnings = 0,
  failed = 0,
}: BatchSummaryInput): string {
  const count = includeTotal
    ? `${completed} of ${gameCount(total)}`
    : gameCount(completed);
  const parts = [`${action} ${count}.`, ...extra];
  if (warnings > 0) {
    parts.push(`${warnings} with warnings.`);
  }
  if (failed > 0) {
    parts.push(`${failed} failed.`);
  }
  return parts.join(" ");
}

export function formatNamedBatchItems(
  label: string,
  names: readonly string[],
  limit = 3,
): string | null {
  if (names.length === 0) {
    return null;
  }
  const shown = names.slice(0, limit).join(", ");
  const remaining = names.length - limit;
  return `${label}: ${shown}${remaining > 0 ? ` and ${remaining} more` : ""}.`;
}
