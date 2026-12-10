import { useState } from "react";
import { Button } from "../../components/Button";
import { Icon } from "../../components/Icon";
import { errorMessage } from "../../lib/errors";
import { engineLabel, roleLabel } from "../../lib/libraryPresentation";
import type {
  Candidate,
  Confidence,
  Installation,
  InstallationEdit,
  ShortcutMatch,
  SteamIdentityRequest,
  SteamIdentityValidation,
} from "../../types/library";

const confidenceTone: Record<Confidence, string> = {
  high: "bg-success",
  medium: "bg-warning",
  low: "bg-danger",
  unknown: "bg-fg-faint",
};

function parseOptionalId(
  value: string,
  label: string,
): { id: number | null; error: string | null } {
  const trimmed = value.trim();
  if (!trimmed) {
    return { id: null, error: null };
  }
  const parsed = Number(trimmed);
  if (!Number.isSafeInteger(parsed) || parsed <= 0) {
    return { id: null, error: `Enter a numeric ${label}.` };
  }
  return { id: parsed, error: null };
}

function ConfidenceLabel({
  label,
  value,
}: {
  label: string;
  value: Confidence;
}) {
  return (
    <span className="inline-flex items-center gap-1.5 text-[11px] text-fg-muted">
      <span
        aria-hidden="true"
        className={`size-1.5 rounded-full ${confidenceTone[value]}`}
      />
      {label}: {value}
    </span>
  );
}

function TargetRow({
  candidate,
  shortcutMatch,
  preferred,
  alternative,
  ignored,
  onPrefer,
  onAlternative,
  onIgnore,
}: {
  candidate: Candidate;
  shortcutMatch: ShortcutMatch | null;
  preferred: boolean;
  alternative: boolean;
  ignored: boolean;
  onPrefer: () => void;
  onAlternative: () => void;
  onIgnore: () => void;
}) {
  return (
    <li className="grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1 py-2">
      <input
        type="radio"
        name={`preferred-${candidate.installationId ?? candidate.id}`}
        checked={preferred}
        onChange={onPrefer}
        aria-label={`Prefer ${candidate.title}`}
        className="mt-1 size-[18px] accent-accent"
      />
      <div className="min-w-0">
        <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
          <span className="truncate text-xs font-medium text-fg">
            {candidate.title}
          </span>
          <span className="text-[11px] text-fg-muted">
            {roleLabel[candidate.role ?? "game-binary"]}
          </span>
          {candidate.recommended ? (
            <span className="text-[11px] text-accent">Recommended</span>
          ) : null}
          {candidate.auxiliary ? (
            <span className="text-[11px] text-fg-faint">Auxiliary</span>
          ) : null}
          {ignored ? (
            <span className="text-[11px] text-danger">Ignored</span>
          ) : null}
          {candidate.status === "unavailable" ? (
            <span className="text-[11px] text-danger">Unavailable</span>
          ) : null}
          {shortcutMatch ? (
            <span
              className={`inline-flex items-center gap-1.5 text-[11px] font-medium ${
                shortcutMatch.kind === "executable"
                  ? "text-success"
                  : "text-warning"
              }`}
              title={`Existing Steam shortcut: ${shortcutMatch.appName} (App ID ${shortcutMatch.appId})`}
            >
              <span
                aria-hidden="true"
                className="size-1.5 rounded-full bg-current"
              />
              {shortcutMatch.kind === "executable"
                ? "In Steam"
                : "Name already in Steam"}
              <span className="font-normal text-fg-faint">
                {shortcutMatch.appName} · {shortcutMatch.appId}
              </span>
            </span>
          ) : null}
        </div>
        <p className="truncate font-mono text-[11px] text-fg-faint">
          {candidate.relativePath ?? candidate.executable}
        </p>
        <div className="mt-1 flex flex-wrap items-center gap-x-3 gap-y-1">
          <label className="inline-flex items-center gap-1.5 text-[11px] text-fg-muted">
            <input
              type="checkbox"
              checked={alternative}
              onChange={onAlternative}
              className="size-4 accent-accent"
            />
            Alternative
          </label>
          <label className="inline-flex items-center gap-1.5 text-[11px] text-fg-muted">
            <input
              type="checkbox"
              checked={ignored}
              onChange={onIgnore}
              className="size-4 accent-accent"
            />
            Ignore
          </label>
          {candidate.selectionConfidence ? (
            <ConfidenceLabel
              label="Selection"
              value={candidate.selectionConfidence}
            />
          ) : null}
          {candidate.launchConfidence ? (
            <ConfidenceLabel
              label="Launch"
              value={candidate.launchConfidence}
            />
          ) : null}
        </div>
      </div>
    </li>
  );
}

export function InstallationDecision({
  installation,
  candidates,
  shortcutMatches,
  onSave,
  onValidate,
}: {
  installation: Installation;
  candidates: Candidate[];
  shortcutMatches: ShortcutMatch[];
  onSave: (edit: InstallationEdit) => Promise<unknown>;
  onValidate: (
    requests: SteamIdentityRequest[],
  ) => Promise<SteamIdentityValidation[]>;
}) {
  const targets = candidates.filter(
    (candidate) => candidate.installationId === installation.id,
  );
  const matchesByCandidate = new Map(
    shortcutMatches.map((match) => [match.candidateId, match]),
  );
  const duplicateCount = targets.filter((candidate) =>
    matchesByCandidate.has(candidate.id),
  ).length;
  const [title, setTitle] = useState(installation.title);
  const [preferredId, setPreferredId] = useState(
    installation.recommendedTarget ?? targets[0]?.id ?? "",
  );
  const [alternativeIds, setAlternativeIds] = useState<Set<string>>(
    () =>
      new Set(
        targets
          .filter((candidate) => candidate.recommended === false && !candidate.auxiliary)
          .map((candidate) => candidate.id),
      ),
  );
  const [ignoredIds, setIgnoredIds] = useState<Set<string>>(
    () =>
      new Set(
        targets
          .filter((candidate) => candidate.ignored)
          .map((candidate) => candidate.id),
      ),
  );
  const [appId, setAppId] = useState(
    installation.identity.appId ? String(installation.identity.appId) : "",
  );
  const [sgdbId, setSgdbId] = useState(
    installation.identity.sgdbGameId
      ? String(installation.identity.sgdbGameId)
      : "",
  );
  const [sgdbName, setSgdbName] = useState(
    installation.identity.sgdbName ?? "",
  );
  const [confirmed, setConfirmed] = useState(!installation.provisional);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const preferredCandidate = targets.find(
    (candidate) => candidate.id === preferredId,
  );

  async function save() {
    const parsedAppId = parseOptionalId(appId, "local App ID");
    const parsedSgdbId = parseOptionalId(sgdbId, "SGDB game ID");
    if (parsedAppId.error || parsedSgdbId.error) {
      setMessage(null);
      setError(parsedAppId.error ?? parsedSgdbId.error);
      return;
    }

    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      await onSave({
        id: installation.id,
        title: title.trim() || null,
        preferredTarget: preferredCandidate
          ? {
              id: preferredCandidate.id,
              executable: preferredCandidate.executable,
              workingDirectory: preferredCandidate.workingDirectory,
              kind: preferredCandidate.kind,
              title: preferredCandidate.title,
            }
          : null,
        alternativeTargetIds: Array.from(alternativeIds),
        ignoredTargetIds: Array.from(ignoredIds),
        appId: parsedAppId.id,
        sgdbGameId: parsedSgdbId.id,
        sgdbName: sgdbName.trim() || null,
        confirmed,
      });
      setMessage("Saved.");
    } catch (caught) {
      setError(
        errorMessage(caught, "Could not save installation decisions."),
      );
    } finally {
      setBusy(false);
    }
  }

  async function validate() {
    if (!appId.trim()) {
      setError("Enter a local App ID before PICS validation.");
      return;
    }
    const parsedAppId = parseOptionalId(appId, "local App ID");
    if (parsedAppId.error || parsedAppId.id === null) {
      setError(parsedAppId.error ?? "Enter a numeric local App ID.");
      return;
    }
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      const validations = await onValidate([
        {
          installationId: installation.id,
          appId: parsedAppId.id,
          installationRoot: installation.root,
          targets: targets.map((candidate) => ({
            id: candidate.id,
            relativePath: candidate.relativePath ?? candidate.executable,
          })),
        },
      ]);
      const validation = validations[0];
      setMessage(
        validation?.validated
          ? `PICS validated ${validation.name ?? "the App ID"}.`
          : "PICS did not validate this App ID.",
      );
    } catch (caught) {
      setError(errorMessage(caught, "PICS validation failed."));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="min-w-0 py-4">
      <div className="flex flex-wrap items-start justify-between gap-2">
        <div className="min-w-0">
          <h3 className="truncate text-sm font-semibold text-fg">
            {installation.title}
          </h3>
          <p className="truncate font-mono text-[11px] text-fg-faint">
            {installation.root}
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
          <span className="text-[11px] text-fg-muted">
            {engineLabel[installation.engine]}
          </span>
          <ConfidenceLabel label="Root" value={installation.rootConfidence} />
          <ConfidenceLabel
            label="Identity"
            value={installation.identityConfidence}
          />
          <ConfidenceLabel
            label="Launch"
            value={installation.launchConfidence}
          />
          {!installation.provisional ? (
            <span className="text-[11px] text-success">Confirmed</span>
          ) : null}
          {duplicateCount > 0 ? (
            <span className="inline-flex items-center gap-1.5 text-[11px] text-fg-muted">
              <span
                aria-hidden="true"
                className="size-1.5 rounded-full bg-success"
              />
              {duplicateCount} existing{" "}
              {duplicateCount === 1 ? "shortcut" : "shortcuts"}
            </span>
          ) : null}
        </div>
      </div>

      <div className="mt-3 grid min-w-0 gap-3 lg:grid-cols-[minmax(0,1fr)_300px]">
        <div className="min-w-0">
          <ul className="divide-y divide-line-subtle">
            {targets.map((candidate) => (
              <TargetRow
                key={candidate.id}
                candidate={candidate}
                shortcutMatch={matchesByCandidate.get(candidate.id) ?? null}
                preferred={preferredId === candidate.id}
                alternative={alternativeIds.has(candidate.id)}
                ignored={ignoredIds.has(candidate.id)}
                onPrefer={() => setPreferredId(candidate.id)}
                onAlternative={() =>
                  setAlternativeIds((previous) => {
                    const next = new Set(previous);
                    if (next.has(candidate.id)) next.delete(candidate.id);
                    else next.add(candidate.id);
                    return next;
                  })
                }
                onIgnore={() =>
                  setIgnoredIds((previous) => {
                    const next = new Set(previous);
                    if (next.has(candidate.id)) next.delete(candidate.id);
                    else next.add(candidate.id);
                    return next;
                  })
                }
              />
            ))}
          </ul>
          {targets.length === 0 ? (
            <p className="py-3 text-xs text-fg-muted">
              No launch targets were discovered for this installation.
            </p>
          ) : null}

          <details className="mt-3 border-t border-line-subtle pt-3">
            <summary className="cursor-pointer text-xs text-fg-muted">
              Evidence and debug report
            </summary>
            <ul className="mt-2 space-y-1 text-[11px] text-fg-muted">
              {installation.evidence.map((value) => (
                <li key={value}>{value}</li>
              ))}
              {targets.flatMap((candidate) =>
                (candidate.evidence ?? []).map((evidence) => (
                  <li key={`${candidate.id}-${evidence.kind}-${evidence.detail}`}>
                    {candidate.title}: {evidence.detail}
                  </li>
                )),
              )}
            </ul>
            <pre className="mt-2 max-h-64 min-w-0 overflow-auto rounded-md border border-line bg-sunken p-2 text-[10px] text-fg-muted">
              {JSON.stringify(
                {
                  installation,
                  targets,
                  shortcutMatches: targets
                    .map((candidate) => matchesByCandidate.get(candidate.id))
                    .filter((match) => match !== undefined),
                },
                null,
                2,
              )}
            </pre>
          </details>
        </div>

        <div className="grid min-w-0 content-start gap-2">
          <label className="grid gap-1 text-[11px] text-fg-muted">
            Title
            <input
              value={title}
              onChange={(event) => setTitle(event.target.value)}
              className="h-10 w-full min-w-0 rounded-md border border-line bg-surface px-2 text-xs text-fg"
            />
          </label>
          <div className="grid min-w-0 grid-cols-2 gap-2">
            <label className="grid gap-1 text-[11px] text-fg-muted">
              Local App ID
              <input
                value={appId}
                onChange={(event) => setAppId(event.target.value)}
                inputMode="numeric"
                className="h-10 w-full min-w-0 rounded-md border border-line bg-surface px-2 text-xs text-fg"
              />
            </label>
            <label className="grid gap-1 text-[11px] text-fg-muted">
              SGDB game ID
              <input
                value={sgdbId}
                onChange={(event) => setSgdbId(event.target.value)}
                inputMode="numeric"
                className="h-10 w-full min-w-0 rounded-md border border-line bg-surface px-2 text-xs text-fg"
              />
            </label>
          </div>
          <label className="grid gap-1 text-[11px] text-fg-muted">
            SGDB name
            <input
              value={sgdbName}
              onChange={(event) => setSgdbName(event.target.value)}
              className="h-10 w-full min-w-0 rounded-md border border-line bg-surface px-2 text-xs text-fg"
            />
          </label>
          <label className="inline-flex items-center gap-2 text-xs text-fg-muted">
            <input
              type="checkbox"
              checked={confirmed}
              onChange={(event) => setConfirmed(event.target.checked)}
              className="size-[18px] accent-accent"
            />
            Confirmed installation
          </label>
          <div className="flex flex-wrap gap-2">
            <Button
              variant="primary"
              onClick={() => void save()}
              disabled={busy}
            >
              <Icon name="check" className="size-[18px]" />
              Save decisions
            </Button>
            <Button
              variant="secondary"
              onClick={() => void validate()}
              disabled={busy || !appId.trim()}
            >
              <Icon name="refresh" className="size-[18px]" />
              Validate with PICS
            </Button>
          </div>
          {message ? (
            <p role="status" className="text-[11px] text-success">
              {message}
            </p>
          ) : null}
          {error ? (
            <p role="alert" className="text-[11px] text-danger">
              {error}
            </p>
          ) : null}
          <div className="text-[11px] text-fg-muted">
            <p>
              Identity: {installation.identity.appIdSource ?? "unknown source"}
              {installation.identity.picsValidated ? " · PICS validated" : ""}
            </p>
            <p>
              PICS launch options:{" "}
              {installation.identity.picsLaunchOptions.length}
            </p>
            {installation.identity.picsLaunchOptions.length > 0 ? (
              <ul className="mt-1 space-y-1">
                {installation.identity.picsLaunchOptions.map((option) => (
                  <li key={option.key}>
                    {option.executable ?? "unknown"}
                    {option.default ? " (default)" : ""}
                    {option.matchedRelativePath
                      ? ` → ${option.matchedRelativePath}`
                      : " (no local match)"}
                  </li>
                ))}
              </ul>
            ) : null}
          </div>
        </div>
      </div>
    </section>
  );
}

