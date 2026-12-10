import type { Duplicate } from "./duplicates";
import type { ImportOutcome } from "./outcomes";

export function ImportState({
  duplicate,
  outcome,
  updateReady = false,
}: {
  duplicate: Duplicate | null;
  outcome?: ImportOutcome;
  updateReady?: boolean;
}) {
  const state = outcome?.state;

  if (state === "importing" || state === "artworkUpdating") {
    return (
      <span className="flex shrink-0 items-center gap-1.5 text-[11px] font-medium text-accent">
        <span
          aria-hidden="true"
          className="size-1.5 animate-pulse rounded-full bg-current motion-reduce:animate-none"
        />
        {state === "importing" ? "Adding…" : "Updating artwork…"}
      </span>
    );
  }
  if (outcome?.state === "updating") {
    return (
      <span className="flex shrink-0 items-center gap-1.5 text-[11px] font-medium text-accent">
        <span
          aria-hidden="true"
          className="size-1.5 animate-pulse rounded-full bg-current motion-reduce:animate-none"
        />
        {outcome.fields ? "Updating…" : "Updating artwork…"}
      </span>
    );
  }
  if (state === "added") {
    return (
      <span className="flex shrink-0 items-center gap-1.5 text-[11px] font-medium text-success">
        <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
        Added
      </span>
    );
  }
  if (state === "updated") {
    return (
      <span className="flex shrink-0 items-center gap-1.5 text-[11px] font-medium text-success">
        <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
        Updated
      </span>
    );
  }
  if (state === "updatedWithWarnings") {
    return (
      <span className="flex shrink-0 items-center gap-1.5 text-[11px] font-medium text-warning">
        <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
        Updated with warnings
      </span>
    );
  }
  if (outcome?.state === "artworkUpdated") {
    return (
      <span
        className={`flex shrink-0 items-center gap-1.5 text-[11px] font-medium ${
          outcome.warnings.length > 0 ? "text-warning" : "text-success"
        }`}
      >
        <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
        {outcome.warnings.length > 0
          ? "Artwork updated with warnings"
          : "Artwork updated"}
      </span>
    );
  }
  if (state === "addedWithWarnings") {
    return (
      <span className="flex shrink-0 items-center gap-1.5 text-[11px] font-medium text-warning">
        <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
        Added with warnings
      </span>
    );
  }
  if (
    state === "failed" ||
    state === "updateFailed" ||
    state === "artworkFailed"
  ) {
    return (
      <span className="flex shrink-0 items-center gap-1.5 text-[11px] font-medium text-danger">
        <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
        {state === "failed"
          ? "Not added"
          : state === "updateFailed"
            ? "Not updated"
            : "Artwork not updated"}
      </span>
    );
  }
  if (duplicate) {
    const update = updateReady && duplicate.kind === "executable";
    return (
      <span
        className={`flex shrink-0 items-center gap-1.5 text-[11px] font-medium ${
          update
            ? "text-accent"
            : duplicate.kind === "executable"
              ? "text-success"
              : "text-warning"
        }`}
        title={
          update
            ? "The existing Steam shortcut will be updated with the saved name and artwork."
            : duplicate.kind === "executable"
              ? "An existing Steam shortcut uses this executable."
              : duplicate.kind === "name"
                ? "A different Steam shortcut already uses this display name."
                : "The shortcut conflicts with an existing Steam entry."
        }
      >
        <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
        {update
          ? "Ready to update"
          : duplicate.kind === "executable"
            ? "Already in Steam"
            : duplicate.kind === "name"
              ? "Name already in Steam"
              : "Shortcut conflict"}
      </span>
    );
  }

  return (
    <span className="flex shrink-0 items-center gap-1.5 text-[11px] font-medium text-accent">
      <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
      Ready
    </span>
  );
}
