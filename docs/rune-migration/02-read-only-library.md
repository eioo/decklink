# Phase 2 — read-only library

Status: completed. Scope was the browsing surface ported from the legacy React
library and catalog views before editing, artwork actions and imports landed.


## Shell and navigation

- [x] Port `App.tsx` to a `screen` enum in `AppState`:
      `Library` / `Settings`.
- [x] Port the skip link: first Tab reveals it, Enter moves focus to the main
      content landmark, and focus loss collapses it again.
- [x] Port `AppHeader`:
      - 56px surface band (64px at ≥1536px), 1px bottom hairline;
      - 24px brand symbol, 12px gap, 20px semibold wordmark;
      - Steam connection dot + label + detail, real status only;
      - 40×40 minimize, maximize/restore, close; close uses danger hover;
      - empty area is `.window_drag()`, controls are not;
      - use `Tx::minimize`, `Tx::toggle_maximized`, `Tx::close_window` and
        `Cx::is_maximized`/`Tx::window_maximized`.
- [x] Port `BrandLogo` from the supplied `horizontal-dark.svg`. Rune’s SVG
      decoder can load it through `ImageCache`; if the lockup’s gradients are not
      admitted, embed the symbol as `Icon::svg` and draw the wordmark as text.
      Never recolour or stretch the artwork.
- [x] Port `NavRail`:
      - 56px surface rail, 1px right border;
      - 44×44 targets, 24px icons, selected raised ground + accent icon;
      - Library top, Settings bottom;
      - below 768px a 48px top bar with labels and 40px targets.
      - Responsive state is derived from `cx.window_size().0`, not CSS.
- [x] Port the mobile navigation threshold using the shared width breakpoint.
      The 960×600 minimum target does not enter the compact path.

## Services and startup

- [x] On `on_ready` (after frame 1), start slow work:
      app info, scan roots, library snapshot, Steam status, catalog status.
- [x] Apply startup auto-scan only once when the library and roots have loaded and
      at least one approved root exists.
- [x] Keep the cached library visible immediately. Catalog open/update runs in
      the background and only updates header status.
- [x] Port `useLibrary` state and merges:
      - `mergeKnownInSteam`;
      - live-Shortcut reconciliation and its conservative `canReconcile` rule;
      - `mergeLiveStatus` protection for optimistic statuses;
      - scan-result merge with `libraryFromSnapshot`;
      - scan notices, truncation warning, cancellation message.
- [x] Poll the scan status every 500 ms while running. Cancel stops the flag and
      keeps partial results.
- [x] Port scan-root loading/add/remove/busy/error state.
- [x] Port `useCatalogBootstrap`: status, background refresh, retry, 350 ms
      progress poll, and the rule that a cached catalog never blocks the library.
- [x] Port `useSteamLiveStatus`: 45 s refresh plus refresh on window focus.

## Library header and toolbar

- [x] Port `LibraryHeader`:
      - 27px title, game count, scan-folder count;
      - `Select games` / `Exit selection`, shown when games are selectable or
        selection mode is active;
      - `Rescan` that becomes `Cancel scan` while scanning;
      - header actions for `Apply official artwork` and `Import all` /
        `Import N games` with their documented disabled reasons.
- [x] Port `LibraryHeaderStatus` as a 44px status rail: latest notice, warnings,
      real scan counts, no fake percentage, catalog phases and `Retry catalog`,
      so catalog progress and retry never move the toolbar or shelf.
- [x] Port `LibraryToolbar`:
      - 36px search with 180px minimum and 320px maximum;
      - status filter buttons (`All`, `Not imported`, `In Steam`, `Conflict`);
      - `Missing artwork` and `Needs sync` toggles; `Missing artwork` disabled
        while saved artwork is unavailable;
      - compact Sort and Density buttons, 36×36 grid/list switch, scanning label
        and `N shown`;
      - wrapping clusters with 20px vertical gap; compact controls stay 36px;
        no horizontal scroll.
- [x] Port in-window pop-up menu behaviour for Linux: click-outside scrim,
      Escape, modal focus, checked current value and disabled items.
- [x] Port library view preferences to config storage; apply view/density/sort
      immediately and persist atomically.

## Shelf, cards and rows

- [x] Port library groups and filters to pure Rust functions with unit tests:
      - grouping by installation/launch target;
      - auxiliary/ignored visibility;
      - search across title, executable, working directory, root;
      - status, artwork and auxiliary filters;
      - sorting by title and status.
- [x] Use the virtual grid with the documented minimum widths. Minimum widths: 144 / 196 / 220. Gaps: 16px horizontal,
      20px vertical.
- [x] Confirm five covers at 1280×800 and four at 960×600 with the inspector
      closed.
- [x] Port the card:
      - 2:3 cover, 8px radius, single 1px `lineSubtle` border;
      - selected 2px accent outline; 3px inset focus ring on the cover;
      - two-line title cap, 14px semibold, `.max_lines(2)` and
        `.wrap_anywhere()`;
      - one 11px status line with dot plus text, plus `Needs sync` beside
        `In Steam` when saved fields differ;
      - whole card is one full-width button with the documented accessible name;
      - unavailable cover at 55% opacity.
- [x] Port `GameCover`:
      - saved portrait preferred; optional other artwork where allowed;
      - `SurfaceFit::Fill` for portrait, `Fit` for non-portrait;
      - deterministic fallback tone from the title hash with vertical gradient;
      - centered gamepad icon, title capped at three lines and `DECKLINK` mark;
      - no initials or generated imagery; skeleton cards reserve cover slots
        while loading.
- [x] Port list mode: 64px rows on a 68px pitch, 36×48px thumbnail, title and
      platform kind line, status badges on the right and a 28px checkbox in
      selection mode.
- [x] Port skeleton, empty states and error banners:
      - static raised skeleton grid while loading with no cached library;
      - no roots / no games / no matches states with the documented actions;
      - library, scan and roots error banners with `Try again`.
- [x] Virtualize the shelf with the Rune virtual grid/rows once the card/list builders are
      stable. Row content must be built inside the row closure; use `memo` with
      explicit versions for rarely changing rows.

## Selection mode

- [x] Port library selection:
      - only `Not imported` games are selectable;
      - selection survives filtering; hidden selected count is tracked;
      - select/deselect shown, clear all;
      - exiting selection mode clears selection and restores button focus;
      - Escape exits selection mode unless a dialog consumed it.
- [x] Port selection controls: 28px checkbox inset at the card’s top-left with
      no backing plate; only `Not imported` games toggle selection, while other
      cards show a muted inert checkbox and keep opening the inspector.
- [x] Port the selection footer: at least 64px, surface ground, top hairline,
      count with tabular numerals and live region, select/deselect shown,
      deselect all, hidden-by-filters warning with `Show all`.

## Acceptance

- [x] Library loads from a cached snapshot and from a real scan.
- [x] Startup scan starts once and reports progress/cancellation correctly.
- [x] Search, status filter, missing-artwork filter, sort, density and view all
      work and persist across launches.
- [x] Grid shows five covers at 1280×800 and four at 960×600, list mode keeps
      64px rows.
- [x] Selection mode has no permanent checkboxes; exiting restores focus.
- [x] Header status never changes shelf position.
- [x] Covers show real artwork or the deterministic fallback, with no broken
      image boxes while loading.
- [x] Headless scenes cover loading, cached library, scanning, empty roots,
      empty results, selection with hidden games, scan error and library error.
