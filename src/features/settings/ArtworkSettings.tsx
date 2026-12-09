import { useEffect, useId, useState } from "react";
import { Button } from "../../components/Button";
import { Select } from "../../components/Select";
import { Icon } from "../../components/Icon";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import type {
  ArtworkKeyStatus,
  ArtworkKeyStorage,
  OfficialArtworkSource,
} from "../../types/artwork";

type ArtworkSettingsProps = {
  api: DeckLinkApi;
};

type Feedback = {
  kind: "success" | "error";
  text: string;
};

const storageCopy: Record<
  ArtworkKeyStorage,
  { badge: string; description: string; saved: string }
> = {
  keyring: {
    badge: "System keyring",
    description: "Saved in the system keyring",
    saved: "Key saved in the system keyring.",
  },
  file: {
    badge: "Local file",
    description: "Saved in an owner-only local file",
    saved: "Key saved in an owner-only local credentials file.",
  },
  session: {
    badge: "Session only",
    description: "Configured for this session",
    saved: "Key is active for this session only.",
  },
};

export function ArtworkSettings({ api }: ArtworkSettingsProps) {
  const keyId = useId();
  const sourceId = useId();
  const [source, setSource] = useState<OfficialArtworkSource>("steam");
  const [sourceBusy, setSourceBusy] = useState(false);
  const [sourceError, setSourceError] = useState<string | null>(null);
  const [status, setStatus] = useState<ArtworkKeyStatus | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [key, setKey] = useState("");
  const [editing, setEditing] = useState(false);
  const [busy, setBusy] = useState(false);
  const [feedback, setFeedback] = useState<Feedback | null>(null);

  useEffect(() => {
    let active = true;
    void api
      .getArtworkPreferences()
      .then((value) => {
        if (active) {
          setSource(value.officialSource);
        }
      })
      .catch((caught: unknown) => {
        if (active) {
          setSourceError(
            errorMessage(caught, "Could not read the artwork source setting."),
          );
        }
      });
    return () => {
      active = false;
    };
  }, [api]);

  useEffect(() => {
    let active = true;
    void api
      .getArtworkKeyStatus()
      .then((value) => {
        if (active) {
          setStatus(value);
          setLoadError(null);
          setEditing(!value.configured);
        }
      })
      .catch((caught: unknown) => {
        if (active) {
          setLoadError(
            errorMessage(caught, "Could not read the artwork key status."),
          );
          setEditing(true);
        }
      });
    return () => {
      active = false;
    };
  }, [api]);

  async function changeSource(next: OfficialArtworkSource) {
    const previous = source;
    setSource(next);
    setSourceError(null);
    setSourceBusy(true);
    try {
      const value = await api.setOfficialArtworkSource(next);
      setSource(value.officialSource);
    } catch (caught) {
      setSource(previous);
      setSourceError(
        errorMessage(caught, "Could not save the artwork source setting."),
      );
    } finally {
      setSourceBusy(false);
    }
  }

  async function saveKey() {
    setFeedback(null);
    setBusy(true);
    try {
      const value = await api.setArtworkKey(key);
      setStatus(value);
      setKey("");
      setEditing(false);
      setFeedback({
        kind: "success",
        text: `${storageCopy[value.storage].saved} Test it before choosing artwork.`,
      });
    } catch (caught) {
      setFeedback({
        kind: "error",
        text: errorMessage(caught, "Could not save the SteamGridDB key."),
      });
    } finally {
      setBusy(false);
    }
  }

  async function testKey() {
    setFeedback(null);
    setBusy(true);
    try {
      await api.testArtworkKey();
      setFeedback({ kind: "success", text: "SteamGridDB accepted the key." });
    } catch (caught) {
      setFeedback({
        kind: "error",
        text: errorMessage(caught, "The SteamGridDB key test failed."),
      });
    } finally {
      setBusy(false);
    }
  }

  async function clearKey() {
    setFeedback(null);
    setBusy(true);
    try {
      const value = await api.clearArtworkKey();
      setStatus(value);
      setKey("");
      setEditing(true);
      setFeedback({ kind: "success", text: "SteamGridDB key cleared." });
    } catch (caught) {
      setFeedback({
        kind: "error",
        text: errorMessage(caught, "Could not clear the SteamGridDB key."),
      });
    } finally {
      setBusy(false);
    }
  }

  const configured = status?.configured === true;
  const storage = status ? storageCopy[status.storage] : storageCopy.session;

  return (
    <div className="space-y-3">
      <div className="rounded-md border border-line bg-surface px-3.5 py-2.5">
        <label htmlFor={sourceId} className="text-xs font-medium text-fg-muted">
          Official artwork source
        </label>
        <div className="mt-1">
          <Select
            id={sourceId}
            value={source}
            onChange={(event) =>
              void changeSource(
                event.currentTarget.value as OfficialArtworkSource,
              )
            }
            disabled={sourceBusy}
          >
            <option value="steam">Steam Store (default)</option>
            <option value="steamgriddb">SteamGridDB</option>
          </Select>
        </div>
        <p className="mt-1.5 text-[11px] leading-relaxed text-fg-faint">
          {source === "steam"
            ? "Uses the local Steam catalog and official Steam Store images. No API key is required."
            : "Uses official-style SteamGridDB artwork. New games may not have an official style."}
        </p>
        {sourceError ? (
          <p role="alert" className="mt-1.5 text-[11px] text-danger">
            {sourceError}
          </p>
        ) : null}
      </div>

      <div className="flex flex-wrap items-center justify-between gap-3 rounded-md border border-line bg-surface px-3.5 py-2.5">
        <div className="min-w-0">
          <p className="text-[13px] text-fg-muted">API key</p>
          <p className="mt-0.5 text-[11px] text-fg-faint">
            {loadError
              ? loadError
              : status === null
                ? "Checking…"
                : configured
                  ? storage.description
                  : "Not configured"}
          </p>
        </div>
        <span className="flex shrink-0 items-center gap-1.5 text-[11px] text-fg-faint">
          <Icon name="shield" className="size-3.5" />
          {loadError ? "Unavailable" : status ? storage.badge : "Checking…"}
        </span>
      </div>

      {configured && status?.storage === "file" ? (
        <p
          role="status"
          className="rounded-md border border-warning/30 bg-warning/5 px-3 py-2 text-xs leading-relaxed text-fg-muted"
        >
          The system keyring is unavailable. The key is stored in an owner-only
          file in DeckLink&apos;s config directory; it is not encrypted at rest.
        </p>
      ) : null}

      {editing ? (
        <div>
          <label
            htmlFor={keyId}
            className="text-xs font-medium text-fg-muted"
          >
            {configured ? "Replace SteamGridDB key" : "SteamGridDB API key"}
          </label>
          <div className="mt-1 flex flex-col gap-2 sm:flex-row">
            <input
              id={keyId}
              type="password"
              value={key}
              onChange={(event) => setKey(event.currentTarget.value)}
              autoComplete="off"
              spellCheck={false}
              placeholder="Paste your API key"
              className="h-10 min-w-0 flex-1 rounded-md border border-line bg-window px-3 text-[13px] text-fg placeholder:text-fg-faint hover:border-line-hover focus:border-accent"
            />
            <Button
              variant="primary"
              onClick={() => void saveKey()}
              disabled={busy || key.trim().length === 0}
            >
              {busy ? "Saving…" : "Save key"}
            </Button>
            {configured ? (
              <Button
                variant="secondary"
                onClick={() => {
                  setEditing(false);
                  setKey("");
                  setFeedback(null);
                }}
                disabled={busy}
              >
                Cancel
              </Button>
            ) : null}
          </div>
          <p className="mt-1.5 text-[11px] leading-relaxed text-fg-faint">
            Create a key in your SteamGridDB profile preferences. DeckLink
            saves it in the system keyring when available, otherwise in an
            owner-only local file. It is never logged or sent anywhere except
            SteamGridDB.
          </p>
        </div>
      ) : (
        <div className="flex flex-wrap items-center gap-2">
          <Button variant="secondary" onClick={() => void testKey()} disabled={busy}>
            {busy ? "Testing…" : "Test key"}
          </Button>
          <Button
            variant="secondary"
            onClick={() => {
              setEditing(true);
              setFeedback(null);
            }}
            disabled={busy}
          >
            Replace key
          </Button>
          <Button
            variant="danger"
            onClick={() => void clearKey()}
            disabled={busy}
          >
            Clear key
          </Button>
        </div>
      )}

      {feedback ? (
        <p
          role={feedback.kind === "error" ? "alert" : "status"}
          className={`rounded-md border px-3 py-2 text-xs ${
            feedback.kind === "error"
              ? "border-danger/30 bg-danger/10 text-fg-muted"
              : "border-success/30 bg-success/10 text-fg-muted"
          }`}
        >
          {feedback.text}
        </p>
      ) : null}
    </div>
  );
}
