import type { Candidate, Installation } from "../../types/library";
import {
  isSelectable,
  matchesCandidateQuery,
  matchesLibraryFilter,
  type LibraryFilter,
} from "./libraryFilters";
import type { LibrarySort } from "./libraryViewPreferences";

export type LibraryGroup = {
  id: string;
  installation: Installation | null;
  title: string;
  root: string;
  targets: Candidate[];
  target: Candidate;
};

export function buildLibraryGroups(
  installations: readonly Installation[],
  candidates: readonly Candidate[],
  targetChoices: Readonly<Record<string, string>>,
  showAuxiliary: boolean,
): LibraryGroup[] {
  const installationIds = new Set(installations.map((value) => value.id));
  const targetsByGroup = new Map<string, Candidate[]>();

  for (const candidate of candidates) {
    if (!showAuxiliary && (candidate.auxiliary || candidate.ignored)) {
      continue;
    }
    const key = candidate.installationId ?? candidate.id;
    const values = targetsByGroup.get(key) ?? [];
    values.push(candidate);
    targetsByGroup.set(key, values);
  }

  const groups: LibraryGroup[] = [];
  for (const installation of installations) {
    const targets = targetsByGroup.get(installation.id);
    if (!targets || targets.length === 0) {
      continue;
    }
    groups.push(
      makeGroup(
        installation.id,
        installation,
        targets,
        targetChoices[installation.id],
      ),
    );
    targetsByGroup.delete(installation.id);
  }

  for (const [id, targets] of targetsByGroup) {
    if (installationIds.has(id)) {
      continue;
    }
    groups.push(makeGroup(id, null, targets, targetChoices[id]));
  }

  return groups.sort((left, right) =>
    left.title.localeCompare(right.title, undefined, { sensitivity: "base" }),
  );
}

function makeGroup(
  id: string,
  installation: Installation | null,
  targets: Candidate[],
  chosenTargetId: string | undefined,
): LibraryGroup {
  const chosen =
    targets.find((candidate) => candidate.id === chosenTargetId) ??
    targets.find((candidate) => candidate.id === installation?.recommendedTarget) ??
    targets.find((candidate) => candidate.recommended) ??
    targets[0];

  return {
    id,
    installation,
    title: installation?.title ?? chosen.title,
    root:
      installation?.root ??
      chosen.installationRoot ??
      chosen.workingDirectory,
    targets,
    target: chosen,
  };
}

export function filterGroups(
  groups: readonly LibraryGroup[],
  query: string,
  filter: LibraryFilter,
): LibraryGroup[] {
  const needle = query.trim().toLocaleLowerCase();

  return groups.filter((group) => {
    if (
      filter !== "all" &&
      !group.targets.some((candidate) => matchesLibraryFilter(candidate, filter))
    ) {
      return false;
    }
    if (needle.length === 0) {
      return true;
    }

    return (
      group.title.toLocaleLowerCase().includes(needle) ||
      group.root.toLocaleLowerCase().includes(needle) ||
      group.targets.some((candidate) => matchesCandidateQuery(candidate, needle))
    );
  });
}

const statusRank: Record<Candidate["status"], number> = {
  conflict: 0,
  unavailable: 1,
  discovered: 2,
  "in-steam": 3,
};

export function sortGroups(
  groups: readonly LibraryGroup[],
  sort: LibrarySort,
): LibraryGroup[] {
  const byTitle = (left: LibraryGroup, right: LibraryGroup) =>
    left.title.localeCompare(right.title, undefined, { sensitivity: "base" });

  return [...groups].sort((left, right) => {
    if (sort === "title-desc") {
      return byTitle(right, left);
    }
    if (sort === "status") {
      return statusRank[left.target.status] - statusRank[right.target.status] ||
        byTitle(left, right);
    }
    return byTitle(left, right);
  });
}

export function selectableGroupTarget(
  group: LibraryGroup,
): Candidate | null {
  return isSelectable(group.target) ? group.target : null;
}

export function groupTargetLabel(candidate: Candidate): string {
  const executable = candidate.executable.split(/[\\/]/).pop();
  if (!executable || executable === candidate.title) {
    return candidate.title;
  }
  return `${candidate.title} — ${executable}`;
}
