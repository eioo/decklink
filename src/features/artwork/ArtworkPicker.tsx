import { useEffect, useId, useRef, useState } from "react";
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

type ArtworkPickerProps = {
  api: DeckLinkApi;
  candidate: Candidate;
  existing: CandidateArtwork | null;
  onSaved: (artwork: CandidateArtwork[]) => void;
  onClose: () => void;
};

const SEARCH_DELAY_MS = 350;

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
  onSaved,
  onClose,
}: ArtworkPickerProps) {
  const headingId = useId();
  const searchRef = useRef<HTMLInputElement>(null);
  const gridDbExisting =
    existing?.provider === undefined || existing.provider === "steamgriddb"
      ? existing
      : null;
  const [keyStatus, setKeyStatus] = useState<ArtworkKeyStatus | null>(null);
  const [keyError, setKeyError] = useState<string | null>(null);
  const [query, setQuery] = useState(
    gridDbExisting?.game.name ?? candidate.title,
  );
  const [searchDirty, setSearchDirty] = useState(gridDbExisting === null);
  const [matches, setMatches] = useState<ArtworkGame[]>([]);
  const [searching, setSearching] = useState(false);
  const [searchError, setSearchError] = useState<string | null>(null);
  const [game, setGame] = useState<ArtworkGame | null>(
    gridDbExisting?.game ?? null,
  );
  const [category, setCategory] = useState<ArtworkCategory>("portrait");
  const [assets, setAssets] = useState<
    Partial<Record<ArtworkCategory, ArtworkAsset[]>>
  >({});
  const [categoryErrors, setCategoryErrors] = useState<
    Partial<Record<ArtworkCategory, string>>
  >({});
  const [categoryRetry, setCategoryRetry] = useState(0);
  const [choices, setChoices] = useState<
    Partial<Record<ArtworkCategory, ArtworkAsset>>
  >(() => choiceMap(gridDbExisting));
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);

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

  useEffect(() => {
    if (keyStatus?.configured !== true || !searchDirty) {
      return;
    }

    const term = query.trim();
    if (term.length < 2) {
      return;
    }

    let active = true;
    const timer = window.setTimeout(() => {
      setSearching(true);
      setSearchError(null);
      void api
        .searchArtworkGames(term)
        .then((values) => {
          if (active) {
            setMatches(values);
          }
        })
        .catch((caught: unknown) => {
          if (active) {
            setMatches([]);
            setSearchError(
              errorMessage(caught, "SteamGridDB search failed."),
            );
          }
        })
        .finally(() => {
          if (active) {
            setSearching(false);
          }
        });
    }, SEARCH_DELAY_MS);

    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [api, keyStatus, query, searchDirty]);

  useEffect(() => {
    if (keyStatus?.configured !== true) {
      return;
    }
    if (!game || assets[category] !== undefined || categoryErrors[category]) {
      return;
    }

    let active = true;
    void api
      .listArtwork(game.id, category)
      .then((values) => {
        if (active) {
          setAssets((previous) => ({ ...previous, [category]: values }));
        }
      })
      .catch((caught: unknown) => {
        if (active) {
          setCategoryErrors((previous) => ({
            ...previous,
            [category]: errorMessage(
              caught,
              "Could not load this artwork category.",
            ),
          }));
        }
      });

    return () => {
      active = false;
    };
  }, [api, keyStatus, game, category, assets, categoryErrors, categoryRetry]);

  function updateQuery(value: string) {
    setQuery(value);
    setSearchDirty(true);
    setSearching(false);
    setSearchError(null);
  }

  function selectMatch(value: ArtworkGame) {
    if (game?.id === value.id) {
      setSearchDirty(false);
      setMatches([]);
      setSearching(false);
      setSearchError(null);
      return;
    }
    setGame(value);
    setSearchDirty(false);
    setMatches([]);
    setSearching(false);
    setSearchError(null);
    setCategory("portrait");
    setAssets({});
    setChoices({});
    setCategoryErrors({});
    setSaveError(null);
  }

  function clearMatch() {
    setGame(null);
    setMatches([]);
    setSearching(false);
    setSearchError(null);
    setAssets({});
    setChoices({});
    setCategoryErrors({});
    setSearchDirty(true);
  }

  function toggleChoice(asset: ArtworkAsset) {
    setSaveError(null);
    setChoices((previous) => {
      const next = { ...previous };
      if (previous[category]?.id === asset.id) {
        delete next[category];
      } else {
        next[category] = asset;
      }
      return next;
    });
  }

  function retryCategory() {
    setCategoryErrors((previous) => {
      const next = { ...previous };
      delete next[category];
      return next;
    });
    setCategoryRetry((value) => value + 1);
  }

  async function saveArtwork() {
    setSaveError(null);
    if (!game) {
      setSaveError("Choose a SteamGridDB match first.");
      return;
    }

    const selected = artworkCategories.flatMap((value) => {
      const asset = choices[value];
      return asset ? [{ category: value, asset }] : [];
    });
    if (selected.length === 0) {
      setSaveError("Choose at least one image, or clear the artwork.");
      return;
    }

    setSaving(true);
    try {
      const artwork = await api.saveCandidateArtwork({
        candidateId: candidate.id,
        provider: "steamgriddb",
        game,
        choices: selected,
      });
      onSaved(artwork);
      onClose();
    } catch (caught) {
      setSaveError(errorMessage(caught, "Could not save the artwork selection."));
    } finally {
      setSaving(false);
    }
  }

  async function clearArtwork() {
    setSaving(true);
    setSaveError(null);
    try {
      const artwork = await api.clearCandidateArtwork(candidate.id);
      onSaved(artwork);
      onClose();
    } catch (caught) {
      setSaveError(errorMessage(caught, "Could not clear the artwork selection."));
    } finally {
      setSaving(false);
    }
  }

  const selectedCount = artworkCategories.filter(
    (value) => choices[value] !== undefined,
  ).length;
  const categoryError = categoryErrors[category] ?? null;
  const categoryLoading =
    game !== null && assets[category] === undefined && categoryError === null;
  const keyReady = keyStatus?.configured === true;

  return (
    <Dialog
      labelledBy={headingId}
      onClose={onClose}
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
            aria-label="Close artwork picker"
            title="Close"
          >
            <Icon name="close" className="size-4" />
          </Button>
        </div>
      }
      footer={
        <div className="shrink-0 border-t border-line-subtle px-5 py-4">
          {saveError ? (
            <ErrorBanner
              variant="inline"
              className="mb-3"
              message={saveError}
            />
          ) : null}
          <div className="flex flex-wrap items-center justify-between gap-3">
            {existing ? (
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
                disabled={saving || !game || selectedCount === 0}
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
        query={query}
        onQueryChange={updateQuery}
        searchDirty={searchDirty}
        searching={searching}
        searchError={searchError}
        matches={matches}
        game={game}
        onSelectMatch={selectMatch}
        onClearMatch={clearMatch}
      />

      {game && keyReady ? (
        <ArtworkGallery
          category={category}
          onCategoryChange={setCategory}
          choices={choices}
          assets={assets}
          loading={categoryLoading}
          error={categoryError}
          onRetry={retryCategory}
          onToggleChoice={toggleChoice}
        />
      ) : null}
    </Dialog>
  );
}
