import { useState, type Dispatch, type SetStateAction } from "react";
import { errorMessage } from "../../lib/errors";
import { isSelectable } from "./libraryFilters";
import type { LibraryGroup } from "./libraryGroups";
import type { Candidate, InstallationEdit } from "../../types/library";

export type FailedTargetSave = {
  message: string;
  groupId: string;
  candidateId: string;
};

type SaveInstallation = (edit: InstallationEdit) => Promise<unknown>;

/**
 * Persists launch-target choices through the existing installation update and
 * restores both the visible choice and any selection when it fails.
 */
export function useLibraryTargetSave({
  candidates,
  selected,
  setSelected,
  inspectorId,
  setInspectorId,
  saveInstallation,
  targetChoices,
  setTargetChoices,
}: {
  candidates: readonly Candidate[];
  selected: ReadonlySet<string>;
  setSelected: Dispatch<SetStateAction<ReadonlySet<string>>>;
  inspectorId: string | null;
  setInspectorId: Dispatch<SetStateAction<string | null>>;
  saveInstallation: SaveInstallation;
  targetChoices: Record<string, string>;
  setTargetChoices: Dispatch<SetStateAction<Record<string, string>>>;
}) {
  const [targetError, setTargetError] = useState<FailedTargetSave | null>(null);

  async function changeTarget(group: LibraryGroup, candidateId: string) {
    const target = group.targets.find(
      (candidate) => candidate.id === candidateId,
    );
    if (!target) {
      return;
    }

    const previousChoice = targetChoices[group.id];
    const previousTargetId = group.target.id;
    const previousTargetSelected = selected.has(previousTargetId);
    const targetWasSelected = selected.has(target.id);
    const inspectorWasHere =
      inspectorId !== null &&
      group.targets.some((candidate) => candidate.id === inspectorId);

    setTargetChoices((previous) => ({
      ...previous,
      [group.id]: candidateId,
    }));
    setSelected((previous) => {
      if (!previous.has(previousTargetId)) {
        return previous;
      }
      const next = new Set(previous);
      next.delete(previousTargetId);
      if (isSelectable(target)) {
        next.add(target.id);
      }
      return next;
    });

    const installation = group.installation;
    if (!installation) {
      if (inspectorWasHere) {
        setInspectorId(candidateId);
      }
      return;
    }

    // The visible group excludes ignored and auxiliary targets while helpers
    // are hidden, so persist decisions from every candidate in the install.
    const installationTargets = candidates.filter(
      (candidate) => candidate.installationId === installation.id,
    );

    setTargetError(null);
    try {
      await saveInstallation({
        id: installation.id,
        title: installation.title,
        preferredTarget: {
          id: target.id,
          executable: target.executable,
          workingDirectory: target.workingDirectory,
          kind: target.kind,
          title: target.title,
        },
        alternativeTargetIds: installationTargets
          .filter(
            (candidate) =>
              candidate.id !== target.id &&
              !candidate.auxiliary &&
              !candidate.ignored,
          )
          .map((candidate) => candidate.id),
        ignoredTargetIds: installationTargets
          .filter((candidate) => candidate.ignored)
          .map((candidate) => candidate.id),
        appId: installation.identity.appId,
        sgdbGameId: installation.identity.sgdbGameId,
        sgdbName: installation.identity.sgdbName,
        confirmed: !installation.provisional,
      });
      if (inspectorWasHere) {
        setInspectorId(candidateId);
      }
    } catch (caught) {
      setTargetChoices((previous) => {
        if (previous[group.id] !== candidateId) {
          return previous;
        }
        if (previousChoice === undefined) {
          const next = { ...previous };
          delete next[group.id];
          return next;
        }
        return { ...previous, [group.id]: previousChoice };
      });
      setSelected((previous) => {
        const next = new Set(previous);
        if (previousTargetSelected) {
          next.add(previousTargetId);
        } else {
          next.delete(previousTargetId);
        }
        if (targetWasSelected) {
          next.add(target.id);
        } else {
          next.delete(target.id);
        }
        return next;
      });
      setTargetError({
        message: errorMessage(
          caught,
          "Could not save the selected launch target.",
        ),
        groupId: group.id,
        candidateId,
      });
    }
  }

  return {
    targetError,
    setTargetError,
    changeTarget,
  };
}
