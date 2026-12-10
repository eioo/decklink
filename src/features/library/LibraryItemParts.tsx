import { Button } from "../../components/Button";
import { Icon } from "../../components/Icon";
import { Select } from "../../components/Select";
import { StatusBadge } from "../../components/StatusBadge";
import { engineLabel, kindLabel } from "../../lib/libraryPresentation";
import type { Candidate } from "../../types/library";
import { groupTargetLabel } from "./libraryGroups";

type LibraryItemMetaProps = {
  candidate: Candidate;
  variant: "card" | "row";
};

export function LibraryItemMeta({
  candidate,
  variant,
}: LibraryItemMetaProps) {
  const engine =
    candidate.engine && candidate.engine !== "unknown"
      ? engineLabel[candidate.engine]
      : null;

  if (variant === "row") {
    return (
      <p className="mt-0.5 flex flex-wrap items-center gap-1.5 text-[11px] text-fg-muted">
        <span>{kindLabel[candidate.kind]}</span>
        {engine ? <span>{engine}</span> : null}
        <StatusBadge status={candidate.status} />
        {candidate.recommended ? (
          <span className="text-accent">Recommended</span>
        ) : null}
      </p>
    );
  }

  return (
    <>
      <p className="mt-0.5 flex min-w-0 flex-wrap items-center gap-x-1.5 gap-y-0.5 text-[11px] text-fg-muted">
        <StatusBadge status={candidate.status} />
        {engine ? <span>{engine}</span> : null}
        {candidate.recommended ? (
          <span className="text-accent">Recommended</span>
        ) : null}
      </p>
      <p className="sr-only">
        {kindLabel[candidate.kind]}
        {candidate.manual ? ", Manual" : ""}
      </p>
    </>
  );
}

type LaunchTargetSelectProps = {
  candidate: Candidate;
  targets: Candidate[];
  onTargetChange?: (candidateId: string) => void;
  className?: string;
};

export function LaunchTargetSelect({
  candidate,
  targets,
  onTargetChange,
  className,
}: LaunchTargetSelectProps) {
  if (targets.length <= 1 || !onTargetChange) {
    return null;
  }

  return (
    <div className={className}>
      <Select
        controlSize="sm"
        value={candidate.id}
        aria-label={`Launch target for ${candidate.title}`}
        onChange={(event) => onTargetChange(event.target.value)}
      >
        {targets.map((target) => (
          <option key={target.id} value={target.id}>
            {groupTargetLabel(target)}
          </option>
        ))}
      </Select>
    </div>
  );
}

type LibraryEditActionProps = {
  candidate: Candidate;
  onEdit: (candidate: Candidate) => void;
  variant: "overlay" | "inline";
};

export function LibraryEditAction({
  candidate,
  onEdit,
  variant,
}: LibraryEditActionProps) {
  if (variant === "overlay") {
    return (
      // Paired control: centered 20px glyph on the selection control's ground
      <button
        type="button"
        onClick={() => onEdit(candidate)}
        aria-label={`Edit ${candidate.title}`}
        title={`Edit ${candidate.title}`}
        className="absolute top-0 right-0 flex size-10 items-center justify-center rounded-md bg-sunken/90 text-fg-muted transition-colors hover:bg-raised hover:text-fg"
      >
        <Icon name="pencil" className="size-5" />
      </button>
    );
  }

  return (
    <Button
      variant="ghost"
      iconOnly
      onClick={() => onEdit(candidate)}
      aria-label={`Edit ${candidate.title}`}
      title={`Edit ${candidate.title}`}
    >
      <Icon name="pencil" className="size-4" />
    </Button>
  );
}
