---
name: DeckLink
description: A quiet graphite desktop library companion for local games and Steam.
colors:
  window: "#1B1E23"
  surface: "#23272E"
  raised: "#2C323B"
  sunken: "#171A1F"
  line: "#3B424C"
  lineSubtle: "#2E343D"
  lineHover: "#4B535F"
  fg: "#EFF0F1"
  fgMuted: "#9BA6B3"
  fgFaint: "#8A94A1"
  accent: "#3DAEE9"
  accentHover: "#5CC0F2"
  accentPressed: "#2A96CE"
  accentInk: "#0B1116"
  success: "#65C18C"
  warning: "#E5B567"
  danger: "#E07979"
  focus: "#66C6F5"
typography:
  pageTitle:
    fontFamily: 'system-ui, "Noto Sans", "Cantarell", "Segoe UI", sans-serif'
    fontSize: "20px"
    fontWeight: 600
    lineHeight: 1.4
    letterSpacing: "-0.025em"
  sectionTitle:
    fontFamily: 'system-ui, "Noto Sans", "Cantarell", "Segoe UI", sans-serif'
    fontSize: "16px"
    fontWeight: 600
    lineHeight: 1.5
  dialogTitle:
    fontFamily: 'system-ui, "Noto Sans", "Cantarell", "Segoe UI", sans-serif'
    fontSize: "18px"
    fontWeight: 600
    lineHeight: 1.556
  cardTitle:
    fontFamily: 'system-ui, "Noto Sans", "Cantarell", "Segoe UI", sans-serif'
    fontSize: "13px"
    fontWeight: 600
    lineHeight: 1.3
  body:
    fontFamily: 'system-ui, "Noto Sans", "Cantarell", "Segoe UI", sans-serif'
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.5
  compact:
    fontFamily: 'system-ui, "Noto Sans", "Cantarell", "Segoe UI", sans-serif'
    fontSize: "14px"
    fontWeight: 400
    lineHeight: 1.625
  metadata:
    fontFamily: 'system-ui, "Noto Sans", "Cantarell", "Segoe UI", sans-serif'
    fontSize: "11px"
    fontWeight: 400
    lineHeight: 1.4
  label:
    fontFamily: 'system-ui, "Noto Sans", "Cantarell", "Segoe UI", sans-serif'
    fontSize: "12px"
    fontWeight: 500
    lineHeight: 1.4
rounded:
  sm: "4px"
  md: "6px"
  lg: "8px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "20px"
  xxl: "24px"
components:
  button-primary:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.accentInk}"
    rounded: "{rounded.md}"
    padding: "0 16px"
    height: "40px"
  button-primary-hover:
    backgroundColor: "{colors.accentHover}"
    textColor: "{colors.accentInk}"
  button-primary-active:
    backgroundColor: "{colors.accentPressed}"
    textColor: "{colors.accentInk}"
  button-secondary:
    backgroundColor: "transparent"
    textColor: "{colors.fgMuted}"
    rounded: "{rounded.md}"
    padding: "0 16px"
    height: "40px"
  button-ghost:
    backgroundColor: "transparent"
    textColor: "{colors.fgMuted}"
    rounded: "{rounded.md}"
    padding: "0 16px"
    height: "40px"
  button-danger:
    backgroundColor: "transparent"
    textColor: "{colors.danger}"
    rounded: "{rounded.md}"
    padding: "0 16px"
    height: "40px"
  input:
    backgroundColor: "{colors.window}"
    textColor: "{colors.fg}"
    rounded: "{rounded.md}"
    padding: "0 12px"
    height: "40px"
  input-search:
    backgroundColor: "{colors.sunken}"
    textColor: "{colors.fg}"
    rounded: "{rounded.md}"
    padding: "0 12px 0 32px"
    height: "40px"
  nav-item:
    backgroundColor: "{colors.raised}"
    textColor: "{colors.fg}"
    rounded: "{rounded.md}"
    padding: "0 10px"
    height: "40px"
  card:
    backgroundColor: "transparent"
    textColor: "{colors.fg}"
    rounded: "{rounded.md}"
  cover-slot:
    backgroundColor: "{colors.sunken}"
    textColor: "{colors.fgFaint}"
    rounded: "{rounded.md}"
  status-rail:
    backgroundColor: "{colors.sunken}"
    textColor: "{colors.fgFaint}"
    height: "44px"
  checkbox:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.accentInk}"
    rounded: "{rounded.sm}"
    size: "18px"
  filter-segment:
    backgroundColor: "{colors.raised}"
    textColor: "{colors.accent}"
    rounded: "{rounded.sm}"
    height: "36px"
  dialog:
    backgroundColor: "{colors.raised}"
    textColor: "{colors.fg}"
    rounded: "{rounded.lg}"
---

# Design System: DeckLink

## Overview

**Creative North Star: "Graphite Deck"**

DeckLink is a quiet desktop library companion that sits beside KDE Plasma and
SteamOS. The game library is the interface; DeckLink is the frame around it. The
visual world is cool graphite, one Steam-like blue, the supplied Orbit Refined
lockup, system typography and portrait game art. It should feel like a native
utility that belongs on a Steam Deck desktop, not a web dashboard wearing dark
colours.

The system is built on restraint. Surfaces are flat, separators are hairlines,
and a single accent does the work of action, selection and focus. Game covers and
the brand lockup are the only saturated, image-led surfaces; the chrome stays
neutral so the library carries the identity. Depth comes from tonal layering,
not shadows. Every state is named with text, not colour alone.

The shell is a full-height flex layout with a 200px sidebar, a precise header and
toolbar, an independently scrolling library shelf and a persistent 44px status
rail. The primary composition is 1280×800; the Tauri window minimum is 960×600.
Settings are flat sections separated by whitespace and hairlines. The game
editor is a compact modal. Shortcut, compatibility and artwork writes go through
a running Steam client after explicit confirmation: safety, scan state and
selection live in one rail, and Settings carries one contextual notice.

The token source of truth is the Tailwind `@theme` block in `src/styles.css`.
This document is the usage contract; it does not introduce a second palette.

### Design Influences

- **KDE Breeze:** the native operating-system title bar, system fonts with Noto
  Sans and Cantarell, flat panels separated by 1px lines, compact desktop
  density, 40px controls, quiet selection tint and modest corner radii. DeckLink
  follows Breeze's restraint, not its full colour scheme.
- **SteamOS and the Steam library:** Steam signal blue, 1280×800 Deck Desktop
  Mode, portrait capsule-style covers, a shelf of games rather than a dashboard
  of cards, and the language `In Steam` for existing shortcuts. The game art is
  treated as the product's visual identity.
- **Deliberately not copied:** Steam Big Picture, custom window chrome, a
  controller-first console shell, oversized marketing cards, or any implication
  that DeckLink is an official Valve application.

**Key Characteristics:**
- Native OS title bar and a compact desktop shell.
- One blue accent for primary action, selection and focus; the Orbit Refined
  lockup is the only other colour in the interface.
- Flat graphite surfaces, 1px separators and modest 6px corners.
- Portrait 2:3 covers, a neutral cover slot and one status line per card.
- A persistent, non-overlapping 44px status rail.
- Flat settings sections, a compact modal editor and a persistent status rail.
- Portrait cover art from a confirmed SteamGridDB or Steam Store selection, with
  a neutral fallback when no image is chosen or loading fails.
- A verified local Steam catalog that resolves titles before official artwork,
  with real download progress rather than a simulated percentage. The cached
  library is visible immediately; catalog work and startup scanning stay in the
  background and report in the status rail.
- Sentence case throughout; no tracked uppercase labels.
- 40px controls and visible 40×40 targets; no hover-only actions.

## Colors

The palette is a cool graphite range with one confident blue and three semantic
status colours. It is restrained rather than monochrome: the accent does real
work on primary actions, selection and focus, while green, amber and red only
describe state.

### Primary

- **Steam Signal Blue** (`accent`, `#3DAEE9`): Primary actions, selected card
  borders, checked controls, active filter and view segments, selected
  navigation icons and the `New` status. Hover is `#5CC0F2`; pressed is
  `#2A96CE`.
- **Accent Ink** (`accentInk`, `#0B1116`): Text, checkmarks and icons placed
  directly on the accent.

### Neutral

- **Window Graphite** (`window`, `#1B1E23`): Application ground, sidebar,
  header, toolbar, the editor's field wells and the unchecked checkbox track.
- **Panel Graphite** (`surface`, `#23272E`): Content blocks, list rows, settings
  surfaces and the hover fill for quiet controls.
- **Raised Graphite** (`raised`, `#2C323B`): Selected navigation, active filter
  segments, the selected-count chip, hover fills and the editor dialog.
- **Sunken Graphite** (`sunken`, `#171A1F`): Search field, segmented-control
  wells, the status rail, the fallback cover and the cover-action ground.
- **Hairline** (`line`, `#3B424C`): Standard 1px borders and the status-rail top
  edge.
- **Quiet Hairline** (`lineSubtle`, `#2E343D`): Internal dividers, header and
  footer separators, and low-emphasis separation.
- **Hover Hairline** (`lineHover`, `#4B535F`): Hover border for cards, inputs and
  scrollbar thumbs.
- **Primary Text** (`fg`, `#EFF0F1`): Titles, values and active labels.
- **Muted Text** (`fgMuted`, `#9BA6B3`): Secondary labels, row descriptions,
  unselected navigation and quiet button text.
- **Faint Text** (`fgFaint`, `#8A94A1`): Context lines, counters, platform
  labels, placeholders and low-priority metadata.

### Status

- **In Steam Green** (`success`, `#65C18C`): An existing Steam shortcut.
- **Review Amber** (`warning`, `#E5B567`): Needs review, detection warnings,
  unavailable write status and the Settings limitation notice.
- **Unavailable Red** (`danger`, `#E07979`): Unreadable or unavailable items,
  destructive actions and errors.

### Brand

- **Orbit Refined lockup:** the supplied horizontal, dark-surface SVG. Its
  violet-to-blue circle, ink chain and near-white wordmark are fixed artwork.
  Use the dark lockup on graphite, the light lockup on light surfaces and the
  standalone symbol for app icons. Never recolour, stretch, rotate or rebuild
  the lockup from interface type.
- The brand gradient is not an interface accent. Do not use it for buttons,
  selection, focus, borders or decoration outside the supplied artwork.

### Semantic Usage

| Meaning | Token | Appearance |
| --- | --- | --- |
| New / discovered | `accent` | Blue dot plus `New` |
| In Steam | `success` | Green dot plus `In Steam` |
| Needs review | `warning` | Amber dot plus `Needs review` |
| Unavailable | `danger` | Red dot plus `Unavailable` |
| Selected | `accent` | 1px card border, checked box, list tint, active filter text, selected nav icon |
| Focus | `focus` | 2px outline with 2px offset |
| Protected writes | `fgFaint` | Shield icon plus `Protected writes` |
| Disabled | `fgFaint` | Buttons at 60% opacity, checkboxes at 40%, `not-allowed` cursor |
| Error | `danger` | Danger border and tint, warning icon, explicit recovery action |

### Named Rules

**The One Accent Rule.** Steam blue is the only interface accent. Use it for
primary actions, selection and focus; never add a second accent for decoration.
The Orbit Refined lockup keeps its supplied gradient, but it is artwork rather
than a reusable interface accent. Status green, amber and red are semantic only.

**The Game Art Leads Rule.** Covers and the brand lockup are the only saturated,
image-led surfaces. Chrome stays graphite, and the fallback cover is a neutral
slot rather than a colourful placeholder.

**The Status Is Never Color-Only Rule.** Every state pairs its dot or icon with
a label: `New`, `In Steam`, `Needs review` or `Unavailable`. Selection and focus
use shape and outline as well as the accent.

## Typography

**Display Font:** system-ui with Noto Sans, Cantarell and Segoe UI fallbacks.
**Body Font:** the same system stack.
**Label/Mono Font:** the system stack for labels; the system monospace stack is
reserved for executable paths and launch arguments.

**Character:** compact, neutral and native. The hierarchy comes from weight, size
and spacing, not display faces, letterspacing or uppercase. Text is always
sentence case. Paths and flags are data, so they may use monospace; headings and
controls never do.

### Hierarchy

- **Page title** (600, 20px, 1.4, -0.025em): Library and Settings. Tight
  tracking, no uppercase.
- **Dialog title** (600, 18px, 1.556): The edit, artwork picker and import review
  dialogs.
- **Section title** (600, 16px, 1.5): Settings sections and empty-state headings.
- **Compact text** (400, 14px, 1.625): Empty-state descriptions and compact
  supporting copy.
- **Brand lockup:** supplied outlined SVG artwork. It is never re-set in system
  type or styled as a text heading.
- **Body / control** (400–500, 13px, 1.5): Buttons, inputs, list rows and
  descriptive copy.
- **Card title** (600, 13px, 1.3): One line with ellipsis; the full title lives
  in the editor.
- **Label** (500, 12px, 1.4): Field labels and the header context line.
- **Metadata** (400, 11px, 1.4): Card status, platform labels, counters and
  status-rail messages. The selected count uses tabular numerals.

### Named Rules

**The Sentence Case Rule.** Headings, labels and buttons are sentence case. No
tracked uppercase eyebrows.

**The Paths Are Data Rule.** Monospace appears only for executable paths and
launch arguments. It is never a costume for "technical".

## Layout

The app is a full-height flex shell with a native OS title bar. At 768px and
wider, a 200px sidebar carries the horizontal Orbit Refined lockup at 160px and
the Library and Settings navigation. Below 768px, a compact top bar replaces it
and the lockup scales to 96px.

The main column has four fixed bands: header, toolbar, an independently
scrollable content area and a 44px status rail. The rail takes its own row and
never overlays the grid, card metadata or recovery actions. The Library header
contains the page title, a context line, two secondary actions and one blue
primary action. The toolbar combines search, the segmented filter, Select all
new and the grid/list switch. Both rows wrap at narrow widths instead of
shrinking controls below 40px.

The Library grid uses `repeat(auto-fill, minmax(160px, 1fr))` with 16px column
gaps and 20px row gaps. At 1280px this yields five covers; at the 960px window
minimum, four. Covers keep a 2:3 aspect ratio. List mode uses 56–64px rows with a
32px thumbnail, title, metadata and the same selection and edit actions. Settings
uses a centered bounded column (`max-width: 768px`) with 24px vertical section
rhythm. The editor uses a centered 720px maximum-width dialog with fields on the left
and a larger portrait artwork panel on the right. The artwork picker uses a
centered 672px maximum-width dialog so the thumbnail gallery stays legible; both
share the same raised surface, 8px radius and dialog shadow.

### Spacing and Controls

- The spacing base is 4px. Repeated steps are 8px, 12px, 16px, 20px and 24px;
  page padding is 16px, rising to 24px at `md`.
- Controls are 40px high by default; compact rail and segmented controls are
  36px. Selection and edit targets are 40×40px. The status rail is at least
  44px. The sidebar is 200px.
- Library content caps at 1500px, Settings at 768px, the editor at 720px, the
  artwork picker at 672px, import review at 640px and the Steam match chooser at
  480px.
- Settings sections are separated by 24px of vertical rhythm and a 1px divider,
  not by nesting.

### Scrolling

Content areas scroll independently; the header, toolbar and status rail do not.
Scrollbars are thin (10px), with a transparent track, a `line` thumb with an 8px
radius and a `lineHover` thumb on hover. The caret and text-selection tint use
the accent; text selection is accent at 32% with primary text.

### Responsive Behavior

| Width | Behavior |
| --- | --- |
| 1280×800 (primary) | 200px sidebar, five covers, full header and toolbar, all status-rail text |
| 960×600 (window minimum) | 200px sidebar, four covers, header actions may wrap below the title |
| 768–959px | sidebar remains; header and toolbar wrap; grid reflows by the 160px minimum |
| below 768px | sidebar becomes a compact top bar with the 96px lockup and visible nav labels |
| below 640px | search becomes full width; `Confirmation required` and the secondary warning hide; diagnostics collapse to one column |

### Steam Deck Compatibility

The shipping target is Steam Deck Desktop Mode at 1280×800 logical pixels with
mouse, touch and keyboard. The layout keeps five covers visible, 40px targets,
native window chrome and no hover-only actions. The status rail stays in normal
flow, and content scrolls independently so the action bands remain reachable.

Gamepad navigation is not implemented. Do not describe the app as
controller-first or add spatial-focus behaviour until it is designed and tested
in WebKit on real hardware.

### Named Rules

**The Rail Owns the Edge Rule.** Write protection, scan progress, warnings and
selection live in the bottom status rail. It is in normal flow and never floats
over content.

**The Five-Cover Shelf Rule.** Start at 160px minimum card width. The grid should
show five covers at the primary 1280px width and four at the 960px minimum, not
four oversized cards with hidden titles.

**The 40-Pixel Control Rule.** Buttons, inputs, selection targets and edit
targets are at least 40px in their smallest dimension. Labels do not shrink away
to keep a row from wrapping.

## Elevation & Depth

The system is flat at rest. Depth comes from tonal layering and 1px borders:
window → surface → raised, with sunken wells for search, the status rail and the
fallback cover. There are no glows, coloured halos or zero-offset shadows.

Translucency is used only as a quiet state tint, never as glass: dialog
overlays are window at 85–90%, cover controls are sunken at 90%, list selection
is accent at 10%, error surfaces are danger at 10%, and the Settings limitation
notice is warning at 5%. There is no backdrop blur.

### Shadow Vocabulary

- **Dialog** (`0 18px 48px rgba(0, 0, 0, 0.5)`): The only shadow in the system,
  used to lift the editor, artwork picker and Steam match chooser above the
  page.

### Named Rules

**The Flat-by-Default Rule.** Surfaces are flat. A shadow appears only on the
modal, where it communicates elevation rather than decoration.

## Shapes

Corners are modest and functional: 4px for checkboxes, active filter segments and
the selected-count chip; 6px for buttons, inputs, cards, navigation items, list
surfaces and panels; 8px for the editor, artwork picker, Steam match chooser and
the empty-state icon well.
Borders are always 1px. Pills are not part of the system; no fully rounded
buttons or navigation items.

The cover is a 2:3 portrait in a single 1px outer border with no inner frame.
The status rail is a full-width band with a single top border. The sidebar is a
flat panel with a single right border. Icons share a rounded 1.6px stroke;
working sizes are 14–20px, 48px for the fallback cover mark.

**The Modest Corner Rule.** Use 6px by default and 8px only for the dialog and
the empty-state icon well. A larger radius must earn its place; it does not exist
for decoration.

**The One-Pixel Border Rule.** Separation is a 1px hairline. Do not thicken
borders, add inner frames or stack a border on a border to create emphasis.

## Components

### Buttons

Buttons are compact desktop controls with a clear primary action and quiet
secondary actions.

- **Shape:** 40px high, 6px radius, 13px medium text, 16px icon, 8px gap. The
  compact size is 36px high with 12px text.
- **Primary:** Steam blue fill, accent-ink text, 16px horizontal padding. One per
  region: `Scan games`, `Add folder` in an empty state, or `Save changes`.
- **Secondary:** transparent with a 1px hairline border and muted text; hover
  raises the surface. Used for `Add folder`, `Add executable`, `Apply official
  artwork`, `Delete artwork` and `Review import`.
- **Ghost:** transparent with muted text; hover raises the surface. Used for
  `Select all new`, `Clear`, `Cancel` and `Remove manual selection`.
- **Danger:** transparent with red text; hover adds a danger tint. Used for
  `Cancel scan`, `Remove` and the confirmed manual removal.
- **Icon-only:** 40×40px with a centered 16px icon for dialog close and list-row
  edit. The grid card uses a 40×40 cover overlay with a 20px pencil.
- **Hover / Active:** primary lightens on hover and darkens when pressed;
  secondary and ghost gain a surface fill and primary text.
- **Focus:** the global 2px `focus` outline with a 2px offset.
- **Disabled:** 60% opacity with faint text; a disabled primary also swaps its
  fill to raised. A disabled `Review import` keeps a title explaining that a new
  game must be selected or saved artwork is still loading.
- **Copy:** sentence case; no uppercase transforms.

### Search and Inputs

- **Search:** 40px high, sunken background, 1px hairline border, 6px radius,
  13px text and a leading 16px search icon. It grows to 320px and becomes full
  width below 640px.
- **Editor fields:** 40px high, window background inside the raised dialog, 1px
  hairline border, 6px radius and 12px horizontal padding.
- **Path fields:** the executable, working directory and launch arguments use
  the system monospace stack at 12px. Display name uses the normal UI stack.
- **Hover / Focus:** the border shifts to `lineHover` on hover and to `accent` on
  focus, with the global 2px focus outline still visible.
- **Placeholder:** faint text. Placeholders never carry information that
  disappears once the field is filled.

### Filters and View Switch

- **Shape:** a 6px container with a sunken background, 1px border and 2px
  padding. Filter segments are 36px high with 4px radius and 12px medium text.
- **Selected:** raised graphite with accent text. Unselected segments are muted
  and gain primary text on hover. `aria-pressed` carries the state.
- **View switch:** the same construction with 36×36 icon-only buttons for grid
  and list. No pill geometry.

### Navigation

- **Desktop:** a 200px flat sidebar with a 1px right border. The header carries
  the horizontal dark lockup at 160px. Nav items are 40px high with 6px radius;
  selected items use raised graphite, primary text and an accent icon.
- **Mobile:** a top bar under 768px with the horizontal dark lockup at 96px and
  two 40px nav buttons. Labels stay visible; no icon-only navigation.

### Library Card

- **Shape:** a 2:3 cover in a 6px-radius container with a 1px border. The border
  is `line` at rest, `lineHover` on hover and `accent` when selected.
- **Cover overlays:** both actions are visible at rest. The selection target is
  40×40px at the top-left with an 18px checkbox centered inside; the edit target
  is 40×40px at the top-right with a 20px pencil. Both sit on a sunken 90% tint.
  Do not hide them until hover.
- **Body:** one 13px semibold title with ellipsis and one 11px status line, for
  example `• New` or `• In Steam`. The compact list row carries the platform
  inline with the status; the grid card's cover footer carries the platform and
  the `Manual` label.
- **One card per installation:** multiple executables from the same installation
  never produce duplicate cards. The card represents the chosen launch target.
- **Target selector:** when an installation has more than one playable target, a
  36px compact select sits below the status line. It lists playable targets by
  title and executable name; helpers appear only while `Show helpers` is on.
  Changing it changes the target used by the card's checkbox, status and import.
  A single-target card has no selector.
- **Selection:** the checkbox selects the chosen target only. If the target
  changes while the card is selected, the selection follows the new target when
  it is selectable; otherwise the card becomes unselected.
- **Excluded from the card:** full paths, confidence labels and discovery
  reasons. Those belong in the editor.
- **Unavailable:** the cover art drops to 55% opacity; the platform footer keeps
  full contrast and the edit action remains. Only `New` / discovered games are
  selectable, so unavailable and needs-review checkboxes are disabled.
- **Click behaviour:** the card body toggles selection for selectable games, but
  clicks on buttons, links, inputs, labels or the target selector do not. Text
  selection is respected.

### Cover Slot

- **Surface:** sunken graphite inside the card's single 1px border; no inner
  frame.
- **Mark:** the gamepad-2 line icon at 48px in faint text.
- **Footer:** a 1px top border, a translucent surface fill and an 11px platform
  label; a `Manual` label appears when applicable.
- **Forbidden:** initials, gradients, decorative artwork and fake screenshots.
  Real covers replace the slot when artwork is available.

### List Row

- **Container:** a bordered surface with divided rows. Rows are 56–64px high with
  12px horizontal and 8px vertical padding.
- **State:** selected rows use an accent 10% tint; hover uses a raised 40% tint.
  The status badge is always dot plus label.
- **Content:** 40px selection target, 32px cover thumbnail, 13px title, 11px
  platform and status line, and a 40px ghost edit button at the end.

### Status Rail

- **Shape:** full-width, at least 44px high, sunken background, 1px top border
  and 11px text. Horizontal padding is 16px, rising to 24px at `md`.
- **Left:** shield icon, `Protected writes`, and `Confirmation required`. The
  helper text hides below 640px; the shield and `Protected writes` remain.
- **Middle:** scan counts, the latest notice, warnings or the last scan time.
  Warnings are amber and may sit beside the notice without replacing it. Scan
  progress reports folder, file and candidate counts, never a fake percentage.
  A compact `Catalog` status reports the cached-catalog opening, update check,
  download percentage or received bytes, and preparation. A failed update offers
  `Retry`; it never blocks the library or shortcut-only use.
- **Right:** a raised selected-count chip with tabular numerals, a compact
  `Clear` ghost button when nonzero, `Apply official artwork` for the current
  selection, and a compact `Review import` secondary button. Review import is
  disabled until a new game is selected and saved artwork finishes loading. Bulk
  artwork reports how many games were applied, which titles were ambiguous and
  which failed.
- **Live regions:** the message, catalog status and selection count use
  `aria-live="polite"`.

### Editor Dialog

- **Shape:** 720px maximum width, raised graphite, 8px radius, 1px border and the
  single dialog shadow. Maximum height is the viewport minus 32px; it scrolls.
  The overlay is window at 85%, without blur. The body is a two-column grid:
  fields on the left and a 200px artwork panel on the right, separated by a 1px
  hairline.
- **Header:** 18px title, one line of platform/manual context and one faint line
  of discovery reasons. Close is a 40px ghost icon button.
- **Fields:** Display name, Executable, Working directory, Launch arguments and,
  for Windows executables only, Steam compatibility. The executable row pairs a
  monospace input with a `Browse` secondary button. Launch arguments and Steam
  compatibility share one compact row. The compatibility select lists installed
  Proton builds and custom tools; `Steam default` keeps the current Steam
  behaviour.
- **Artwork panel:** the 132×198px portrait preview is the dominant element, with
  source and selected-count metadata above it. `Choose artwork` opens SteamGridDB.
  `Use official artwork` follows the source chosen in Settings: Steam Store is
  the default and resolves the title through the local Steam catalog before
  loading its portrait, wide, hero and logo images; SteamGridDB chooses one
  official-style asset per category. Both replace the saved local selection.
  `Delete artwork` removes the saved local selection without touching Steam.
  The panel notes that saved artwork is applied after the shortcut is created.
- **Footer:** `Remove manual selection` on the left for manual candidates;
  `Cancel` and primary `Save changes` on the right. Removal requires a second
  confirmation.
- **Focus:** the title field receives focus; Tab is trapped; Escape closes;
  focus returns to the invoking control. Loading an official match disables the
  artwork actions and reports `Finding artwork…`. An ambiguous Steam catalog
  result opens the Steam match chooser instead of silently picking a game.

### Steam Match Dialog

- **Shape:** 480px maximum width, raised graphite, 8px radius, 1px border and the
  same dialog shadow. It opens above the editor and reuses the editor overlay.
- **Purpose:** when the Steam catalog finds more than one credible match, the
  user confirms the exact store entry. Nothing is saved until a candidate is
  chosen.
- **Rows:** each candidate is a 40px-minimum full-width button with the game
  name, the reason it matched and its App ID. Up to five candidates are shown.
  `Cancel` closes the chooser without changing the saved artwork.
- **Focus:** the first candidate receives focus; Tab is trapped; Escape cancels.
  Confirming sets the saved Steam match and retries official artwork once.

### Artwork Picker Dialog

- **Shape:** 672px maximum width, raised graphite, 8px radius, 1px border and the
  same dialog shadow. The body scrolls independently and the footer stays fixed.
- **Match:** a 40px search field, a confirmed-match row with accent tint and a
  quiet `Clear match` action, and a bounded result list of 40px rows. Matching is
  explicit; a search hit never becomes the selected game automatically.
- **Categories:** the five artwork categories use the 36px segmented-control
  pattern. A selected category shows a small accent dot beside its label.
- **Gallery:** thumbnail buttons use the sunken surface, one 1px border and the
  category's aspect ratio. The chosen image gets an accent border and a 24px
  accent check. A single 11px metadata line carries dimensions, style and author.
- **Footer:** `Clear artwork` on the left when a saved selection exists; `Cancel`
  and primary `Save artwork` on the right. Save is disabled until at least one
  category is chosen.
- **Focus:** the search field receives focus when the key is available; Tab is
  trapped; Escape closes only the picker, and focus returns to `Choose artwork`.

### Import Review Dialog

- **Shape:** 640px maximum width, raised graphite, 8px radius, 1px border and the
  same dialog shadow. The body scrolls independently and the footer stays fixed.
- **Purpose:** review the selected games, skip shortcuts Steam already knows,
  then add the remaining shortcuts through the running live client or the
  closed-client offline fallback. Live import adds shortcuts one at a time while
  saved artwork downloads and applies with bounded concurrency; offline import
  writes one backed-up transaction and does not apply artwork.
- **Readiness:** the dialog checks Steam status and existing shortcuts first. It
  shows `Live Steam` with the target title, or `Offline import` with
  `Steam is closed · shortcuts are backed up and verified`, or the exact reason
  changes are unavailable and a `Check again` action. A duplicate executable
  reads `Already in Steam`; a duplicate display name reads `Name already in
  Steam`; an AppID or in-batch collision reads `Shortcut conflict`.
- **Rows:** an 8px cover thumbnail, the title, platform and a per-item state:
  `Ready`, `Adding…`, `Added`, `Added with warnings`, `Not added` or a duplicate
  state. A failed row shows the Steam error in red.
- **Artwork:** saved portrait, wide, hero, logo and icon selections are applied
  after each live shortcut is verified. Official Steam artwork includes the
  game's real icon; DeckLink does not generate an icon from a logo or cover.
  Warnings are deduplicated and shown once below the list, not under every
  affected row. A failed artwork slot adds a warning but never removes the
  shortcut. Offline mode never writes artwork and states that it must be
  updated after Steam starts.
- **Footer:** `Cancel` or `Close` on the left; `Update artwork for N games`
  when a live executable match already exists and has saved art; `Retry failed`
  when a shortcut failed; primary `Add N games to Steam` or `Done` on the right.
  A determinate progress bar above the footer reports finished games out of the
  batch; it is indeterminate until the first game finishes. The batch summary
  and progress copy appear once in the footer. Adding is disabled while the
  client check runs, importing is in progress or nothing new is ready. Updating
  artwork never creates a second shortcut.

### Discovery Report

- **When:** the user opens `Discovery report` from the Library toolbar. It is a
  flat, full-width section above the grid, separated by a 1px hairline. It is
  not a dialog and does not block the library.
- **Content:** one row per installation with its title, root path, engine,
  independent root/identity/launch confidence, recommended target, alternatives,
  auxiliary and ignored targets, identity source, PICS launch evidence and a
  disclosure containing the debug JSON.
- **Controls:** 40px inputs for title, local App ID and SteamGridDB identity;
  a preferred-target radio, `Alternative` and `Ignore` checkboxes; `Save
  decisions` and `Validate with PICS`. PICS arguments are never applied.
- **Geometry:** two columns at `lg` with a 300px decision column; one column
  below `lg`. Inputs are `min-w-0` and full width. Confidence is a status dot
  plus text, never colour-only.
- **Forbidden:** nested cards, fake scores, calibrated-probability wording and
  hover-only actions. Evidence is text, not decoration.

### Catalog Status

- **When:** while the cached catalog opens, updates, downloads, prepares or
  fails. Once it is ready, the status rail drops the catalog entry and Settings
  keeps the verified count and last-check time. The cached library is rendered
  immediately on launch while the prepared catalog index opens and a background
  scan refreshes discovered games. No modal blocks the library, and there is no
  `Continue without catalog` or `Skip download` action.
- **Progress:** opening the prepared cache reads `Reading the cached catalog`.
  The download percentage and byte amounts come from the actual compressed
  download and its declared total. If the total is unknown, only received bytes
  are shown. The preparing phase reports its own label. No fake percentage is
  used.
- **Actions:** a failed catalog update offers `Retry` beside the status. The
  library remains usable; exact-title Steam Store search still covers official
  artwork while the catalog is unavailable.
- **Space:** the catalog status hides below `md` to keep the 960px status rail
  legible. Scan progress and selected-game actions remain available.

### Settings Rows

- Settings sections are flat and separated by 1px hairlines and whitespace, not
  nested cards.
- Steam installations use one 6px bordered surface per installation, with a
  header row for `Native Steam` or `Flatpak Steam`, the path and a quiet
  `Read only` label. Accounts sit in divided rows.
- Each account row carries a 36px `Use this account` secondary action. The
  confirmed account reads `Selected target` with a success dot plus text. The
  selected target is the source for Library duplicate checks and the Library
  context line; selecting a new account is an explicit confirmation.
- Scan roots use one divided surface with a destructive `Remove` action per row.
- The Steam catalog row shows the cached game count and last-check time with a
  `Refresh now` action. While refreshing it shows the same real progress track
  as the status rail. It never presents an unverified count as ready.
- Official artwork source uses a 40px select with `Steam Store (default)` and
  `SteamGridDB`. The helper text explains the source and that Steam Store needs
  no key.
- SteamGridDB credentials use one status row with a storage-aware shield badge
  (`System keyring`, `Local file` or `Session only`), one password-style key
  field, and `Save`, `Test`, `Replace` and `Clear` actions. The saved key is
  never echoed back into the field. The file fallback carries a warning tint and
  states that it is not encrypted at rest.
- Import backups use one divided surface. Each row shows the local creation time,
  the target `shortcuts.vdf` path and a status dot plus `Committed`, `Restored`,
  `Failed and rolled back`, `Needs manual recovery` or `Interrupted`. A 36px
  `Restore` action asks for an
  inline confirmation before replacing the current file; a restored backup is
  disabled. Restore requires Steam to be closed and is refused when the target
  changed after the import.
- Diagnostics use a two-column definition grid with hairline dividers and a
  single-column fallback below 640px.
- One bottom notice carries the live and offline import limits; installation
  status labels and the enabled Steam-writes value are data, not repeated
  banners.

### Empty States and Errors

- **Empty state:** centered, bounded to 448px, with a 44px rounded-8 icon well,
  a 16px title, 14px muted description and up to two 40px actions. It says what
  happened and what to do next.
- **Error banner:** danger 30% border, danger 10% fill, a 16px warning icon, a
  13px title, 12px muted message and a danger `Try again` action. Errors name the
  problem and offer recovery; they do not become generic.
- **Inline errors:** compact danger-tinted rows inside dialogs or settings. They
  never replace the persistent status rail.

### Interaction States

- **Hover:** primary buttons lighten; secondary, ghost and danger gain a surface
  or semantic tint; cards and inputs shift their border to `lineHover`; list
  rows and nav items gain a raised or surface fill. Hover never reveals an
  otherwise hidden action.
- **Focus:** every focusable control uses the 2px `focus` outline with a 2px
  offset. Inputs additionally shift their border to accent. The skip link becomes
  visible on focus. The dialog traps focus and restores it on close.
- **Selection:** selected cards get a 1px accent border and a checked accent box;
  selected list rows get an accent 10% tint; active filters and view segments get
  a raised fill and accent text; selected navigation gets a raised fill, primary
  text and an accent icon. The status rail always states the selected count.
- **Pressed:** the primary button darkens to `accentPressed`; no transform or
  scale is used.
- **Disabled:** buttons drop to 60% opacity and faint text; selection checkboxes
  drop to 40%, with a `not-allowed` cursor. Only discovered games are selectable,
  so unavailable and needs-review checkboxes are inert. Disabled actions keep
  explanatory text or a title.
- **Loading:** the library uses pulsing skeleton cards; scanning uses a pulsing
  accent dot and live counts in the rail. Skeleton and scan animation are
  suppressed under reduced motion.
- **Unavailable / error:** the status stays a dot plus label, the cover dims, and
  the edit action remains available. Errors use the danger tint and a recovery
  action.
- **Reduced motion:** transitions and animations collapse to near-zero duration
  under `prefers-reduced-motion`.

## Do's and Don'ts

### Do:

- **Do** follow this document and the tokens in `src/styles.css` for every new
  screen; reuse shared components instead of restyling from scratch.
- **Do** use Steam blue only for primary actions, selection, focus and the brand
  mark.
- **Do** keep the 160px minimum grid and show five covers at 1280px and four at
  960px.
- **Do** keep the status rail in normal flow and consolidate write protection,
  scan and selection state there.
- **Do** use sentence case, one title line and one metadata line per card.
- **Do** keep selection and edit targets at 40×40px, buttons and inputs at 40px,
  compact controls at 36px, and the status rail at 44px.
- **Do** use the neutral cover slot with the gamepad-2 line icon when no
  artwork is selected or an image fails to load; selected portrait artwork
  replaces it.
- **Do** keep the native OS title bar and the existing keyboard and focus
  behaviour.
- **Do** move paths, confidence and discovery reasons into the editor.
- **Do** pair every status with text and a dot or icon.

### Don't (design anti-patterns)

- **Don't** use decorative gradients, glass, blur, glows, gradient text or
  initials.
- **Don't** add a second accent or use semantic green, amber and red as
  decoration.
- **Don't** use pill buttons, fully rounded navigation or tracked uppercase
  eyebrow labels.
- **Don't** nest cards or wrap every settings section in a card.
- **Don't** use full paths, confidence labels or reason chips on library cards.
- **Don't** use colour alone to communicate status.
- **Don't** float the status rail over content or hide recovery actions.
- **Don't** repeat the write-protection notice in the header, sidebar and every
  panel.
- **Don't** fake window controls or imply that this build writes to Steam without
  an explicit confirmation.
- **Don't** enlarge the library into a marketing-card grid or hide card titles to
  make covers bigger.
- **Don't** make actions hover-only or shrink targets below 40px.
- **Don't** exceed the established radius scale, thicken borders, or add shadows
  outside the dialog.
- **Don't** invent scan percentages, confidence scores or import behaviour that
  the current build does not implement.
- **Don't** add font or icon dependencies; icons are authored inline SVG in the
  shared 1.6px stroke system.
- **Don't** redesign or reinterpret the established visual direction without an
  explicit brief; extend it.
