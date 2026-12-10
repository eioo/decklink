# UI and UX

The implemented visual system lives in [../DESIGN.md](../DESIGN.md). This file
defines the screens, interaction rules and copy commitments. DeckLink should
look like a quiet desktop game library, not a developer configuration panel.
Use blue-neutral surfaces, one Orbit-blue accent, the Orbit symbol with a
`DeckLink` wordmark, system typography, Lucide icons and portrait covers. React +
Tailwind; use accessible native HTML controls or headless primitives instead of
building inaccessible widgets.

The Orbit redesign makes browsing the default activity. Import, configuration
and diagnosis are contextual: a card opens an inspector, selecting games is an
explicit mode, and scanning/catalog state stays in the status rail. The existing
import review, artwork picker, discovery report and save semantics are reused.

## Screens

| Screen | Main content and action | Status |
| --- | --- | --- |
| First run | Choose a games folder or an executable; scan | Implemented |
| Library | Search, filter, sort, density, cover grid/list, open inspector, explicit selection | Implemented |
| Settings | Steam target, scan roots, artwork key status, backups, diagnostics | Implemented |
| Game inspector | Launch target, compatibility, artwork, properties, detection, manual removal | Implemented |
| Artwork picker | Match game, category tabs, thumbnail gallery, selected preview | Implemented dialog |
| Import review | New entries, duplicates, live readiness, artwork changes, per-game results | Implemented |
| Discovery report | Full target, identity, PICS and evidence decisions for one installation | Implemented inline report |
| Results | Per-game outcome, deduplicated warning details, batch summary | Implemented in import review |

Live shortcut, compatibility and artwork writes are enabled only while Steam is
running and its live client is reachable. Every change requires an
explicit confirmation; shortcut and artwork operations read their result back
where Steam exposes it. Saved artwork is applied after the shortcut is created.
Artwork selections are stored in DeckLink's config directory and rendered in the
library. When Steam is closed, import review uses the existing offline fallback
that writes one backed-up, verified transaction for additions and
existing-shortcut updates, including saved artwork. Direct ad-hoc VDF writes are
not implemented. The SteamGridDB key is saved in the system keyring when
available, with a disclosed owner-only file fallback when it is not.

## Shell and layout

- Use a frameless transparent window with a 12px outer radius. The header is the
  drag region and provides a 40×40 close action at the far right.
- A 56px global header spans the top, rising to 64px at 1536px and wider. It
  carries the 24px Orbit symbol with a 20px `DeckLink` wordmark, a real Steam
  connection indicator with a dot plus label, and the close action. The symbol
  shares the navigation rail's icon axis. It has no secondary label. Do not
  show a live state the backend has not verified.
- A 56px icon navigation rail carries Library and Settings with 44×44 targets,
  accessible names, titles, 24px Lucide icons and visible focus. It uses the
  lighter surface tone. Below 768px it becomes a 48px top navigation bar with
  visible labels.
- The main column has the compact library header, the toolbar, an independently
  scrollable shelf and a 44px status rail. The rail takes its own row and never
  overlays cards or hides recovery actions.
- Library header: the `Library` title, real game count and scan-folder count,
  then `Select games` or `Cancel selection`, `Rescan` and an `Add games` menu
  with `Add folder` and `Add executable`.
- Toolbar: 40px search and the status filters `All games`, `Not imported`, `In
  Steam` and `Needs attention` form one left cluster. Sort (`Name A–Z`, `Name
  Z–A`, `Status`), density (`Compact`, `Normal`, `Large`), the grid/list switch
  and the overflow menu for `Discovery report` and `Show helpers` form the right
  cluster. Scan progress and cancellation stay in the status rail. When the
  clusters wrap to separate lines they keep a 20px vertical gap; controls never
  shrink below 40px.
- The grid uses `repeat(auto-fill, minmax(...))` with 16px column gaps and 20px
  row gaps. Density minima are 144px compact, 196px normal and 220px large.
  Normal density shows five covers at 1280×800 and four at the 960×600 window
  minimum, with the inspector closed.
- At 1100px and wider, the game inspector docks at 328px on the right. Below
  1100px it becomes an overlay drawer on the right with the same width capped by
  the viewport. The library keeps its scroll position while the inspector opens.
- The Tauri window minimum is 960×600. Library content caps at 1500px; Settings
  keeps its centered 768px column.
- View, density and sort preferences are persisted in local storage. This is a
  deliberate deviation: the current frontend settings IPC does not expose a
  preference command, so no backend change is required.
- The only gradient is in the supplied Orbit Refined brand artwork. The fallback
  cover uses flat blue-neutral tone tokens and an inline SVG motif.

## Library

- Render one card or row per installation, not per executable. Multiple
  playable executables from one installation never create duplicate cards. The
  card represents the current launch target; alternatives are chosen in the
  inspector.
- Cards are artwork-first 2:3 covers with a reserved two-line title block and one
  quiet status line. Browsing cards contain no permanent checkbox, pencil,
  platform banner, engine name, Recommended label, score or executable picker.
- Clicking or keyboard-activating a card opens the inspector. It does not select
  the game for import and never writes to Steam.
- Status is always an icon or dot plus text: `Not imported`, `In Steam`, `Needs
  review` or `Executable unavailable`. A longer description may live in the
  title tooltip. In Steam and Needs review are statuses, not separate card
  designs.
- `In Steam` is restored from the running client's shortcut list on load and
  after a rescan, so an imported game does not become selectable again after a
  restart. Known statuses are carried across a rescan so rows do not flicker
  through `Not imported`.
- The fallback cover is a deterministic title-hash choice from six flat, dark
  blue-neutral tones with an inline SVG circle-and-line motif, the game title,
  the controller icon and a small DeckLink mark. It is a neutral placeholder,
  not official artwork. Loading art is a distinct pulsing surface and keeps the
  2:3 slot reserved; missing art and a failed image use the deterministic
  fallback. No gradients, initials, screenshots or network-generated art.
- List mode is a first-class management view: 64px rows with a 36px cover
  thumbnail, title, status, kind and `Manual` where applicable, plus the relative
  path at wide widths. Row activation follows the same rules as cards.
- Search matches the display title and locally available executable/path data.
  Empty results keep a `Clear filters` action. Sort order is stable.

## Inspector

- Opening a card shows the existing game in a 328px right-side inspector
  (300–340px acceptable) with an independent scroll region. The shelf keeps its
  position; closing or Escape returns focus to the originating card.
- Header: `Game details` and a close button. Hero: saved hero, landscape or
  portrait art where available, otherwise the cover-tone ground with the
  controller motif. Then the full title, status and primary action.
- Primary action: `Import to Steam` for a new game, `Update in Steam library`
  for an existing game and `Review in Steam` for a name conflict. For an existing
  game it first saves pending DeckLink edits, then opens the update review
  workflow where the shortcut name and artwork can be updated; it does not
  write to Steam on click. An unavailable executable keeps a disabled
  `Executable unavailable` action with an explanation.
- When a shortcut match exists, a quiet row names the existing shortcut and its
  App ID.
- Launch target: a select when the installation has alternatives, the full
  executable path in monospace, and the note that changing the target updates
  the executable used for import. The choice is saved through the existing
  installation update, not a new backend path.
- Compatibility: Windows executables only. The select lists real installed
  Proton builds and custom tools plus `Steam default`; a previously saved tool
  that is no longer installed stays visible as `Saved (id)` rather than being
  silently replaced. It is saved with the game and applied when the shortcut is
  imported.
- Artwork: portrait preview or neutral slot, source and selected image count,
  `Choose artwork`, `Use official artwork` and `Delete artwork`. Choosing reuses
  the artwork picker. Official artwork reuses the configured source and may open
  the Steam match chooser. Deletion removes only the saved local selection. The
  panel states `Saved locally; not written to Steam.`
- Game properties: display name, executable, working directory and launch
  arguments, with paths in monospace. Edits are drafts until `Save changes` in
  the inspector footer. Saving reuses the existing candidate and installation
  save semantics; do not present unsaved values as applied.
- Detection details are collapsed by default: role and engine, independent
  selection/launch/identity confidence as a dot plus text, discovery reasons,
  evidence, installation identity, PICS validation and launch-option count, and
  excluded helper/ignored executables. `Open detection report` links to the full
  report.
- Manual removal appears only for manual selections. It states `Game files are
  not deleted.` and uses the existing two-step confirmation (`Remove manual
  selection`, then `Confirm removal` or `Keep selection`). It removes only the
  DeckLink selection; it does not remove a Steam shortcut and does not support
  live shortcut removal.
- The artwork picker and Steam match chooser open above the inspector with their
  own focus traps. Do not stack a second editor modal over the inspector.

## Selection mode

- `Select games` enters an explicit mode. Only then do 40px selection targets
  with 28px rounded checkboxes appear directly over card artwork, and card
  activation toggles selection instead of opening the inspector. `Cancel selection` or Escape
  leaves the mode.
- The inspected game and the bulk selection set are separate. Opening the
  inspector does not select a game, and inspecting one game does not implicitly
  mark it for import.
- Only `Not imported` games are selectable. Other states show a disabled
  checkbox with an explanatory title.
- While selection mode is active, a contextual footer appears only for that
  mode: `N games selected`, `Select visible` / `Deselect visible`, `Select
  unimported`, `Clear`, `Cancel`, `Apply official artwork` and `Review import`.
  The status rail stays free of bulk controls.
- `Select visible` acts on the current filtered result. `Select unimported`
  targets every selectable game not already in Steam. The two actions are
  labelled distinctly.
- Selection survives search and filter changes. If selected games are hidden by
  a filter, the footer states `N selected games are hidden by filters` and
  offers `Show all`, which resets filters without discarding selection. A rescan
  prunes IDs that disappeared or stopped being selectable.
- `Apply official artwork` reports applied, ambiguous and failed results. `Review
  import` is disabled with no selection or while saved artwork is loading, and
  opens the existing import review dialog with the current selection.

## Responsive behavior

- **1280×800, primary:** 56px header, 56px rail, five normal-density covers and
  the docked 328px inspector when open.
- **960×600, window minimum:** 56px rail, four covers, and a two-line toolbar
  with search and filters first, then sort and view controls 20px below.
- **768–1099px:** rail remains; the inspector is an overlay drawer; toolbars wrap
  before clipping.
- **Below 768px:** the rail becomes a 48px top navigation bar with visible
  labels; the inspector remains an overlay drawer.
- **Below 640px:** search becomes full width; secondary detail text may collapse;
  controls remain 40px and wrap. No horizontal overflow.

## States

- Scanning shows folder, file and candidate counts in the status rail and a
  `Cancel scan` action; no fake percentage. The cached library is visible
  immediately, and startup scanning and catalog opening run in the background.
- The status rail shows the Steam catalog opening, update, download percentage or
  failure with a `Retry` action. There is no blocking catalog dialog or skip
  action. The library remains usable while the catalog is unavailable.
- Empty states say what happened and what to do next: no approved folder, no
  games found, no search results. Errors name the problem and offer a recovery
  action. Inline errors never become repeated banners.
- Artwork states are explicit: missing key points to Settings, search shows
  debounced results, each category has loading, empty and retry states, and a
  failed thumbnail falls back to the neutral cover. `Use official artwork`
  loads the Steam Store's default set for an exact title match without a key.
  The inspector can delete saved artwork, and a library selection can apply
  official artwork in bulk. Selected artwork is saved locally, then applied to
  the live shortcut during import; a failed artwork slot is reported without
  removing the shortcut.
- Import review checks the running Steam client before enabling `Add N games to
  Steam`. Duplicate executables are skipped from the add set; changed saved
  names, launch details or artwork offer `Update N games in Steam` (or `Update
  artwork for N games`) and never create a second shortcut. Duplicate names
  stay visible but are not added. New games are created sequentially, then
  saved artwork is applied with bounded concurrency. A determinate progress bar
  reports finished games out of the batch. Official Steam artwork supplies the
  game's actual icon; DeckLink does not synthesize one from a logo or cover.
  Shortcut success survives an artwork failure, and failed shortcuts offer
  `Retry failed`. Closing after a partial import keeps the successful results.
  When Steam must be closed first, additions and existing-shortcut updates run
  automatically in one backed-up offline transaction, Steam is reopened, and the
  dialog finishes with `Done` / `Close` even when there was nothing new.
- The header connection indicator distinguishes live, running with offline
  changes available, closed with offline imports available, unsupported and
  unknown. Do not present the offline fallback as a live write.
- Unavailable cover art drops to 55% opacity; the title, status and inspector
  action stay visible. Status is always an icon or dot plus text, never colour
  alone.
- Long and unbroken titles wrap without changing card geometry or hiding the
  status. Reduced motion disables skeleton and progress animation.

## Input

- Use at least 40×40px targets for selection and editing, 44×44px navigation
  targets, 40px buttons and inputs, a 44px status rail and a 64px selection
  footer. No hover-only actions.
- Preserve semantic headings, labels, keyboard tab order and visible focus.
  Support Tab, Enter/Space, Escape and predictable menu arrow keys. Dialogs and
  menus trap focus and restore it; the inspector returns focus to its card.
- Support a skip link, reduced motion, accent caret and themed selection and
  scrollbars. Avoid expensive blur and continuous animation.
- Controller navigation remains a proposed enhancement: directional spatial
  focus, A confirm, B back. Prototype Gamepad API input in WebKit on a real Deck
  before depending on it. Do not describe the current build as controller-first.
- Lazy-load thumbnails and virtualize only when profiling warrants it.

## Copy

Primary actions: `Rescan`, `Add games`, `Import to Steam`, `Update in Steam
library`, `Review import`, `Review update`, `Add N games to Steam`, `Update N
games in Steam` and `Done`. Secondary and contextual
actions: `Select games`, `Cancel selection`, `Add folder`, `Add executable`,
`Select visible`, `Select unimported`, `Apply official artwork`, `Review in
Steam`, `Choose artwork`, `Use official artwork`, `Delete artwork`, `Save
changes` and `Cancel scan`.

Statuses: `Not imported`, `In Steam`, `Needs review`, `Executable unavailable`,
`Steam connected`, `Steam running`, `Steam closed`, `Steam unsupported` and
`Steam status unavailable`.

Use specific recovery copy such as `Steam import or update is not available`
with the close-Steam fallback, not a generic failure. Say `Game files are not deleted.`
during manual removal and `Saved locally; not written to Steam.` in the artwork
section. Clearly say no artwork key is required to import games. Never imply
DeckLink is an official Valve application.

Live writes are confirmation-gated. Put `Protected writes` in the Library status
rail and one contextual live-import notice in Settings; do not repeat the
warning in the header, rail and every panel.

## Reference captures

Current implementation captures from the mock-IPC preview are stored under
[`screenshots/orbit/`](screenshots/orbit/): browse, inspector and selection at
1280×800, 1600×900 and 1920×1080, plus the 960×600 inspector drawer. They are
verification evidence, not design-kit assets.
