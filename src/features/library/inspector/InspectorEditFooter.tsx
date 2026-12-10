import { useEffect, useRef } from "react";
import { Button } from "../../../components/Button";
import { ErrorBanner } from "../../../components/ErrorBanner";

export function InspectorEditFooter({
  formId,
  dirty,
  saving,
  valid,
  error,
  confirmDiscard,
  onReset,
  onKeepEditing,
  onDiscardAndClose,
}: {
  formId: string;
  dirty: boolean;
  saving: boolean;
  valid: boolean;
  error: string | null;
  confirmDiscard: boolean;
  onReset: () => void;
  onKeepEditing: () => void;
  onDiscardAndClose: () => void;
}) {
  const keepEditingRef = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (confirmDiscard) keepEditingRef.current?.focus();
  }, [confirmDiscard]);

  return (
    <div className="shrink-0 space-y-2 border-t border-line-subtle px-4 py-3">
      {error ? <ErrorBanner variant="inline" message={error} /> : null}
      {confirmDiscard ? (
        <p role="status" className="text-xs text-warning">
          Discard unsaved changes and close?
        </p>
      ) : dirty ? (
        <p className="text-xs text-fg-muted">
          {valid
            ? "Changes are saved in DeckLink, not Steam."
            : "Enter a display name to save changes."}
        </p>
      ) : null}
      <div className="flex flex-wrap justify-end gap-2">
        {confirmDiscard ? (
          <>
            <Button ref={keepEditingRef} size="sm" variant="ghost" onClick={onKeepEditing}>
              Keep editing
            </Button>
            <Button size="sm" variant="danger" onClick={onDiscardAndClose}>
              Discard and close
            </Button>
          </>
        ) : (
          <>
            <Button size="sm" variant="ghost" onClick={onReset} disabled={saving}>
              {dirty ? "Discard edits" : "Cancel"}
            </Button>
            <Button
              size="sm"
              variant="primary"
              type="submit"
              form={formId}
              disabled={!dirty || saving || !valid}
            >
              {saving ? "Saving…" : "Save changes"}
            </Button>
          </>
        )}
      </div>
    </div>
  );
}
