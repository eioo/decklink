# Orbit library redesign — implementation plan

Working checklist for the redesign described in `decklink-design-kit/`.
The design kit is a reference only: it is not imported by the application and its
demo artwork, counts, statuses and handlers must not reach production.

## Features to preserve — current location → new location

| Existing feature | Current UI | New UI |
| --- | --- | --- |
| Brand, Library / Settings navigation | 200px sidebar + mobile top bar | 56px app header + 56px icon rail |
| Steam connection / live write state | Import review + status rail | Header connection status, inspector, import review |
| Game count, scan folders, scan time | Library header context line | Compact library header count; scan details in Discovery report |
| Add folder / Add executable | Two header buttons | `Add games` dropdown with both actions |
| Scan / cancel scan / progress | Header + status rail | Header rescan action; progress and cancel in status rail |
| Search, filters, helpers | Toolbar | Toolbar; helpers move to overflow menu |
| Grid/list view | Toolbar segmented control | Toolbar view switch, persisted |
| Density | Not implemented | Toolbar density selector, persisted |
| Discovery report / PICS / identity edits | Toolbar toggle + inline report | Overflow menu; inspector advanced section links to the full report |
| Card art, title, status | Cover + platform footer + engine/recommended | Artwork-first card with quiet status and fallback cover |
| Launch target selection | Dropdown on every card/row | Inspector launch-target section |
| Edit candidate fields | Modal editor | Inspector properties section |
| Compatibility tool selection | Modal editor | Inspector compatibility selector, saved with Save changes |
| Artwork choose / official / delete | Modal editor | Inspector artwork section |
| Remove manual selection | Modal footer, two-step confirmation | Inspector removal section, two-step confirmation, files untouched |
| Selection / Select all new | Always-visible checkbox + status rail | Explicit selection mode, visible/unimported selection, contextual footer |
| Review import | Status rail | Selection footer / inspector primary action |
| Bulk apply official artwork | Status rail | Selection footer |
| Import results / partial failure | Import review dialog | Unchanged Import review dialog, opened from new surfaces |
| Status rail / catalog progress | Persistent footer with selection | Compact 44px status rail without selection clutter |
| Empty / error / scan states | Inline in library | Preserved in the new shell |
| Settings | Sidebar screen | Unchanged screen, new shell |

## Implementation checklist

### 0. Audit and baseline

- [x] Read design kit README, design spec, interactions and implementation guide.
- [x] Audit existing library components, state, IPC commands and persistence.
- [x] Map every existing feature to its new location (table above).
- [x] Review the design-kit baseline screenshots and audit the existing UI. The
  pre-redesign UI was not retained as a separate screenshot set; the design-kit
  concept images are the visual baseline.

### 1. Design system and shell

- [x] Update Tailwind tokens to the Orbit dark blue-neutral palette.
- [x] Add deterministic fallback-cover tokens.
- [x] Build 56px header with Orbit logo and real Steam connection status.
- [x] Replace the 200px sidebar with a 56px navigation rail, accessible names and focus.
- [x] Frameless window: draggable header, close action, transparent 12px window radius.
- [x] Verify skip link, keyboard focus and reduced motion.

### 2. Library header, toolbar and cards

- [x] Compact library header: title, game count, Select games, Rescan, Add games; overflow lives in the toolbar.
- [x] Add accessible dropdown menu primitive.
- [x] Add folder / executable actions through the Add games menu.
- [x] Toolbar: search, status filters, sort, density, grid/list, overflow.
- [x] Persist view, density and sort preferences locally.
- [x] Responsive toolbar wrapping without horizontal scrolling.
- [x] Artwork-first 2:3 cards with uniform two-line title block.
- [x] Remove permanent checkbox, pencil, platform banner, engine, Recommended label and executable picker.
- [x] Card activation opens the inspector; selection is explicit.
- [x] Quiet status line; platform icon optional; meaningful warning states.
- [x] List view with aligned columns and the same actions.

### 3. Inspector

- [x] 328px right-side inspector with independent scroll.
- [x] Responsive overlay drawer below the content-width breakpoint.
- [x] Hero/header art with cover fallback, title, status, primary action.
- [x] Add to Steam for new games; Manage shortcut for existing games.
- [x] Current launch target and alternatives, saved through existing installation update.
- [x] Compatibility tool selector using real installed tools and saved semantics.
- [x] Artwork section: choose, official, delete, saved-locally notice.
- [x] Game properties: name, executable, working directory, launch arguments.
- [x] Advanced detection: engine, identity/selection/launch confidence, PICS, evidence, excluded targets.
- [x] Clear removal section for manual selections; confirmation; never delete game files.
- [x] Close / Escape restores focus to the originating card; scroll position preserved.

### 4. Selection mode

- [x] Explicit mode; checkboxes only while active.
- [x] Separate active inspector ID from bulk selection set.
- [x] Stable candidate IDs; prune disappeared candidates.
- [x] Select visible, select unimported, clear, cancel.
- [x] Contextual footer visible only in selection mode.
- [x] Hidden-by-filter selection count, reset filters without silently losing selection.
- [x] Review import reuses existing preview/confirmation/partial-failure flow.
- [x] Bulk artwork action retained.

### 5. Fallback, states and accessibility

- [x] Deterministic title-based CSS/SVG fallback cover.
- [x] Distinguish loading art from missing art; reserve aspect ratio.
- [x] Handle long Unicode and unbroken titles.
- [x] Lazy-load covers and use cached thumbnail URLs in the grid/list.
- [x] Empty library, no results, scanning, error, unavailable, conflict states.
- [x] 44px touch targets, visible focus, semantic labels, no hover-only controls.
- [x] Keyboard: Tab/Enter/Space/Escape, predictable menu and inspector focus.
- [x] Verify at 1280×800, 1600×900 and 1920×1080.

### 6. Tests, verification and documentation

- [x] Update component and interaction tests for the new UI.
- [x] Add tests for selection across filters, fallback covers and inspector editing.
- [x] Run `bun run typecheck`, `bun run lint`, `bun run test`, `bun run build`.
- [x] Rust checks were not required: no backend files changed.
- [x] Capture browse, inspector and selection screenshots at all three sizes
  under `docs/screenshots/orbit/`, plus the 960×600 inspector drawer.
- [ ] Check WebKitGTK / real Deck where available; record limitations.
  WebKitGTK 2.52.6 is installed, but this environment has no automated WebKit
  driver or physical Steam Deck. Chromium at the target viewports was checked.
- [x] Measure startup/scrolling/idle memory if the local environment permits.
- [x] Update `docs/UI_UX.md`, `DESIGN.md` and this checklist.

## Final verification

- `bun run typecheck`, `bun run lint`, `bun run test` and `bun run build`
  pass. The test suite has 30 files and 149 tests.
- Layout verification at 960×600, 1280×800, 1600×900 and 1920×1080:
  normal density renders 4, 5, 6 and 6 covers respectively with the
  inspector closed. The inspector is docked at 1280px and wider and is
  an overlay drawer at 960×600.
- Chromium preview measurements at 1280×800: 364 DOM nodes, 14MB used JS
  heap, 132ms load event, and 16.0ms average / 16.8ms maximum frame time
  while scrolling the shelf. These are preview numbers, not a WebKitGTK
  or Steam Deck profile.
- Screenshots: `browse-{1280,1600,1920}.png`,
  `inspector-{1280,1600,1920}.png`, `selection-{1280,1600,1920}.png`
  and `inspector-960-drawer.png`.
- Limitations: no automated WebKitGTK run and no physical Deck check. The
  app uses its own frameless window shell and has no gamepad navigation.

## Deliberate deviations / decisions

- No design-kit sample artwork, game count, status or handler is used.
- The kit's decorative gradients are limited to the supplied brand lockup. The
  fallback cover uses deterministic flat tonal surfaces and an inline SVG motif
  to stay inside the project's no-extra-gradients contract.
- View preferences use a small local-storage module because the current IPC
  contract has no settings command; no backend change is required.
- Existing import, review, artwork and installation-update semantics are reused
  rather than duplicated.
- Normal density uses a 196px minimum, tuned during layout verification so
  the grid shows five covers at 1280 and four at 960 with the inspector
  closed. Compact remains 144px and large 220px.
