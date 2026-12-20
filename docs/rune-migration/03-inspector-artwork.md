# Phase 3 — inspector and artwork

Status: completed. Scope covered the inspector, its disclosure sections, the
artwork picker, Steam match chooser, saved-artwork dialog and bulk
official-artwork pass. The inspector uses the portrait cover hero and identity
editor described in `DESIGN.md`.


## Inspector shell

- [x] Port `GameInspector` as a right-hand overlay drawer:
      - 328px surface ground, single left border, below the 56px header;
      - fixed header, independently scrolling body, optional footer;
      - opens above the shelf with a 45% scrim without changing shelf geometry
        or scroll position;
      - uses `.modal_tx`, `.modal_scope("main-content")`, Escape close and focus
        return to the originating card.
- [x] Port the inspector hero as a 96×144 portrait cover with saved portrait
      art or the deterministic fallback.
- [x] Port title block: full title, status line, platform kind line and editable
      `Display name` field below the hero.
- [x] Port primary action rules:
      - `Import to Steam` for a new game;
      - `Update in Steam library` for an existing shortcut (save pending edits
        first, then open update review);
      - `Review in Steam` for a name conflict;
      - disabled `Executable unavailable`;
      - never write to Steam on click.
- [x] Port existing-shortcut row with shortcut name and App ID.

## Editing and disclosures

- [x] Keep an `InspectorDraft` in `AppState`:
      `title`, `executable`, `working_directory`, `launch_options`,
      `compatibility_tool`, plus dirty/error/saving state.
- [x] Port dirty detection and the three close behaviours:
      - clean close;
      - dirty close asks to discard;
      - official-artwork, delete, match or name-update work in progress blocks
        close.
- [x] Port reset edits, save changes, saved notice and discarded changes.
- [x] Port launch target select only when the installation has alternatives;
      save through `update_installation`.
- [x] Port compatibility select for Windows executables:
      real installed Proton/custom tools plus `Steam default`;
      keep a saved-but-missing tool visible as `Saved (id)`;
      save with the candidate and apply on import.
- [x] Port launch-settings fields: executable, working directory, launch options
      and compatibility. Paths use the system mono stack at 11px; display name
      uses UI type. 40px fields, 11px muted labels.
- [x] Port the `Detection details` disclosure: engine, role, kind, selection,
      identity and launch confidence labels, product, PICS validation and
      launch-option count, reasons, evidence, excluded auxiliary/ignored
      targets, and the installation identity editor for local App ID, SGDB game
      ID and SGDB name saved with `Save changes`. `Validate with PICS` checks the
      drafted App ID and reports status; PICS arguments are never applied. The
      earlier discovery report was removed in favour of this inspector editor.
- [x] Port manual removal:
      only manual selections; `Remove from DeckLink` disclosure with copy
      `Removes this manual selection from DeckLink. Game files are not
      deleted.`; `Remove manual selection`, then inline `Confirm removal` /
      `Keep selection`; calls the existing removal service.
- [x] Port the existing-shortcut row:
      `Existing shortcut: <name> · App ID <id>` from the snapshot's
      `shortcut_matches`.
- [x] Port the primary import action:
      `Import to Steam`, `Review in Steam` or `Update in Steam library`;
      unavailable and dirty states; an `InSteam` dirty draft saves first and then
      opens the import review.
- [x] Port footer: `Discard edits` / `Cancel` and `Save changes` while edits,
      save errors or discard confirmation are active, plus the dirty-close
      `Keep editing` / `Discard and close` prompt.

## Artwork panel

- [x] Port saved-artwork summary: count, provider/source, official artwork button,
      view saved artwork, `Use SteamGridDB` and delete artwork.
- [x] Port the official provider flow:
      - `Use official artwork` uses the configured source;
      - Steam source always opens the match chooser when needed;
      - `View saved artwork` opens the read-only gallery;
      - `Delete artwork` clears only the local selection;
      - selections reload on startup and after every write.
- [x] Port the SteamGridDB picker action and its provider flow.
- [x] Port `CandidateArtworkPanel` and the saved-artwork dialog:
      - full-width hero;
      - proportioned secondary row (portrait, wide, logo, icon);
      - portrait, logo and icon use their own aspect ratios;
      - images fit without cropping; unset slots are labelled;
      - use Rune image cache + `pixels_fit`; no browser layout engine;
      - Escape closes and focus returns to `View saved artwork`.

## Artwork picker

- [x] Port `ArtworkPicker` dialog:
      - 672px maximum, surface ground, 8px radius, 1px border, dialog shadow;
      - fixed footer, scrolling body;
      - 40px search, confirmed-match row with accent tint and `Clear match`;
      - bounded result list of 40px rows; search never auto-selects a match.
- [x] Port the five-category segmented control: 36px, selected category gets
      raised ground and accent text, chosen categories get an accent dot;
      state is exposed through Rune roles and checked/selected state.
- [x] Port the gallery:
      - sunken thumbnail buttons, 1px border, category aspect ratio;
      - chosen image gets accent border and 24px accent check;
      - 11px metadata line with dimensions, style and author;
      - `ImageCache::load_scaled` thumbnails, full image only on demand.
      - the gallery is bounded to the first 24 scored assets per category and
        keeps at most 160 decoded thumbnails.
- [x] Port footer: `Clear artwork` left; `Cancel` and primary `Save artwork`
      right; save disabled until at least one category is chosen.
- [x] Port search focus, Tab trap, Escape closes only the picker, focus returns
      to `Use SteamGridDB`.
- [x] Port `useArtworkSearch` and `useArtworkCategoryCache` behaviour:
      debounce (350ms), stale-result fencing (`Latest` plus a query generation),
      per-category cache, retry and inline errors. `AppSpec::poll` drives the
      debounce through `Tx::wake_after`.

## Steam match chooser

- [x] Port 480px dialog above the inspector:
      - search field, up to five 48px candidate rows with name, reason and App ID;
      - `Also update game name`, checked by default, updates only DeckLink’s
        display name;
      - Cancel/Escape leaves saved artwork unchanged;
      - confirming saves the match and retries official artwork once.
- [x] Port the reduced-motion name-change highlight: a brief accent border
      overlay, suppressed when the system requests reduced motion.
- [x] Choosing another candidate replaces the confirmed Steam match; the
      chooser does not expose a separate clear action.
- [x] Port `applyOfficialArtwork` and `steamConfirmMatch` calls with their error
      copy.

## Bulk official artwork

- [x] Port scope confirmation: selected games when available, otherwise games
      with no saved artwork, then all games; radio options with real counts;
      global options ignore search and filters; no Steam change.
- [x] Port `BulkArtworkDialog`: stays open after scope confirmation, shared
      progress bar, scrollable one-row-per-game list, ordered rows with applying,
      saved, needs-match and failed states as dot + text, portrait preview when
      loaded, and counts in the dialog.
- [x] Port the bulk pass as one sequential worker with per-row results and cover
      refresh. `Review match` opens the game in the inspector and reuses the
      existing Steam match chooser rather than nesting a second picker in the
      batch; the configured official source is not changed.
- [x] Completed and failed results stay in the dialog until it is closed.

## Acceptance

- [x] All inspector fields edit, dirty tracking is correct, save and discard work.
- [x] Compatibility values survive save/reopen; missing saved tools stay visible.
- [x] Detection details and the identity editor save through the installation
      update service and PICS validation is wired to the identity service.
- [x] Manual removal needs a second confirmation and never deletes game files.
- [x] Official Steam artwork, saved-artwork gallery and deletion work through
      the real service paths.
- [ ] SteamGridDB picker flow verified with a real provider key (mock service
      tests pass; live provider key check remains pending).
- [x] Match chooser traps focus, closes with Escape and restores focus to
      `Use official artwork`.
- [x] Bulk pass keeps row order and results until the dialog closes; match recovery moves the game into the inspector.
- [x] Headless scenes cover inspector, inspector identity editor, name
      feedback, shortcut, artwork panel, Steam match, saved artwork, artwork
      picker and bulk artwork running/results. Additional state tests cover
      dirty drafts, conflicts, unavailable executables and discard prompts.
