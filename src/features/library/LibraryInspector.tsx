import type { DeckLinkApi } from "../../lib/ipc/contract";
import type { CandidateArtwork } from "../../types/artwork";
import type {
  Candidate,
  CandidateEdit,
  Installation,
  ShortcutMatch,
} from "../../types/library";
import { GameInspector } from "./GameInspector";
import type { LibraryGroup } from "./libraryGroups";

type LibraryInspectorProps = {
  api: DeckLinkApi;
  candidate: Candidate;
  group: LibraryGroup;
  installation: Installation | null;
  installationCandidates: Candidate[];
  shortcutMatch: ShortcutMatch | null;
  artwork: CandidateArtwork | null;
  onArtworkSaved: (artwork: CandidateArtwork[]) => void;
  onClose: () => void;
  onSave: (edit: CandidateEdit) => Promise<void>;
  onRemoveManual: (id: string) => Promise<void>;
  onChangeTarget: (candidateId: string) => void;
  onOpenReport: () => void;
  onRequestImport: (candidate: Candidate) => void;
};

export function LibraryInspector({
  api,
  candidate,
  group,
  installation,
  installationCandidates,
  shortcutMatch,
  artwork,
  onArtworkSaved,
  onClose,
  onSave,
  onRemoveManual,
  onChangeTarget,
  onOpenReport,
  onRequestImport,
}: LibraryInspectorProps) {
  return (
    <>
      <button
        type="button"
        aria-label="Close game details"
        onClick={onClose}
        className="fixed inset-0 top-14 z-30 hidden bg-window/75 max-[1099px]:block"
      />
      <GameInspector
        key={candidate.id}
        api={api}
        candidate={candidate}
        group={group}
        installation={installation}
        installationCandidates={installationCandidates}
        shortcutMatch={shortcutMatch}
        artwork={artwork}
        onArtworkSaved={onArtworkSaved}
        onClose={onClose}
        onSave={onSave}
        onRemoveManual={onRemoveManual}
        onChangeTarget={onChangeTarget}
        onOpenReport={onOpenReport}
        onRequestImport={onRequestImport}
      />
    </>
  );
}
