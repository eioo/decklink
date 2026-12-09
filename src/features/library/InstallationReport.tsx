import { Button } from "../../components/Button";
import { Icon } from "../../components/Icon";
import type {
  Candidate,
  Installation,
  InstallationEdit,
  ShortcutMatch,
  SteamIdentityRequest,
  SteamIdentityValidation,
} from "../../types/library";
import { InstallationDecision } from "./InstallationDecision";

export function InstallationReport({
  installations,
  candidates,
  shortcutMatches,
  onSave,
  onValidate,
  onClose,
}: {
  installations: Installation[];
  candidates: Candidate[];
  shortcutMatches: ShortcutMatch[];
  onSave: (edit: InstallationEdit) => Promise<unknown>;
  onValidate: (
    requests: SteamIdentityRequest[],
  ) => Promise<SteamIdentityValidation[]>;
  onClose: () => void;
}) {
  return (
    <section className="mb-4 min-w-0 border-b border-line pb-4">
      <div className="flex items-center justify-between gap-3">
        <div>
          <h2 className="text-sm font-semibold text-fg">Discovery report</h2>
          <p className="mt-0.5 text-xs text-fg-muted">
            {installations.length}{" "}
            {installations.length === 1 ? "installation" : "installations"} ·
            review targets, identity and evidence
            {shortcutMatches.length > 0
              ? ` · ${shortcutMatches.length} shortcut ${
                  shortcutMatches.length === 1 ? "match" : "matches"
                }`
              : ""}
          </p>
        </div>
        <Button variant="ghost" onClick={onClose}>
          <Icon name="close" className="size-4" />
          Close report
        </Button>
      </div>
      <div className="mt-2 divide-y divide-line-subtle">
        {installations.map((installation) => (
          <InstallationDecision
            key={installation.id}
            installation={installation}
            candidates={candidates}
            shortcutMatches={shortcutMatches}
            onSave={onSave}
            onValidate={onValidate}
          />
        ))}
      </div>
      {installations.length === 0 ? (
        <p className="py-4 text-xs text-fg-muted">
          No installations yet. Run a scan to populate the report.
        </p>
      ) : null}
    </section>
  );
}
