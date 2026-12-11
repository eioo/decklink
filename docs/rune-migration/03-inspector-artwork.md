# Phase 3 — inspector and artwork

Scope: `GameInspector`, its disclosure sections, the artwork picker, Steam match
chooser, saved-artwork dialog and the bulk official-artwork pass.

## Inspector shell

- [ ] Port `GameInspector` as a right-hand overlay drawer:
      - 328px surface ground, single left border, below the 56px header;
      - fixed header, independently scrolling body, fixed footer;
      - opens without changing shelf geometry or scroll position;
      - below 1100px it is an overlay with the documented shadow;
      - use `rune-kit::Dialog` or `.modal_tx` with `placement(right)` semantics,
        `.on_escape`, focus trap and focus return to the originating card.
- [ ] Port `InspectorHero`: 112px hero from saved hero/landscape/portrait art,
      fallback cover-tone ground with controller motif.
- [ ] Port title block: full title, editable `Display name`, current status line.
- [ ] Port primary action rules:
      - `Import to Steam` for a new game;
      - `Update in Steam library` for an existing shortcut (save pending edits
        first, then open update review);
      - `Review in Steam` for a name conflict;
      - disabled `Executable unavailable`;
      - never write to Steam on click.
- [ ] Port existing-shortcut row with shortcut name and App ID.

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
- [x] Port detection disclosure:
      role/engine, independent selection/launch/identity confidence as dot +
      text, discovery reasons, evidence, App ID source, SGDB identity, PICS
      validation, launch-option count and excluded helper/ignored paths.
      `Open detection report` closes the inspector and opens the report at top.
- [x] Port the discovery report section above the shelf, opened from
      the toolbar shield or detection link: installation and target rows,
      confidence dots, identity summary, evidence and debug JSON disclosure,
      close focus return and Escape close.
- [x] Port installation decisions in the report: title, local App ID, SGDB
      identity, preferred/alternative/ignore targets, `Save decisions` and
      `Validate with PICS`. The PICS request path is wired to the existing
      identity service; network verification remains a hardware check.
- [x] Port manual removal:
      only manual selections; `Remove from DeckLink`, copy `Game files are not
      deleted.`; inline `Confirm removal` / `Keep selection`; then call the
      existing removal service.
- [x] Port the existing-shortcut row:
      `Existing shortcut: <name> · App ID <id>` from the snapshot's
      `shortcut_matches`.
- [x] Port the primary import action:
      `Import to Steam`, `Review in Steam` or `Update in Steam library`;
      unavailable and dirty states; an `InSteam` dirty draft saves first and then
      opens the import review.
- [ ] Port footer: `Close` and `Save changes`, only while edits are pending.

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
      - use `ImageCache` + `pixels_fit`; no browser `object-fit`;
      - Escape closes and focus returns to `View saved artwork`.

## Artwork picker

- [x] Port `ArtworkPicker` dialog:
      - 672px maximum, raised ground, 8px radius, 1px border, dialog shadow;
      - fixed footer, scrolling body;
      - 40px search, confirmed-match row with accent tint and `Clear match`;
      - bounded result list of 40px rows; search never auto-selects a match.
- [x] Port the five-category segmented control: 36px, selected category gets an
      accent dot; `aria-pressed` equivalent via `.role`/`.checked`/`.selected`.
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
- [ ] Wire `steamClearMatch` where a user clears a confirmed match.
- [x] Port `applyOfficialArtwork` and `steamConfirmMatch` calls with their error
      copy.

## Bulk official artwork

- [ ] Port scope confirmation:
      - selected games when available, otherwise games with no saved artwork,
        otherwise all games;
      - radio options with real counts;
      - global options ignore search and filters;
      - no Steam change.
- [ ] Port `BulkArtworkDialog`:
      - dialog stays open after scope confirmation;
      - shared progress bar; scrollable one-row-per-game list;
      - ordered rows with waiting/fetching/saved/needs-match/failed states as
        icon + text;
      - compact saved-artwork preview, preferring portrait;
      - per-row `Steam official` and `SteamGridDB` actions reuse the picker and
        match chooser without changing the default provider;
      - closing either picker keeps batch results;
      - counts stay in the dialog.
- [ ] Port `useBulkOfficialArtwork` state machine. Use `rune::machine` if the
      retries/needs-match transitions become branch-heavy.

## Acceptance

- [x] All inspector fields edit, dirty tracking is correct, save and discard work.
- [x] Compatibility values survive save/reopen; missing saved tools stay visible.
- [x] Detection details and report link open the report at top; decisions save\n      through `update_installation` and PICS validation is wired to the\n      identity service.
- [x] Manual removal needs a second confirmation and never deletes game files.
- [x] Official Steam artwork, saved-artwork gallery and deletion work through
      the real service paths.
- [ ] SteamGridDB picker flow works with a real provider key.
- [x] Match chooser traps focus, closes with Escape and restores focus to
      `Use official artwork`.
- [ ] Bulk pass keeps row order and results after a nested picker closes.
- [ ] Headless scenes cover: new game, existing shortcut, conflict, unavailable
      executable, dirty draft, discard prompt, official match needed, picker with
      each category, saved-artwork dialog, bulk running/partial/failed.
