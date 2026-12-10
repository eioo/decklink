# UI and UX

The implemented visual system lives in [../DESIGN.md](../DESIGN.md). This file
defines the screens, interaction rules and copy commitments. DeckLink should
look like a quiet desktop game library, not a developer configuration panel.
Use graphite surfaces, one Steam-blue accent, the supplied Orbit Refined lockup,
system typography, authored line icons and portrait covers. React + Tailwind; use
accessible native HTML controls or headless primitives instead of building
inaccessible widgets.

## Screens

| Screen | Main content and action | Status |
| --- | --- | --- |
| First run | Choose a games folder or an executable; scan | Implemented |
| Library | Search, filter, cover grid/list, selected count, rescan, add executable, edit candidate | Implemented |
| Settings | Steam target, scan roots, artwork key status, backups, diagnostics | Implemented |
| Game details | Edit name/path/working directory/options; remove a manual selection | Implemented dialog |
| Artwork picker | Match game, category tabs, thumbnail gallery, selected preview | Implemented |
| Import review | New entries, duplicates, live readiness, artwork changes, per-game results | Implemented |
| Results | Per-game outcome, deduplicated warning details, batch summary | Implemented in import review |

Live shortcut, compatibility and artwork writes are enabled only while Steam is
running with its debugging interface available. Every change requires an
explicit confirmation; shortcut and artwork operations read their result back
where Steam exposes it. Saved artwork is applied after the shortcut is created.
Artwork selections are stored in DeckLink's config directory and rendered in the
library. Direct offline writes are not implemented. The SteamGridDB key is saved
in the system keyring when available, with a disclosed owner-only file fallback
when it is not.

## Layout

- Keep the native operating-system title bar. Do not recreate window controls.
- At 1280×800, use a 200px sidebar with the horizontal Orbit Refined lockup,
  Library and Settings. Under 768px, replace it with a compact top bar. The
  Tauri window minimum is 960×600, so the desktop composition is the shipping
  target.
- The main column has a fixed header, a fixed toolbar, an independently
  scrollable content area and a 44px status rail. The rail takes its own row and
  never overlays cards or hides recovery actions.
- Library header: page title, context line, Add folder, Add executable and one
  blue Scan games primary action. Actions wrap instead of shrinking below 40px.
- Library content: one card or row per installation, not per executable. When an
  installation has multiple playable targets, a compact selector below the card
  status (or inline in the row) chooses the executable used for selection and
  import. Helpers appear only with `Show helpers`.
- Toolbar: search, segmented filter (All, New, In Steam, Needs attention),
  Select all new and a grid/list switch.
- Grid: `repeat(auto-fill, minmax(160px, 1fr))` with 16px gaps. Five covers at
  1280px, four at 960px. Covers stay 2:3. List mode uses 56–64px rows with a
  small cover thumbnail and is useful for long names and short windows.
- Cards show only the cover, title and one status line; the cover footer carries
  the platform and Manual label. Full paths, confidence and discovery reasons
  belong in the editor. List rows carry the platform inline with the status.
  The checkbox and edit action are visible at rest, never hover-only. `In Steam`
  is restored from the running client's shortcut list on load and after a rescan,
  so an imported game does not become selectable again after a restart. Known
  statuses are carried across a rescan so rows do not flicker through `New`.
- The cover fallback is a neutral graphite slot with the line-art gamepad mark
  and a platform label. No inner frame, gradients or initials.
- Selected cards get a 1px accent border and an accent checkbox. In Steam and
  Needs review are status states, not separate card designs.
- Settings uses flat sections separated by hairlines and whitespace, not nested
  cards. The editor is a compact, scrollable 720px modal with fields on the left,
  a large portrait artwork preview on the right, a visible focus ring and restored
  focus on close. Windows games also show an installed Proton compatibility
  choice; it is saved with the game and applied when the shortcut is imported.

## States

- Selection survives filter changes and remains legible in the status rail.
  Every visible selected game shows the accent border and checked box.
- Scanning shows folder, file and candidate counts in the status rail and a
  Cancel scan action; no fake percentage. The cached library is visible
  immediately, and startup scanning and catalog opening run in the background.
- The status rail shows the Steam catalog opening, update, download percentage or
  failure with a Retry action. There is no blocking catalog dialog or skip action.
- Empty states say what happened and what to do next. Errors name the problem
  and offer a recovery action. Inline errors never become repeated banners.
- Artwork states are explicit: missing key points to Settings, search shows
  debounced results, each category has loading, empty and retry states, and a
  failed thumbnail falls back to the neutral cover slot. `Use official artwork`
  loads the Steam Store's default set for an exact title match without a key.
  The editor can delete saved artwork, and a library selection can apply official
  artwork in bulk. Selected artwork is saved locally, then applied to the live
  shortcut during import; a failed artwork slot is reported without removing the
  shortcut.
- Import review checks the running Steam client before enabling `Add N games to
  Steam`. Duplicate executables are skipped as already in Steam; duplicate names
  stay visible but are not added. An executable match with saved art offers
  `Update artwork for N games` and never creates a second shortcut. New games are
  created sequentially, then saved artwork is applied with bounded concurrency.
  A determinate progress bar reports finished games out of the batch. Official Steam artwork
  supplies the game's actual icon; DeckLink does not synthesize one from a logo
  or cover. Shortcut success survives an artwork failure, and
  failed shortcuts offer `Retry failed`. Closing after a partial import keeps the
  successful results.
- Unavailable cover art drops to 55% opacity; the platform footer keeps full
  contrast, and the status text and edit action stay visible. Status is always
  a dot plus text, never colour alone.

## Input

- Use at least 40×40px targets for checkbox and edit actions, 40px buttons and
  inputs, and a 44px status rail. No hover-only actions.
- Preserve semantic headings, labels, keyboard tab order and visible focus.
  Dialog keeps its focus trap, Escape handling and focus restoration.
- Support a skip link, reduced motion, accent caret and themed selection and
  scrollbars. Avoid expensive blur and continuous animation.
- Controller navigation remains a proposed enhancement: directional spatial
  focus, A confirm, B back. Prototype Gamepad API input in WebKit on a real Deck
  before depending on it.
- Lazy-load thumbnails and virtualize only when profiling warrants it.

## Copy

Primary actions: `Add folder`, `Scan games`, `Add executable`, `Review import`,
`Add N games to Steam` and `Done`. Use specific recovery copy such as
`Steam import is not available` with instructions to enable debugging, not a
generic failure. Clearly say no artwork key is required to import games. Never
imply DeckLink is an official Valve application.

Live writes are confirmation-gated. Put `Protected writes` and
`Confirmation required` in the Library status rail and one contextual live-import
notice in Settings; do not repeat the warning in the header, sidebar or every
panel.
