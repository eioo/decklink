import { Button } from "../../../components/Button";
import { Icon } from "../../../components/Icon";
import { engineLabel, roleLabel } from "../../../lib/libraryPresentation";
import type { Candidate, Installation } from "../../../types/library";
import { ConfidenceLine } from "./InspectorParts";

export function InspectorDetectionDetails({
  candidate,
  installation,
  excluded,
  onOpenReport,
}: {
  candidate: Candidate;
  installation: Installation | null;
  excluded: Candidate[];
  onOpenReport: () => void;
}) {
  return (
    <details className="border-t border-line-subtle py-4">
      <summary className="cursor-pointer text-xs font-semibold text-fg-muted">
        Detection details
      </summary>
      <div className="mt-3 space-y-3">
        <div className="flex flex-wrap gap-x-3 gap-y-1.5">
          <span className="text-[11px] text-fg-muted">
            {roleLabel[candidate.role ?? "game-binary"]}
          </span>
          {candidate.engine ? (
            <span className="text-[11px] text-fg-muted">
              {engineLabel[candidate.engine]}
            </span>
          ) : null}
          <ConfidenceLine
            label="Selection"
            value={candidate.selectionConfidence}
          />
          <ConfidenceLine label="Launch" value={candidate.launchConfidence} />
          <ConfidenceLine
            label="Identity"
            value={candidate.identityConfidence}
          />
        </div>

        {candidate.reasons.length > 0 ? (
          <ul className="space-y-1 text-[11px] leading-relaxed text-fg-muted">
            {candidate.reasons.map((reason) => (
              <li key={reason}>{reason}</li>
            ))}
          </ul>
        ) : null}

        {(candidate.evidence ?? []).length > 0 ? (
          <ul className="space-y-1 text-[11px] leading-relaxed text-fg-faint">
            {(candidate.evidence ?? []).map((evidence) => (
              <li key={`${evidence.kind}-${evidence.detail}`}>
                {evidence.detail}
              </li>
            ))}
          </ul>
        ) : null}

        {installation ? (
          <dl className="grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1 text-[11px]">
            <dt className="text-fg-faint">Engine</dt>
            <dd className="text-fg-muted">
              {engineLabel[installation.engine]}
            </dd>
            <dt className="text-fg-faint">Identity</dt>
            <dd className="text-fg-muted">
              {installation.identity.appId
                ? `App ID ${installation.identity.appId}`
                : "No local App ID"}
              {installation.identity.appIdSource
                ? ` · ${installation.identity.appIdSource}`
                : ""}
            </dd>
            <dt className="text-fg-faint">PICS</dt>
            <dd className="text-fg-muted">
              {installation.identity.picsValidated
                ? `Validated${installation.identity.picsName ? ` · ${installation.identity.picsName}` : ""}`
                : "Not validated"}
              {installation.identity.picsLaunchOptions.length > 0
                ? ` · ${installation.identity.picsLaunchOptions.length} launch ${
                    installation.identity.picsLaunchOptions.length === 1
                      ? "option"
                      : "options"
                  }`
                : ""}
            </dd>
            <dt className="text-fg-faint">SGDB</dt>
            <dd className="text-fg-muted">
              {installation.identity.sgdbGameId
                ? `${installation.identity.sgdbGameId}${installation.identity.sgdbName ? ` · ${installation.identity.sgdbName}` : ""}`
                : "Not matched"}
            </dd>
          </dl>
        ) : null}

        <div>
          <p className="text-[11px] font-medium text-fg-muted">
            Excluded executables
          </p>
          {excluded.length > 0 ? (
            <ul className="mt-1 space-y-1">
              {excluded.map((value) => (
                <li
                  key={value.id}
                  className="font-mono text-[10px] leading-relaxed text-fg-faint"
                >
                  {value.relativePath ?? value.executable}
                  {value.ignored ? " · ignored" : " · helper"}
                </li>
              ))}
            </ul>
          ) : (
            <p className="mt-1 text-[11px] text-fg-faint">
              No excluded executables for this installation.
            </p>
          )}
        </div>

        <Button variant="secondary" size="sm" onClick={onOpenReport}>
          Open detection report
          <Icon name="chevron-right" className="size-[18px]" />
        </Button>
      </div>
    </details>
  );
}
