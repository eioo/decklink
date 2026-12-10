import { useCallback, useEffect, useState } from "react";
import { Button } from "../../components/Button";
import { ErrorBanner } from "../../components/ErrorBanner";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import type {
  ImportBackupSummary,
  ImportStatus,
  UnreadableImportBackup,
} from "../../types/steam";

type ImportBackupsProps = {
  api: DeckLinkApi;
};

function formatCreatedAt(createdAtMs: number): string {
  return new Intl.DateTimeFormat(undefined, {
    dateStyle: "medium",
    timeStyle: "short",
  }).format(new Date(createdAtMs));
}

function statusLabel(status: ImportStatus): string {
  switch (status) {
    case "committed":
      return "Committed";
    case "restored":
      return "Restored";
    case "failed":
      return "Failed and rolled back";
    case "prepared":
      return "Interrupted";
    case "needs_recovery":
      return "Needs manual recovery";
  }
}

function statusTone(status: ImportStatus): string {
  switch (status) {
    case "committed":
      return "text-success";
    case "failed":
    case "needs_recovery":
      return "text-danger";
    case "prepared":
      return "text-warning";
    case "restored":
      return "text-fg-muted";
  }
}

export function ImportBackups({ api }: ImportBackupsProps) {
  const [backups, setBackups] = useState<ImportBackupSummary[]>([]);
  const [unreadable, setUnreadable] = useState<UnreadableImportBackup[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [confirmingId, setConfirmingId] = useState<string | null>(null);
  const [restoringId, setRestoringId] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const listing = await api.listImportBackups();
      setBackups(listing.backups);
      setUnreadable(listing.unreadable);
    } catch (caught) {
      setError(errorMessage(caught, "Could not read import backups."));
    } finally {
      setLoading(false);
    }
  }, [api]);

  useEffect(() => {
    let cancelled = false;
    api
      .listImportBackups()
      .then((listing) => {
        if (!cancelled) {
          setBackups(listing.backups);
          setUnreadable(listing.unreadable);
        }
      })
      .catch((caught) => {
        if (!cancelled) {
          setError(errorMessage(caught, "Could not read import backups."));
        }
      })
      .finally(() => {
        if (!cancelled) {
          setLoading(false);
        }
      });
    return () => {
      cancelled = true;
    };
  }, [api]);

  async function restore(backupId: string) {
    setRestoringId(backupId);
    setError(null);
    setMessage(null);
    try {
      await api.restoreImportBackup(backupId, true);
      setMessage("Backup restored.");
      setConfirmingId(null);
      await load();
    } catch (caught) {
      setError(errorMessage(caught, "Could not restore the import backup."));
    } finally {
      setRestoringId(null);
    }
  }

  const busy = loading || restoringId !== null;

  return (
    <div>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <p className="text-[11px] font-medium text-fg-faint">
          Offline import backups
        </p>
        <Button
          variant="secondary"
          size="sm"
          onClick={() => void load()}
          disabled={busy}
          aria-label="Refresh import backups"
        >
          {loading ? "Loading…" : "Refresh"}
        </Button>
      </div>

      {error ? (
        <ErrorBanner
          className="mt-2"
          title="Backup operation failed"
          message={error}
        />
      ) : null}

      {message ? (
        <p role="status" className="mt-2 text-[11px] text-success">
          {message}
        </p>
      ) : null}

      <div className="mt-3">
        {loading && backups.length === 0 && unreadable.length === 0 ? (
          <p role="status" className="text-xs text-fg-faint">
            Loading import backups…
          </p>
        ) : backups.length === 0 && unreadable.length === 0 ? (
          <p className="text-xs leading-relaxed text-fg-muted">
            No import backups yet. Offline imports create one automatically
            before writing.
          </p>
        ) : (
          <>
            {unreadable.length > 0 ? (
              <div className="space-y-2">
                {unreadable.map((entry) => (
                  <ErrorBanner
                    key={entry.id}
                    title={`Damaged import backup: ${entry.id}`}
                    message={`${entry.error} This backup cannot be restored.`}
                  />
                ))}
              </div>
            ) : null}

            {backups.length > 0 ? (
              <ul
                className={`divide-y divide-line-subtle overflow-hidden rounded-md border border-line bg-surface${
                  unreadable.length > 0 ? " mt-3" : ""
                }`}
              >
                {backups.map((backup) => (
                  <li key={backup.id} className="px-3.5 py-2.5">
                    <div className="flex flex-wrap items-start justify-between gap-3">
                      <div className="min-w-0">
                        <p className="text-[13px] font-medium text-fg">
                          {formatCreatedAt(backup.createdAtMs)}
                        </p>
                        <p className="mt-0.5 text-[11px] break-all text-fg-faint">
                          {backup.targetPath}
                        </p>
                        <p
                          className={`mt-1 flex items-center gap-1.5 text-[11px] font-medium ${statusTone(
                            backup.status,
                          )}`}
                        >
                          <span
                            aria-hidden="true"
                            className="size-1.5 rounded-full bg-current"
                          />
                          {statusLabel(backup.status)}
                        </p>
                        {!backup.hasOriginal ? (
                          <p className="mt-1 text-[11px] text-fg-faint">
                            No earlier file existed. Restoring removes the
                            imported shortcuts file.
                          </p>
                        ) : null}
                      </div>

                      {confirmingId === backup.id ? (
                        <div className="flex flex-wrap items-center justify-end gap-2">
                          <p className="text-[11px] text-warning">
                            Replace current shortcuts?
                          </p>
                          <Button
                            variant="secondary"
                            size="sm"
                            onClick={() => setConfirmingId(null)}
                            disabled={busy}
                          >
                            Cancel
                          </Button>
                          <Button
                            variant="danger"
                            size="sm"
                            onClick={() => void restore(backup.id)}
                            disabled={busy}
                          >
                            {restoringId === backup.id
                              ? "Restoring…"
                              : "Restore"}
                          </Button>
                        </div>
                      ) : (
                        <Button
                          variant="secondary"
                          size="sm"
                          onClick={() => {
                            setMessage(null);
                            setConfirmingId(backup.id);
                          }}
                          disabled={busy || backup.status === "restored"}
                          title={
                            backup.status === "restored"
                              ? "This backup was already restored"
                              : "Restore this backup. Steam must be closed."
                          }
                        >
                          {backup.status === "restored"
                            ? "Restored"
                            : "Restore"}
                        </Button>
                      )}
                    </div>
                  </li>
                ))}
              </ul>
            ) : null}
          </>
        )}
      </div>
    </div>
  );
}
