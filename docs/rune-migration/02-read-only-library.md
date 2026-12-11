# Phase 2 — read-only library

Scope: the browsing surface from `src/features/library/` and
`src/features/catalog/`, without editing, artwork actions or imports yet.

## Shell and navigation

- [ ] Port `App.tsx` to a `screen` enum in `AppState`:
      `Library` / `Settings`.
- [ ] Port the skip link. In Rune, a focus-visible first element can move focus
      to the main content key; keep it keyboard reachable.
- [ ] Port `AppHeader`:
      - 56px surface band (64px at ≥1536px), 1px bottom hairline;
      - 24px brand symbol, 12px gap, 20px semibold wordmark;
      - Steam connection dot + label + detail, real status only;
      - 40×40 minimize, maximize/restore, close; close uses danger hover;
      - empty area is `.window_drag()`, controls are not;
      - use `Tx::minimize`, `Tx::toggle_maximized`, `Tx::close_window` and
        `Cx::is_maximized`/`Tx::window_maximized`.
- [ ] Port `BrandLogo` from the supplied `horizontal-dark.svg`. Rune’s SVG
      decoder can load it through `ImageCache`; if the lockup’s gradients are not
      admitted, embed the symbol as `Icon::svg` and draw the wordmark as text.
      Never recolour or stretch the artwork.
- [ ] Port `NavRail`:
      - 56px surface rail, 1px right border;
      - 44×44 targets, 24px icons, selected raised ground + accent icon;
      - Library top, Settings bottom;
      - below 768px a 48px top bar with labels and 40px targets.
      - Responsive state is derived from `cx.window_size().0`, not CSS.
- [ ] Port the mobile navigation threshold using a small `Layout` helper so all
      screens share the same breakpoints.

## Services and startup

- [ ] On `on_ready` (after frame 1), start slow work:
      app info, scan roots, library snapshot, Steam status, catalog status.
- [ ] Apply startup auto-scan only once when the library and roots have loaded and
      at least one approved root exists.
- [ ] Keep the cached library visible immediately. Catalog open/update runs in
      the background and only updates header status.
- [ ] Port `useLibrary` state and merges:
      - `mergeKnownInSteam`;
      - live-Shortcut reconciliation and its conservative `canReconcile` rule;
      - `mergeLiveStatus` protection for optimistic statuses;
      - scan-result merge with `libraryFromSnapshot`;
      - scan notices, truncation warning, cancellation message.
- [ ] Poll `get_scan_status` every 500 ms while running. Cancel stops the flag and
      keeps partial results.
- [ ] Port `useScanRoots` loading/add/remove/busy/error state.
- [x] Port `useCatalogBootstrap`: status, background refresh, retry, 350 ms
      progress poll, and the rule that a cached catalog never blocks the library.
- [ ] Port `useSteamLiveStatus`: 45 s refresh plus refresh on window focus.

## Library header and toolbar

- [ ] Port `LibraryHeader`:
      - 27px title, game count, scan-folder count;
      - `Select games` / `Exit selection`, disabled when no selectable games;
      - icon-only `Rescan` that becomes `Cancel scan`, with correct disabled and
        cancelling states;
      - `Apply official artwork`, `Review import` with the documented disabled
        reasons;
      - reserve one status line so scan/catalog changes never move the shelf.
- [x] Port `LibraryHeaderStatus`: latest notice, warnings, real scan counts, no
      fake percentage, catalog phases, `Retry catalog`, and a reserved 36px status
      row so catalog progress and retry never move the toolbar or shelf.
- [ ] Port `LibraryToolbar`:
      - 40px search, 320px maximum on wide windows, full width below 640px;
      - status select (`All games`, `Not imported`, `In Steam`,
        `Steam name conflict`);
      - `Missing artwork` toggle; disabled while saved artwork is unavailable;
      - sort, density, grid/list segments, overflow menu;
      - `N shown`;
      - wrapping clusters with 20px vertical gap; controls never shrink below
        40px; no horizontal scroll.
- [ ] Port `DropdownMenu` behaviour on rune-kit `Menu`: click outside, Escape,
      arrow navigation, Tab close, focus restore, disabled items, details.
- [ ] Port `LibraryViewPreferences` to config storage; apply view/density/sort
      immediately and persist atomically.

## Shelf, cards and rows

- [ ] Port `libraryGroups` and `libraryFilters` to pure Rust functions with unit
      tests:
      - grouping by installation/launch target;
      - auxiliary/ignored visibility;
      - search across title, executable, working directory, root;
      - status, artwork and auxiliary filters;
      - sorting by title and status.
- [ ] Use `.auto_fill_columns(min_width)` for the grid rather than computing
      columns manually. Minimum widths: 144 / 196 / 220. Gaps: 16px horizontal,
      20px vertical.
- [ ] Confirm five covers at 1280×800 and four at 960×600 with the inspector
      closed.
- [ ] Port the card:
      - 2:3 cover, 8px radius, single 1px border;
      - hover border, active/selected 2px accent outline at 2px offset;
      - reserved two-line title block, 14px semibold, `.max_lines(2)` and
        `.wrap_anywhere()`;
      - one 11px status line with dot/check/warning plus text;
      - whole card is one full-width button with the documented accessible name;
      - unavailable cover at 55% opacity.
- [ ] Port `GameCover`:
      - saved portrait preferred; optional other artwork where allowed;
      - `SurfaceFit::Fill` for portrait, `Fit` for non-portrait;
      - deterministic fallback tone from the title hash;
      - inline circle/line motif via `Shape`/`canvas`, 32px controller icon,
        title up to four lines, `DECKLINK` mark;
      - loading pulsing disc distinct from missing art; reduced-motion aware;
      - no initials, gradients or generated imagery.
- [ ] Port list mode: 64px rows, 36px thumbnail, title/status/kind/manual and the
      relative path at wide widths; selected/active tints and outline.
- [ ] Port skeleton, empty states and error banners:
      - skeleton grid while loading with no cached library;
      - scanning-with-no-candidates state;
      - no roots / no games / no matches states with the documented actions;
      - library, scan, roots, artwork and target error banners with retry.
- [ ] Virtualize the shelf with `virtual_rows` once the card/list builders are
      stable. Row content must be built inside the row closure; use `memo` with
      explicit versions for rarely changing rows.

## Selection mode

- [ ] Port `useLibrarySelection`:
      - only `Not imported` games are selectable;
      - selection survives filtering; hidden selected count is tracked;
      - select/deselect shown, clear all;
      - exiting selection mode clears selection and restores button focus;
      - Escape exits selection mode unless a dialog consumed it.
- [ ] Port `CandidateSelect`: 28px checkbox at the card’s top-left, 40×40 hit
      target, no backing plate, disabled with explanatory title for non-selectable
      games.
- [ ] Port `SelectionFooter`: at least 64px, surface ground, top hairline,
      count with tabular numerals and live region, select/deselect shown,
      deselect all, hidden-by-filters warning with `Show all`.

## Acceptance

- [ ] Library loads from a cached snapshot and from a real scan.
- [ ] Startup scan starts once and reports progress/cancellation correctly.
- [ ] Search, status filter, missing-artwork filter, sort, density and view all
      work and persist across launches.
- [ ] Grid shows five covers at 1280×800 and four at 960×600, list mode keeps
      64px rows.
- [ ] Selection mode has no permanent checkboxes; exiting restores focus.
- [ ] Header status never changes shelf position.
- [ ] Covers show real artwork or the deterministic fallback, with no broken
      image boxes while loading.
- [ ] Headless scenes cover: loading, cached library, scanning, empty roots,
      empty results, no matches, selection with hidden games, scan error,
      library error.
