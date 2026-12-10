import { useEffect, useId, useReducer, useRef, useState } from "react";
import { Button } from "../../components/Button";
import { Dialog } from "../../components/Dialog";
import { ErrorBanner } from "../../components/ErrorBanner";
import { Icon } from "../../components/Icon";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import type { Candidate } from "../../types/library";
import {
  artworkCategories,
  type ArtworkAsset,
  type ArtworkCategory,
  type ArtworkGame,
  type ArtworkKeyStatus,
  type CandidateArtwork,
} from "../../types/artwork";
import { ArtworkGallery } from "./ArtworkGallery";
import { ArtworkMatchSearch } from "./ArtworkMatchSearch";
import {
  artworkPickerReducer,
  initialArtworkPickerState,
} from "./artworkPickerState";
import { useArtworkCategoryCache } from "./useArtworkCategoryCache";
import { useArtworkSearch } from "./useArtworkSearch";

type ArtworkPickerProps = {
  api: DeckLinkApi;
  candidate: Candidate;
  existing: CandidateArtwork | null;
  allowClear?: boolean;
  onSaved: (artwork: CandidateArtwork[]) => void;
  onClose: () => void;
};


function choiceMap(
  existing: CandidateArtwork | null,
): Partial<Record<ArtworkCategory, ArtworkAsset>> {
  const values: Partial<Record<ArtworkCategory, ArtworkAsset>> = {};
  for (const choice of existing?.choices ?? []) {
    values[choice.category] = choice.asset;
  }
  return values;
}

export function ArtworkPicker({
  api,
  candidate,
  existing,
  allowClear = true,
  onSaved,
  onClose,
}: ArtworkPickerProps) {
  const headingId = useId();
  const searchRef = useRef<HTMLInputElement>(null);
  const gridDbExisting =
    existing?.provider === undefined || existing.provider === "steamgriddb"
      ? existing
      : null;
  const initialQuery = gridDbExisting?.game.name ?? candidate.title;
  const [keyStatus, setKeyStatus] = useState<ArtworkKeyStatus | null>(null);
  const [keyError, setKeyError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [state, dispatch] = useReducer(
    artworkPickerReducer,
    initialArtworkPickerState(
      gridDbExisting?.game ?? null,
      choiceMap(gridDbExisting),
    ),
  );
  const keyReady = keyStatus?.configured === true;
  const search = useArtworkSearch(
    api,
    keyReady,
    initialQuery,
    gridDbExisting === null,
  );
  const categories = useArtworkCategoryCache(
    api,
    state.game?.id ?? null,
    state.category,
    keyReady,
  );

  useEffect(() => {
    if (keyStatus?.configured) {
      searchRef.current?.focus();
    }
  }, [keyStatus]);

  useEffect(() => {
    let active = true;
    void api
      .getArtworkKeyStatus()
      .then((status) => {
        if (active) {
          setKeyStatus(status);
          setKeyError(null);
        }
      })
      .catch((caught: unknown) => {
        if (active) {
          setKeyStatus({ configured: false, storage: "session" });
          setKeyError(
            errorMessage(caught, "Could not read the artwork key status."),
          );
        }
      });
    return () => {
      active = false;
    };
  }, [api]);

  function selectMatch(value: ArtworkGame) {
    dispatch({ type: "select-match", game: value });
    search.selectMatch();
  }

  function clearMatch() {
    dispatch({ type: "clear-match" });
    search.clearMatch();
  }

  function toggleChoice(asset: ArtworkAsset) {
    dispatch({ type: "toggle-choice", category: state.category, asset });
  }

  async function saveArtwork() {
    dispatch({ type: "set-save-error", error: null });
    if (!state.game) {
      dispatch({
        type: "set-save-error",
        error: "Choose a SteamGridDB match first.",
      });
      return;
    }

    const selected = artworkCategories.flatMap((value) => {
      const asset = state.choices[value];
      return asset ? [{ category: value, asset }] : [];
    });
    if (selected.length === 0) {
      dispatch({
        type: "set-save-error",
        error: "Choose at least one image, or clear the artwork.",
      });
      return;
    }

    setSaving(true);
    try {
      const artwork = await api.saveCandidateArtwork({
        candidateId: candidate.id,
        provider: "steamgriddb",
        game: state.game,
        choices: selected,
      });
      onSaved(artwork);
      onClose();
    } catch (caught) {
      dispatch({
        type: "set-save-error",
        error: errorMessage(caught, "Could not save the artwork selection."),
      });
    } finally {
      setSaving(false);
    }
  }

  async function clearArtwork() {
    setSaving(true);
    dispatch({ type: "set-save-error", error: null });
    try {
      const artwork = await api.clearCandidateArtwork(candidate.id);
      onSaved(artwork);
      onClose();
    } catch (caught) {
      dispatch({
        type: "set-save-error",
        error: errorMessage(caught, "Could not clear the artwork selection."),
      });
    } finally {
      setSaving(false);
    }
  }

  const selectedCount = artworkCategories.filter(
    (value) => state.choices[value] !== undefined,
  ).length;
  const categoryError = categories.error;
  const categoryLoading = categories.loading;

  return (
    <Dialog
      labelledBy={headingId}
      onClose={onClose}
      closeDisabled={saving}
      initialFocusRef={searchRef}
      overlayTint="90"
      layer={60}
      className="flex max-w-2xl flex-col overflow-hidden"
      bodyClassName="min-h-0 flex-1 overflow-y-auto px-5 py-5"
      header={
        <div className="flex shrink-0 items-start justify-between gap-4 border-b border-line-subtle px-5 py-4">
          <div className="min-w-0">
            <h2
              id={headingId}
              className="truncate text-lg font-semibold text-fg"
            >
              Choose artwork for {candidate.title}
            </h2>
            <p className="mt-0.5 text-xs text-fg-muted">
              SteamGridDB · Match the game, then choose one image per category.
            </p>
          </div>
          <Button
            variant="ghost"
            iconOnly
            onClick={onClose}
            disabled={saving}
            aria-label="Close artwork picker"
            title="Close"
          >
            <Icon name="close" className="size-4" />
          </Button>
        </div>
      }
      footer={
        <div className="shrink-0 border-t border-line-subtle px-5 py-4">
          {state.saveError ? (
            <ErrorBanner
              variant="inline"
              className="mb-3"
              message={state.saveError}
            />
          ) : null}
          <div className="flex flex-wrap items-center justify-between gap-3">
            {existing && allowClear ? (
              <Button
                variant="danger"
                onClick={() => void clearArtwork()}
                disabled={saving}
              >
                Clear artwork
              </Button>
            ) : (
              <span />
            )}
            <div className="flex items-center gap-2">
              <Button variant="secondary" onClick={onClose} disabled={saving}>
                Cancel
              </Button>
              <Button
                variant="primary"
                onClick={() => void saveArtwork()}
                disabled={saving || !state.game || selectedCount === 0}
              >
                {saving ? "Saving…" : "Save artwork"}
              </Button>
            </div>
          </div>
        </div>
      }
    >
      <ArtworkMatchSearch
        keyStatus={keyStatus}
        keyError={keyError}
        searchRef={searchRef}
        query={search.query}
        onQueryChange={search.updateQuery}
        searchDirty={search.searchDirty}
        searching={search.searching}
        searchError={search.searchError}
        matches={search.matches}
        game={state.game}
        onSelectMatch={selectMatch}
        onClearMatch={clearMatch}
      />

      {state.game && keyReady ? (
        <ArtworkGallery
          category={state.category}
          onCategoryChange={(category) =>
            dispatch({ type: "set-category", category })
          }
          choices={state.choices}
          assets={categories.assets}
          loading={categoryLoading}
          error={categoryError}
          onRetry={categories.retryCategory}
          onToggleChoice={toggleChoice}
        />
      ) : null}
    </Dialog>
  );
}
