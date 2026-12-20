---
name: DeckLink
description: A quiet orbit-blue desktop library companion for local games and Steam.
colors:
  window: "#0D1117"
  surface: "#151B24"
  raised: "#1E2633"
  sunken: "#0A0E14"
  line: "#2B3442"
  lineSubtle: "#202834"
  lineHover: "#3C4A5C"
  fg: "#F3F6FC"
  fgMuted: "#A6B1C2"
  fgFaint: "#8290A3"
  accent: "#0BA5F5"
  accentHover: "#38B7FF"
  accentPressed: "#0786C9"
  accentInk: "#06131C"
  success: "#58C995"
  warning: "#F2BD66"
  danger: "#F27D82"
  focus: "#72CAFF"
typography:
  pageTitle:
    fontFamily: 'system-ui, "Noto Sans", "Cantarell", "Segoe UI", sans-serif'
    fontSize: "20px"
    fontWeight: 600
    lineHeight: 1.4
    letterSpacing: "-0.025em"
  libraryTitle:
    fontFamily: 'system-ui, "Noto Sans", "Cantarell", "Segoe UI", sans-serif'
    fontSize: "27px"
    fontWeight: 600
    lineHeight: 1.2
    letterSpacing: "-0.04em"
  inspectorTitle:
    fontFamily: 'system-ui, "Noto Sans", "Cantarell", "Segoe UI", sans-serif'
    fontSize: "22px"
    fontWeight: 600
    lineHeight: 1.2
    letterSpacing: "-0.03em"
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
    fontSize: "14px"
    fontWeight: 600
    lineHeight: 1.29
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
  app-header:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.fg}"
    height: "56px, 64px at 1536px and wider"
  nav-rail:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.fgMuted}"
    width: "56px"
    height: "100%"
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
  filter-segment:
    backgroundColor: "{colors.raised}"
    textColor: "{colors.accent}"
    rounded: "{rounded.sm}"
    height: "40px"
  card:
    backgroundColor: "transparent"
    textColor: "{colors.fg}"
    rounded: "{rounded.lg}"
  cover-slot:
    backgroundColor: "{colors.sunken}"
    textColor: "{colors.fgFaint}"
    rounded: "{rounded.lg}"
  inspector:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.fg}"
    width: "328px"
  selection-footer:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.fg}"
    height: "64px"
  controller-footer:
    backgroundColor: "{colors.sunken}"
    textColor: "{colors.fgMuted}"
    height: "44px"
  status-rail:
    backgroundColor: "{colors.sunken}"
    textColor: "{colors.fgFaint}"
    height: "44px"
  checkbox:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.fg}"
    rounded: "{rounded.md}"
    size: "28px"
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
visual world is cool blue-neutral, one Orbit blue, the supplied Orbit Refined
lockup, system typography and portrait game art. It should feel like a native
utility that belongs on a Steam Deck desktop, not a web dashboard wearing dark
colours.

The system is built on restraint. Surfaces are flat, separators are hairlines,
and a single accent does the work of action, selection and focus. Game covers and
the brand lockup are the only saturated, image-led surfaces; the chrome stays
neutral so the library carries the identity. Depth comes from tonal layering,
not shadows. Every state is named with text, not colour alone.

The shell is a full-height flex layout inside a frameless transparent window
with a 12px outer radius: a 56px global header with the symbol-and-wordmark
lockup, Steam connection state and window controls; a 56px icon navigation rail; a compact
library header and toolbar; an independently scrolling shelf; and, when a game
is open, a 328px inspector. Browsing is the default
activity. Import review, artwork selection and detection details are
contextual. Selection mode is explicit and adds its own footer only while it is
active. The primary composition is 1280×800; the window minimum is 960×600.
Settings are flat sections separated by whitespace and hairlines.

The token source of truth is `Theme` in `crates/decklink/src/ui/theme.rs`, with
shared geometry constants and typography in the same module. This document is
the usage contract; it does not introduce a second palette.

### Design Influences

- **KDE Breeze:** system fonts with Noto Sans and Cantarell, flat panels
  separated by 1px lines, compact desktop density, 40px controls, quiet
  selection tint and modest corner radii. DeckLink
  follows Breeze's restraint, not its full colour scheme.
- **SteamOS and the Steam library:** Steam signal blue, 1280×800 Deck Desktop
  Mode, portrait capsule-style covers, a shelf of games rather than a dashboard
  of cards, and the language `In Steam` for existing shortcuts. The game art is
  treated as the product's visual identity.
- **Deliberately not copied:** Steam Big Picture, fake minimize/maximize
  controls, a controller-first console shell, oversized marketing cards, or any
  implication that DeckLink is an official Valve application.

**Key Characteristics:**

- Frameless desktop shell with a draggable header and a 40px close action.
- Inline SVG icons in `crates/decklink/src/ui/icons.rs` follow the Lucide 24px
  grid: 18px in controls, 24px in the navigation rail, 1.8px stroke.
- One Orbit blue for primary action, selection and focus; the Orbit Refined
  lockup is the only other colour in the interface.
- Flat blue-neutral surfaces, 1px separators and modest 6px and 8px corners.
- A 56px global header and a 56px icon rail instead of a wide sidebar.
- Artwork-first 2:3 covers with a two-line title cap and one quiet status line;
  the status sits directly under the title rather than in a fixed empty slot.
  An imported game whose saved DeckLink changes differ from Steam shows a
  yellow `Needs sync` label beside `In Steam`.
- Explicit selection mode with a contextual footer; no permanent checkboxes or
  edit controls on browsing cards.
- A 328px inspector for launch target, compatibility, artwork, properties,
  detection evidence and manual removal.
- Contextual scan and catalog feedback in the Library header, with no idle footer.
- A deterministic fallback cover: a title-hash tone with a vertical gradient, a
  centered gamepad icon, the game title capped at three lines and a `DECKLINK`
  label.
- Portrait cover art from a confirmed SteamGridDB or Steam Store selection.
- A verified local Steam catalog that resolves titles before official artwork,
  with real download progress rather than a simulated percentage. The cached
  library is visible immediately; catalog work and startup scanning stay in the
  background and report in the Library status rail.
- Sentence case throughout; no tracked uppercase labels.
- 40px default controls, 36px compact controls and visible 40×40 targets; no
  hover-only actions.
- Select triggers open an in-window menu on Linux, with checked choices,
  keyboard focus, a click-outside dismissal layer and Escape dismissal.

## Colors

The palette is a cool blue-neutral range with one confident blue and three
semantic status colours. It is restrained rather than monochrome: the accent
does real work on primary actions, selection and focus, while green, amber and
red only describe state.

### Primary

- **Orbit Blue** (`accent`, `#0BA5F5`): Primary actions, selected card outlines,
  checked controls, active filter and view segments, selected navigation icons
  and focus-adjacent emphasis. Hover is `#38B7FF`; pressed is `#0786C9`.
- **Accent Ink** (`accentInk`, `#06131C`): Text, checkmarks and icons placed
  directly on the accent.

### Neutral

- **Window Blue-Black** (`window`, `#0D1117`): Application ground, global
  header, navigation rail, library header, toolbar and field wells.
- **Panel Surface** (`surface`, `#151B24`): Inspector, list container, selection
  footer, settings surfaces and quiet hover fills.
- **Raised Surface** (`raised`, `#1E2633`): Active navigation, active filter
  controls, hover fills and secondary button fills.
- **Sunken Surface** (`sunken`, `#0A0E14`): Search field, filter wells, status
  rail, cover slot, inspector hero ground and the footer overlay ground.
- **Hairline** (`line`, `#2B3442`): Standard 1px borders, card borders and the
  status-rail top edge.
- **Quiet Hairline** (`lineSubtle`, `#202834`): Internal dividers, header and
  footer separators, and low-emphasis separation.
- **Hover Hairline** (`lineHover`, `#3C4A5C`): Hover border for cards, inputs,
  selects and scrollbar thumbs.
- **Primary Text** (`fg`, `#F3F6FC`): Titles, values and active labels.
- **Muted Text** (`fgMuted`, `#A6B1C2`): Secondary labels, row descriptions,
  unselected navigation and quiet button text.
- **Faint Text** (`fgFaint`, `#8290A3`): Context lines, counters, platform-kind
  labels, placeholders and low-priority metadata.

### Fallback Cover

- **Cover tones 1–6** (`cover-1` … `cover-6`): six close, dark blue-neutral
  surfaces used only by the deterministic title-hash fallback. They are not
  status colours and must not be used as general accents.
- The fallback uses a deterministic title-hash tone with a vertical gradient, a
  centered gamepad icon, the game title capped at three lines and a `DECKLINK`
  label. It never imitates official art, a screenshot or a store banner.

### Status

- **In Steam Green** (`success`, `#58C995`): An existing Steam shortcut.
- **Review Amber** (`warning`, `#F2BD66`): Steam name conflict, `Needs sync`
  beside `In Steam`, detection warnings, unavailable write status and hidden
  selected games.
- **Unavailable Red** (`danger`, `#F27D82`): Unreadable or unavailable items,
  destructive actions and errors.

### Brand

- **Orbit Refined lockup:** the supplied dark-surface orbit symbol plus a
  manually set `DeckLink` wordmark. The 24px symbol carries the violet-to-blue
  circle and ink chain as fixed artwork; the 20px semibold wordmark sits 12px
  to its right in interface type. The symbol's centre aligns with the navigation
  rail icon axis. Never recolour, stretch or rotate the symbol.
- The brand gradient is not an interface accent. Do not use it for buttons,
  selection, focus, borders or decoration outside the supplied artwork.

### Semantic Usage

| Meaning                | Token     | Appearance                                                                      |
| ---------------------- | --------- | ------------------------------------------------------------------------------- |
| Not imported           | `fgMuted` | Neutral dot plus `Not imported`                                                 |
| In Steam               | `success` | Green check plus `In Steam`                                                     |
| Needs sync             | `warning` | Amber dot plus `Needs sync` beside `In Steam`                                    |
| Steam name conflict    | `warning` | Amber dot plus `Steam name conflict`                                             |
| Executable unavailable | `danger`  | Red warning icon plus `Executable unavailable`                                  |
| Selected               | `accent`  | 2px card outline, checked box, list tint, active filter text, selected nav icon |
| Focus                  | `focus`   | 2px inset outline (3px on library card covers)                                  |
| Key storage            | `fgFaint` | Shield icon plus storage status in Settings                                      |
| Disabled               | `fgFaint` | Buttons at 60% opacity with faint text; inert controls remain muted              |
| Error                  | `danger`  | Danger border and tint, warning icon, explicit recovery action                  |

### Named Rules

**The One Accent Rule.** Orbit blue is the only interface accent. Use it for
primary actions, selection and focus; never add a second accent for decoration.
The Orbit Refined lockup keeps its supplied gradient, but it is artwork rather
than a reusable interface accent. Status green, amber and red are semantic only.

**The Game Art Leads Rule.** Covers and the brand lockup are the only saturated,
image-led surfaces. Chrome stays blue-neutral, and the fallback cover is a
neutral deterministic surface rather than a colourful placeholder or fake
official art.

**The Status Is Never Color-Only Rule.** Every state pairs its dot or icon with
a label: `Not imported`, `In Steam`, `Needs sync`, `Steam name conflict` or
`Executable unavailable`. `Needs sync` sits beside `In Steam` with its own
amber dot and label; it never replaces the green shortcut state. Selection and
focus use shape and outline as well as the accent.

## Typography

**Display Font:** system-ui with Noto Sans, Cantarell and Segoe UI fallbacks.
**Body Font:** the same system stack.
**Label/Mono Font:** the system stack for labels; the system monospace stack is
reserved for executable paths, working directories, launch arguments and
excluded-target paths.

**Character:** compact, neutral and native. The hierarchy comes from weight, size
and spacing, not display faces, letterspacing or uppercase. Text is always
sentence case. Paths and flags are data, so they may use monospace; headings and
controls never do.

### Hierarchy

- **Settings page title** (600, 20px, 1.4, -0.025em): Settings. The Library
  title is 27px at the primary composition with tighter tracking.
  tracking, no uppercase.
- **Inspector title** (600, 22px, 1.2, -0.03em): The full game title, wrapping by
  word or anywhere when the title is unbroken.
- **Dialog title** (600, 18px, 1.556): Artwork picker, import review and Steam
  match dialogs.
- **Section title** (600, 16px, 1.5): Settings sections and empty-state
  headings. Inspector section labels are 12px semibold muted text.
- **Compact text** (400, 14px, 1.625): Empty-state descriptions and compact
  supporting copy.
- **Brand lockup:** 24px supplied symbol plus a 20px semibold `DeckLink`
  wordmark with a 12px gap. The wordmark is interface text, not a heading, and
  the symbol is never re-set or recoloured.
- **Body / control** (400–500, 13px, 1.5): Buttons, inputs, list rows and
  descriptive copy.
- **Card title** (600, 14px, 1.29): A two-line maximum with ellipsis; the full
  title lives in the inspector.
- **Label** (500, 12px, 1.4): Field labels, section labels and the header
  context line.
- **Metadata** (400, 11px, 1.4): Card status, counters, inspector evidence and
  status-rail messages. Counts use tabular numerals where alignment matters.

### Named Rules

**The Sentence Case Rule.** Headings, labels and buttons are sentence case. No
tracked uppercase eyebrows.

**The Paths Are Data Rule.** Monospace appears only for executable paths,
working directories, launch arguments and excluded-target paths. It is never a
costume for "technical".

**The Two-Line Title Rule.** Every grid card caps its title at two lines so a
long unbroken build string stays bounded. A one-line title lets the status sit
directly under the name rather than inside a reserved empty block.

## Layout

The app is a full-height flex shell in a transparent, frameless window with a
12px outer radius. A 56px global header spans the top, carrying the 24px Orbit
symbol and 20px `DeckLink` wordmark, the real Steam connection indicator and
40×40 window controls on the right. The header rounds only its two top corners
to follow the window; its bottom edge stays square against the rail and content.
The empty header area is a drag region. Below
it, a 56px icon navigation rail carries Library and Settings with 44×44 targets,
accessible names and visible focus. The header and rail use the lighter surface
tone; the content uses window ground. The rail has a single right border. Below
768px it becomes a 48px top navigation bar with visible labels.

The main column contains the compact library header, the 44px status rail, the
toolbar and an independently scrollable content area. The library header
carries the page title, real game count and scan-folder count, then `Select games`
or `Exit selection`, `Rescan` or `Cancel scan`, `Apply official artwork` and
`Import all` or `Import N games`. Settings owns approved folders and manual
executable setup. The toolbar keeps search, status filters, a divider,
`Missing artwork` and `Needs sync` in one left-hand cluster, with sort, density
(hidden below 1100px), the grid/list switch, scanning state and `N shown` in a
right-hand cluster. Scan progress and cancellation live in the header and status
rail. When the two clusters wrap to separate lines they keep a 20px vertical gap;
compact controls stay 36px high.

Game details opens a right-hand drawer above the shelf so grid and list geometry
and scroll position stay fixed. A 45% black scrim below the global header dims
the library behind it; clicking the scrim asks to close the drawer like the
close control. The drawer traps focus within the main content area, has a close
button and its own scroll region, and returns focus to the originating card. The
display name is always editable. The footer stacks its notice above the action
row so the copy never wraps into a narrow column. Artwork is the first
disclosure and starts open; launch settings and detection details start closed.
Disclosures sit in a compact 4px stack without dividers, expanded content gets
20px bottom padding so it stays clear of the next section, and the scroll
content keeps 16px breathing room after the last disclosure. The save footer
appears for pending edits, save errors or a discard confirmation.

The library grid uses `repeat(auto-fill, minmax(...))` with 16px column gaps and
20px row gaps. Density sets the minimum card width: 144px compact, 196px normal
and 220px large. Normal density is tuned to show five covers at the primary
1280×800 composition and four at the 960×600 window minimum, with the inspector
closed. The drawer does not change the cover count. Covers keep a
2:3 aspect ratio. The grid sizes its columns inside the shelf's scrollbar
gutter so no card sits under the bar. Titles cap at two lines and the status
follows the title directly; one-line titles therefore keep the status close to
the art. List mode uses 64px rows on a
68px virtual pitch with a 36×48px cover thumbnail, title, executable platform
line and status. The platform
line reads `Windows executable`, `Linux executable`, `Linux AppImage` or
`Linux script`; it does not repeat the title or show the root path.

Settings uses a centered bounded column (`max-width: 768px`) with 24px vertical
section rhythm. The artwork picker uses a centered 672px maximum-width dialog,
saved artwork 760px (scaled down with window height), import review 640px, the
Steam match chooser 480px and the bulk artwork dialog 480px for scope and 560px
for results; they share the surface ground, 8px radius and dialog shadow.
Library content caps at 1500px. The inspector is 328px, with 300–340px
acceptable.

### Spacing and Controls

- The spacing base is 4px. Repeated steps are 8px, 12px, 16px, 20px and 24px;
  page padding is 16px below 1100px, rising to 24px at wider sizes.
- Controls are 40px high by default; compact controls, toolbar filters and
  search are 36px. Selection and edit targets are at least 40×40px; the
  navigation rail uses 44×44px targets. The selection footer is at least 64px
  and spans the window flush with the shell edges; its controls align to the
  content padding.
- Library content caps at 1500px, Settings at 768px, the inspector at 328px,
  the artwork picker at 672px, saved artwork at 760px, import review at 640px,
  the Steam match chooser at 480px and bulk artwork at 480/560px.
- Settings sections are separated by 24px of vertical rhythm and a 1px divider,
  not by nesting.

### Scrolling

The header, library header, toolbar and inspector header do not
scroll with content. The shelf and the inspector body scroll independently.
Scrollbars are thin (10px), with a transparent track, a `line` thumb with an 8px
radius and a `lineHover` thumb on hover. A 14px gutter is reserved beside the
viewport so content never sits under the bar. The library shelf, inspector body,
Settings and scrolling dialog bodies show one whenever their content overflows;
it sits on the right edge clear of the content, follows the scroll, drags to
scroll, and clicking the track pages toward the press. The saved artwork dialog
fits its fixed preview set to the window instead of scrolling.

### Responsive Behavior

| Width                    | Behavior                                                                                                                       |
| ------------------------ | ------------------------------------------------------------------------------------------------------------------------------ |
| 1280×800 (primary)       | 56px header, 56px rail, five normal-density covers, right overlay drawer                                                       |
| 960×600 (window minimum) | 56px rail, four covers, library header and toolbar wrap                                                                        |
| 768–1099px               | rail remains; toolbar wraps before clipping                                                                                    |
| below 768px              | rail becomes a 48px top navigation bar with visible labels; inspector remains an overlay drawer                                |
| below 640px              | search becomes full width; secondary detail text and the hidden-selection warning may collapse; controls stay at 40px and wrap |

### Steam Deck Compatibility

The shipping target is Steam Deck Desktop Mode at 1280×800 logical pixels with
mouse, touch, keyboard and the built-in controller. The layout keeps five covers
visible at normal density, 40px targets, a frameless window shell and no
hover-only actions. The selection footer stays in normal flow, and content
scrolls independently so action bands remain reachable.

A connected controller adds a 44px hint band at the bottom of the shell. It
appears only while gilrs reports a gamepad, disappears on disconnect, and does
not change the layout otherwise. The band uses 28px Steam Deck button glyphs
with 11px metadata labels, with the first glyph centered on the navigation
rail's icon axis: D-pad moves, A confirms, B closes the top overlay, X toggles
selection mode, L1/R1 cycle the shelf filter, and the Menu/Start button focuses
the sidebar so the D-pad can choose Library or Settings. Hints follow the
current context: overlay dialogs show Navigate/Select and Back when closable,
selection mode shows Navigate/Toggle/Exit/Filter/Sidebar, browsing shows
Navigate/Select, Select games when selectable, Filter and Sidebar, and Settings
shows Navigate/Select/Sidebar. Sidebar does nothing while an overlay is open, so
it can never dismiss a review or discard drawer edits. Filter cycling wraps and
skips `Conflict` when no names clash.

D-pad and left stick move focus geometrically between controls, entering the
first library card on a cold start. Start moves focus to the sidebar, whose two
screen buttons then rove with the D-pad; Right or B returns to the active
pane's first control. Focus reveals its target in the
scrolling shelf or Settings body. Left and Right stay inside the Library
toolbar, so Missing artwork reaches the aligned Sort button instead of a
diagonal header control or card. Arrows stay with sliders and open popups;
popup pickers trap direction and focus their current value; dialogs trap
direction inside their own panel. The D-pad leaves a focused text field through
Tab in every direction so the controller cannot trap focus in search or a
rename, while the keyboard keeps arrow keys for the caret. Holding a direction
repeats after a short delay. Controller input is optional and never replaces
mouse, touch or keyboard. Hardware verification on a Steam Deck is still
required before claiming controller-first parity.

### Named Rules

**Contextual Status Rule.** Scan progress, warnings and catalog work live in
the Library header. The last-scan age is relative and short (`just now`,
`2 minutes ago`, `2 days ago`), never a raw RFC 3339 timestamp. Steam write
safeguards are explained in import review.

**The Selection Is Explicit Rule.** Browsing cards show no checkboxes. Entering
selection mode reveals a 28px rounded checkbox at the card's top-left without a
backing plate, changes selectable card activation to toggle, and adds the
contextual selection footer. Leaving selection mode removes both.

**The Five-Cover Shelf Rule.** Start at a 196px normal-density minimum. The grid
should show five covers at the primary 1280px width and four at the 960px
minimum, not four oversized cards with hidden titles.

**The 40-Pixel Control Rule.** Buttons, inputs, selection targets and edit
targets are at least 40px in their smallest dimension. Labels do not shrink away
to keep a row from wrapping.

## Elevation & Depth

The system is flat at rest. Depth comes from tonal layering and 1px borders:
window → surface → raised, with sunken wells for search, the
inspector hero and the fallback cover. There are no glows, coloured halos or
persistent zero-offset shadows.

Translucency is used only as a quiet state tint, never as glass: dialog
overlays are window at 85–90%, the inspector footer overlay is sunken at 45%,
list selection is accent at 10%, and error surfaces are danger at 10%. There is
no backdrop blur.

### Shadow Vocabulary

- **Dialog** (`0 18px 48px rgba(0, 0, 0, 0.5)`): Artwork picker, saved artwork,
  import review, batch import, Steam match and bulk artwork dialogs.
- **Menu** (`0 14px 36px rgba(0, 0, 0, 0.45)`): Transient in-window pop-up
  menus.
- **Overlay inspector** (`0 18px 48px rgba(0, 0, 0, 0.5)`): The 328px inspector
  drawer above the shelf.

### Named Rules

**The Flat-by-Default Rule.** Surfaces are flat. A shadow appears only for
transient elevation: a dialog, a menu or the inspector as an overlay drawer. It
never decorates a resting card or panel.

## Shapes

Corners are modest and functional: 6px for buttons, inputs, selects, filter
segments, status rows, checkboxes, navigation targets, menus and small
surfaces; 8px for library cards, the inspector hero and dialogs; 12px for the
outer window. Borders are always 1px. Pills are not part of the system; no
fully rounded buttons or navigation items.

The cover is a 2:3 portrait in a single 1px outer border with no inner frame.
The inspector is a right-hand overlay drawer with a single left border and its
elevation shadow. The navigation rail is a flat panel with a single right
border. Icons are authored as inline SVG in
`ui/icons.rs` on the Lucide grid: 18px control size, 24px rail size and 1.8px
rounded stroke; working sizes are 14–20px, 44px for the card fallback cover
icon, 26px in the inspector hero and 16px for the selection check.

**The Modest Corner Rule.** Use 6px by default and 8px for cards, the inspector
hero and dialogs. A larger radius must earn its place; it does not exist for
decoration.

**The One-Pixel Border Rule.** Separation is a 1px hairline. Do not thicken
borders, add inner frames or stack a border on a border to create emphasis.

## Components

### App Header and Navigation

- **Global header:** 56px high, surface ground, 1px bottom hairline; 64px at
  1536px and wider. The 24px Orbit symbol aligns with the rail icon axis and the
  20px `DeckLink` wordmark follows 12px later. The header has no secondary label,
  and its free area starts the native window drag. The 40×40 window controls
  are Minimize, Maximize or Restore (the order swaps when maximized), and Close.
  Close stays at the far right and uses a danger hover.
- **Steam connection:** a 8px status dot plus a short label on the right:
  `Steam connected` with `Live integration`, `Steam running` with `Offline only`,
  `Steam is closed`, `Steam unsupported`, `Checking Steam` or
  `Steam status unavailable`. The dot is green for live or offline running
  Steam, muted when Steam is closed, and warning-toned when the client is
  unsupported. The dot and label share the semantic tone. It reports real status
  and does not pretend writes are available.
- **Navigation rail:** 56px wide, surface ground, 1px right border, items 44×44
  with a 24px inline icon and an accessible name. Selected items use raised
  ground, primary text and an accent icon. Library is at the top, Settings at the
  bottom. Below 768px a 48px top bar shows the same two items with visible
  labels and 40px-minimum targets.
- **Controller footer:** a 44px sunken band below the rail and content, shown
  only while a gamepad is detected. The 28px Steam Deck button glyphs and their
  11px labels lead directly; hints are contextual and never hover-only, and the
  band stays outside dialogs so the scrim dims it with the rest of the shell.

### Library Header and Toolbar

- **Library header:** page title at 27px, then real game count and scan-folder
  count. Actions are 40px and wrap. `Select games` enters selection mode;
  `Exit selection` or Escape clears the selection and returns to browsing.
  `Rescan` starts a scan, is replaced by `Cancel scan` while scanning, and stays
  available from Settings when no folder is approved. `Apply official artwork`
  opens the bulk scope dialog. `Import all` or `Import N games` opens the batch
  review. Scan progress is reported in the 44px status rail and `Cancel scan` is
  the header action while active.
- **Toolbar:** 36px search, status filters (`All`, `Not imported`, `In Steam`,
  `Conflict` with accessible name `Steam name conflict`), a 1px hairline
  divider, then `Missing artwork` and `Needs sync` toggles form one left cluster.
  The conflict filter is hidden when no group has that status. Artwork, sync and
  status filters compose with search; `Missing artwork` is disabled while saved
  artwork is unavailable and matches games with no artwork saved in DeckLink,
  and `Needs sync` matches imported games whose saved shortcut fields differ
  from Steam. Sort (`Name A–Z`, `Name Z–A`, `Status`) and density (`Compact`,
  `Normal`, `Large`) are compact buttons that cycle values; density is hidden
  below 1100px. The grid/list switch is a 36×36 icon button. Scanning state and
  the `N shown` result count sit at the right. The two clusters wrap to separate
  lines; they never scroll horizontally or clip controls.
- **Density:** 144px, 196px and 220px minimum card widths. The preference is
  saved locally.

### Buttons

Buttons are compact desktop controls with a clear primary action and quiet
secondary actions.

- **Shape:** 40px high, 6px radius, 13px medium text, 14px horizontal padding.
  The compact size is 36px high with the same 13px text.
- **Primary:** Orbit blue fill, accent-ink text. One per region: `Open Settings`
  in an empty state, `Import to Steam`, `Update in Steam library`,
  `Review in Steam`, `Import all` or `Import N games`, `Save changes`, and the
  confirmed run action in dialogs.
- **Secondary:** raised fill with a 1px `line` border and primary text; hover
  shifts the fill to `line`. Used for `Select games`, `Rescan`, `Cancel scan`,
  `Select all shown`, `Deselect shown`, `Apply official artwork`, `Use official
  artwork`, `Use SteamGridDB`, `Use this account`, `Restore`, `Save key` and
  `Refresh` actions.
- **Ghost:** transparent with muted text; hover raises the surface. Used for
  `Cancel`, `Close`, `Deselect all`, `Show all`, `Keep editing`, `Clear match`
  and menu items.
- **Danger:** transparent with red text; hover adds a danger tint. Used for
  `Delete artwork`, `Clear key`, confirmed restore and confirmed manual removal.
- **Icon-only:** 40×40px with a centered 18–20px icon for window, close, menu
  and view actions; the rail uses 44×44px targets. Every icon-only control has
  an accessible name.
- **Hover / Active:** primary lightens on hover and darkens when pressed;
  secondary, ghost and danger gain a surface or semantic tint.
- **Focus:** the global 2px `focus` outline inset 2px.
- **Disabled:** 60% opacity with faint text; disabled primary actions retain
  their semantic label and explanatory copy in the surrounding section.
- **Copy:** sentence case; no uppercase transforms.

### Search, Inputs and Selects

- **Search:** 36px high, sunken background, 1px hairline border, 6px radius,
  13px text, 10px horizontal padding and a leading 16px search icon. It grows
  between an 180px minimum and a 320px maximum.
- **Inspector fields:** 40px high, window background inside the surface
  inspector, 1px hairline border, 6px radius and 12px horizontal padding.
  Labels are 11px muted text above the field.
- **Path fields:** executable, working directory and launch arguments use the
  system monospace stack at 11px. Display name uses the normal UI stack.
- **Selects:** 40px high, window background, 6px radius, 12px left padding and a
  trailing 16px chevron. They open an in-window pop-up menu with 36px rows,
  checked current value, modal focus, click-outside dismissal and Escape
  dismissal.
- **Hover / Focus:** select triggers shift their border to `lineHover` on hover
  and use the global 2px focus outline; text fields show Rune's focused input
  treatment and caret.
- **Placeholder:** faint text. Placeholders never carry information that
  disappears once the field is filled.

### Filters and View Switch

- **Shape:** compact 36px toolbar controls with 6px radius and 11px metadata
  text. Status filters sit directly in the toolbar row with a 4px gap; the
  `Missing artwork` and `Needs sync` toggles share the same compact style.
- **Selected:** raised ground with primary text and a 1px `lineHover` border.
  Unselected controls are transparent and muted, with a raised hover fill. The
  active state is exposed through Rune roles and labels.
- **View and density:** the grid/list switch is a 36×36 transparent icon button
  with a raised hover fill; density is a compact button cycling Compact, Normal
  and Large. No pill geometry.

### Library Card

- **Shape:** a 2:3 cover in an 8px-radius container with a single 1px
  `lineSubtle` border; the cover gains a 2px accent border when selected. Focus
  draws a 3px `focus` outline inset 3px with the cover's 8px radius, so it wraps
  the artwork only, stays inside the shelf edge and never crosses the title or
  status line.
- **Browse activation:** the card is one full-width button labelled `Open
  details for <title>`. Clicking opens the inspector. It never selects the game
  and never writes to Steam.
- **Content:** the cover, a 14px semibold title capped at two lines and one
  quiet 11px status line directly beneath it. `Not imported` is a neutral dot
  plus text; `In Steam` is a green dot plus text; `Steam name conflict` is an
  amber dot plus text; `Executable unavailable` is a red dot plus text. A
  matched `In Steam` shortcut whose saved DeckLink title, executable, working
  directory, launch arguments or compatibility tool differs from Steam adds an
  amber dot plus `Needs sync` beside it.
- **Forbidden on the card:** permanent checkbox, pencil, platform banner,
  engine name, Recommended label, score, executable picker, full path,
  confidence or discovery reasons. Those belong in selection mode or the
  inspector.
- **Selection mode:** a 28px rounded checkbox appears at the top-left directly
  over the artwork, inset 14px, with no backing plate. Checked is accent blue
  with an accent-ink check; unchecked is transparent with a faint border. Only
  `Not imported` games are selectable and toggle selection on click; all other
  cards keep opening the inspector and show a muted inert checkbox.
- **One card per installation:** multiple executables from the same installation
  never produce duplicate cards. The card represents the current launch target;
  changing it happens in the inspector. An explicit installation title wins;
  otherwise a renamed recommended target's title is promoted, so a legacy
  candidate-only rename keeps the card, inspector and Display name in step.
- **Unavailable:** the cover art drops to 55% opacity; the title, status and
  inspector action remain legible.
- **Long titles:** wrap at word boundaries and break unbroken strings; the title
  block never changes card height.

### Cover Slot and Fallback

- **Surface:** the card's cover is sunken ground inside the single 1px card
  border; no inner frame.
- **Real artwork:** the selected portrait image fills the 2:3 slot with
  `SurfaceFit::Fill`. The slot reserves the same aspect ratio while artwork
  loads.
- **Fallback:** a deterministic tone from `cover-1` … `cover-6`, selected by a
  stable title hash, with a vertical tone gradient, a centered gamepad icon
  (44px on cards, 26px in the inspector hero, 14–16px in list thumbnails), the
  game title capped at three lines and a small `DECKLINK` mark. It is a neutral
  surface, never official art, a screenshot or a store banner.
- **Loading:** the library shows raised 2:3 skeleton cards before the first
  snapshot is available; the shelf reserves cover geometry while individual
  images load.
- **Forbidden:** initials, decorative gradients outside the fallback cover,
  decorative artwork, fake screenshots and
  platform banners. No network or generated imagery is used.

### List Row

- **Container:** a virtualized list with 64px rows on a 68px pitch, 8px
  horizontal padding and 6px radius.
- **State:** selected rows use a raised fill; hover uses a raised fill. Rows do
  not use a separate accent tint or outline.
- **Content:** a 36×48px cover thumbnail, 14px semibold title, an 11px platform
  kind line (`Windows executable`, `Linux executable`, `Linux AppImage` or
  `Linux script`), status badges on the right, and a 28px selection checkbox at
  the right in selection mode. A changed imported game shows the same
  `Needs sync` label beside `In Steam`.
- **Activation:** the row is a full-width button that opens the inspector, or
  toggles selection for selectable games in selection mode.

### Game Inspector

- **Geometry:** 328px wide (300–340 acceptable), surface ground, single left
  border, full height under the global header and 45% scrim above the shelf.
  Header, scrollable body and footer are separate bands. The overlay drawer is
  capped by the viewport, sits below the global header without changing shelf
  geometry and keeps the dialog shadow.
- **Header:** `Game details` label and a 40px close button. Escape closes.
  Closing returns focus to the originating card and preserves the shelf scroll
  position.
- **Hero and title:** a 96×144 portrait cover with saved portrait art or the
  deterministic fallback, beside the full 22px title, status line and platform
  kind line. The editable `Display name` field sits directly below. The status
  line includes `Needs sync` beside `In Steam` when the saved shortcut fields
  differ from Steam. The display name comes from the installation title, so the
  field, hero and library card always agree.
- **Primary action:** `Import to Steam` for a new game, `Update in Steam
  library` for an existing one, `Review in Steam` for a name conflict. Both a
  renamed new game and an existing shortcut save pending DeckLink edits first,
  then open the review; the import uses the saved name. The action is labelled
  `Save and import to Steam` or `Save and update in Steam` while dirty. It never
  writes to Steam on click. An unavailable executable shows a disabled
  `Executable unavailable` action.
- **Existing shortcut:** when a shortcut match exists, a quiet sunken row names
  it and its App ID.
- **Launch target:** a 40px select only when the installation has alternatives.
  It is disabled while the draft has unsaved edits. The choice is saved through
  the existing installation update. Full paths and compatibility are in the
  Launch settings disclosure.
- **Compatibility:** Windows executables only. A 40px select lists the real
  installed Proton builds and custom tools, plus `Steam default`. A saved tool
  that is no longer installed remains visible as `Saved (id)` instead of being
  silently substituted. The value is saved with the game and applied when the
  shortcut is imported, whether Steam is open or closed. Leaving it at
  `Steam default` during an offline update leaves an existing mapping unchanged.
- **Artwork:** shows saved image count and source, then `View saved artwork`
  when images exist, `Use official artwork`, `Use SteamGridDB` and `Delete
  artwork`. Official artwork uses the configured source and opens the match
  chooser when using Steam. `Use SteamGridDB` opens the picker. `View saved
  artwork` opens a read-only dialog with a full-width hero and a proportioned
  second row: landscape gets the most width, followed by logo, portrait and the
  icon capped at 80px. The dialog scales its previews to fit the window without
  scrolling. Images fit without cropping; unset slots are labeled. The icon
  preview uses nearest-neighbour sampling when the source is smaller than its
  frame so a 32×32 source stays crisp instead of turning into a blur. `Delete
  artwork` removes the local selection only.
- **Launch settings:** executable, working directory, launch arguments and
  compatibility. Paths use monospace. Rename and launch settings are drafts
  until `Save changes`; while edits, save errors or discard confirmation are
  active, the inspector footer shows `Discard edits` and `Save changes`. A
  dirty close asks `Discard unsaved changes and close?` with `Keep editing` and
  `Discard and close`. Saving reuses the existing candidate/installation save
  semantics. Do not present unsaved values as already applied.
- **Detection details:** a disclosure contains engine, role, kind, selection,
  identity and launch confidence labels (`High`, `Medium`, `Low`, `Unknown`),
  product, PICS validation and PICS launch-option count, reasons, evidence,
  excluded auxiliary/ignored targets, and the installation identity editor.
  Local App ID, SGDB game ID and SGDB name are 40px inputs saved with `Save
  changes` in DeckLink only; `Validate with PICS` checks the drafted App ID and
  reports status beside the fields. PICS arguments are never applied. Identity
  editing is shown only when the target belongs to an installation; the
  identity source and matched PICS launch options are listed below it.
- **Manual removal:** only manual selections show the `Remove from DeckLink`
  disclosure with the copy `Removes this manual selection from DeckLink. Game
  files are not deleted.` The first activation exposes `Confirm removal` and
  `Keep selection`; confirmation reuses the existing removal action. It does
  not remove Steam shortcuts.
- **Dialogs:** the artwork picker and Steam match chooser open above the
  inspector with their own focus traps.

### Selection Footer

`Import all` (or `Import N games` while games are selected) and `Apply official
artwork` stay in the Library header across filters and selection mode. Import
uses selected games in selection mode and eligible shown games in browse mode.
Artwork opens a scope confirmation with radio options and game counts: selected
games (default if available), games with no artwork saved (default otherwise),
and all games (may replace saved artwork). Global options ignore search and
filters. No changes are made in Steam.

- **When:** only while selection mode is active. It replaces the browsing
  silence with one contextual footer.
- **Shape:** at least 64px high, surface ground, 1px top border, 16px horizontal
  padding rising to 24px on wide layouts. Controls are at least 40px high.
- **Left:** `N games selected` with tabular numerals and a polite live region,
  then `Select all shown` / `Deselect shown` for eligible games matching the
  current search and filter. `Deselect all` clears the entire selection,
  including hidden games, without leaving selection mode.
- **Hidden warning:** when selected games are filtered out, an amber dot and
  text state `N selected games are hidden by filters`, with a `Show all` action
  that resets search and filters without discarding selection.
- **Right:** `Exit selection` clears the selection and leaves selection mode.
- **Header actions:** Import all / Import N games opens the batch preview, never
  writes on click, and is disabled in selection mode until a game is selected.
  Apply official artwork opens the scope confirmation.

### Bulk Official Artwork Dialog

The scope dialog is 480px wide with radio options for `Selected games` (when
available), `Only games missing artwork` and `All games`. Counts come from the whole library and
ignore search and filters. Applying widens the dialog to 560px and keeps it
open. A 4px progress bar and the footer report finished games; a scrollable list
keeps one row per game in scope. Rows label `Applying…`, `Artwork saved`,
`Steam match needed` and `Not saved` with a dot and text, plus the exact error
for a failed game. Saved rows show the portrait preview when it is loaded.
`Review match` on a needs-match row closes the batch, opens that game in the
inspector and starts the existing Steam match chooser. The configured official
source is used for every game; the batch never changes that preference. Closing
the dialog keeps completed results, and no Steam shortcut or Steam artwork is
changed.

### Library Status Rail

A 44px sunken status rail sits between the library header and the toolbar so
scan startup, progress and completion never change the shelf's vertical
position. Keep the prior notice until the scan starts.

- **Content:** scan counts, the latest notice and warnings on the left; catalog
  status on the right. No idle `Library ready` or `Protected writes` labels.
  Warnings are amber and may sit beside the notice without replacing it. Scan
  progress reports folder, file and candidate counts, never a fake percentage,
  with `Cancel scan` in the header while active. Catalog status reports the
  cached-catalog opening, update check, download percentage or received bytes,
  and preparation. A failed update offers `Retry catalog`; it never blocks the
  library or shortcut-only use.
- **Live regions:** announce scan notices, warnings and catalog phases politely
  without announcing each progress count.

### Artwork Picker Dialog

- **Shape:** 672px maximum width, surface ground, 8px radius, 1px border and
  the dialog shadow. The body scrolls independently and the footer stays fixed.
- **Match:** a 40px search field with a `Search` action, a confirmed-match row
  with accent tint and a quiet `Clear match` action, and a bounded result list
  of 40px-minimum rows. Matching is explicit; a search hit never becomes the
  selected game automatically.
- **Categories:** the five artwork categories use the 36px segmented-control
  pattern. The selected category uses raised ground and accent text, and a
  chosen category shows a small accent dot beside its label.
- **Gallery:** thumbnail buttons use the sunken surface, one 1px border and the
  category's aspect ratio. The chosen image gets a 2px accent border and a 24px
  accent check. A single 11px metadata line carries dimensions, style and author.
- **Footer:** `Clear artwork` on the left when a saved selection exists; `Cancel`
  and primary `Save artwork` on the right. Save is disabled until a match is
  chosen and at least one category is selected.
- **Focus:** the search field receives focus when available; focus is trapped;
  Escape closes only the picker, and focus returns to `Use SteamGridDB`.

### Steam Match Dialog

- **Shape:** 480px maximum width, surface ground, 8px radius, 1px border and
  the same dialog shadow. It opens above the inspector and reuses the dialog
  overlay.
- **Purpose:** confirm the exact Steam entry, even when there is one suggestion
  or a previously saved match. Search again to correct a match. Nothing is saved
  until a candidate is chosen. `Also update the game name` is checked by default,
  uses the Library's square checkmark style, and updates only DeckLink's display
  name, not the Steam shortcut. Uncheck it to keep the current name. A
  successful name change briefly highlights the display-name field without
  adding a visible message; the highlight respects reduced motion.
- **Rows:** each candidate is a 48px-minimum full-width button with the game
  name, the reason it matched and its App ID in monospace. Up to five candidates
  are shown. `Cancel` closes the chooser without changing the saved artwork.
- **Focus:** focus is trapped; Escape cancels. Confirming sets the saved Steam
  match and retries official artwork once.

### Import and Update Review Dialogs

- **Shape:** 640px maximum width, surface ground, 8px radius, 1px border and
  the same dialog shadow. The body scrolls independently and the footer stays
  fixed.
- **Purpose:** review one game from the inspector or the selected/visible games
  from the Library header, skip shortcuts Steam already knows, then add or
  update shortcuts through the running live client or the closed-client offline
  fallback. Live import adds shortcuts one at a time while
  saved artwork downloads and applies with bounded concurrency; offline import
  writes one backed-up transaction for additions, existing-shortcut updates,
  saved artwork and compatibility mappings in `shortcuts.vdf` and `config.vdf`.
- **Title and readiness:** the single-game dialog is `Review Steam import` for
  new games and `Review Steam update` when only existing shortcuts change; the
  batch dialog is `Review import` or `Review update`. When only existing
  shortcuts change, the dialog, status and footer copy use `update` instead of
  `import`. It checks Steam status and existing shortcuts first. It shows
  `Live Steam` when the running client can be changed directly, or
  `Offline import` / `Offline update` with
  `Steam is closed · Steam files are backed up and verified`, or the exact reason
  changes are unavailable and a `Check again` action. When Steam is running but
  live writes are unavailable, the primary action is `Close Steam and import`
  or `Close Steam and update`. Activating it immediately closes Steam, plans and
  applies the offline transaction automatically, then reopens Steam only if
  DeckLink closed it. There is no additional inline confirmation. Closing or
  reopening is always shown as its own status; DeckLink never force-kills Steam.
  A duplicate executable
  with changed saved details or artwork reads `Ready to update`; an unchanged
  duplicate executable reads `Already in Steam`; a duplicate display name reads
  `Name already in Steam`; an AppID or in-batch collision reads `Shortcut
  conflict`.
- **Rows:** a 32×48px cover thumbnail, the title, platform and any per-item
  detail. Rows carry no status label; batch progress, skipped counts and
  outcomes are reported by the status block and footer. A failed row shows the
  Steam error in red. A client-wide reason that blocks the whole batch is shown
  once in the status block above the list, not repeated under every row. Only
  the rows and warnings scroll; the status block and the safety note stay fixed
  above and below the list.
- **Artwork:** saved portrait, wide, hero, logo and icon selections are applied
  after each live shortcut is verified. Official Steam artwork includes the
  game's real icon; DeckLink does not generate an icon from a logo or cover.
  Warnings are prefixed with the game title, deduplicated and shown once below
  the list, not under every affected row. A failed artwork slot adds a warning
  but never removes the shortcut. Offline mode writes saved artwork into the
  account's `grid` folder as part of the backed-up transaction.
- **Footer:** the batch summary sits on the left (`3 ready · 1 skipped`, then
  added/updated/skipped/failed counts). `Cancel`, then `Done` after completion,
  and the primary `Add N games to Steam`, `Update N games in Steam` or `Add X
  and update Y in Steam` are on the right; offline mode uses `offline` in those
  labels. The single-game dialog uses `Import to Steam`, `Update in Steam`,
  `Import offline` or `Update offline`. `Close Steam and import` or `Close Steam and update` replaces
  that primary action when Steam is running without live shortcut access and
  starts the close/import/reopen flow directly. `Check again` appears after an
  unavailable check or a failed import. While a live batch is writing, a 4px
  progress bar above the footer and the footer copy report finished games out of
  the batch. Adding is disabled while the client check runs, importing is in
  progress or nothing new is ready. Cancel and close stay disabled while Steam
  is closing or reopening. Updating an existing shortcut never creates a second
  entry.

### Catalog Status

- **When:** while the cached catalog opens, updates, downloads, prepares or
  fails. Once it is ready, the Library header drops the catalog entry and Settings
  keeps the verified count and last-check time. The cached library is rendered
  immediately on launch while the prepared catalog index opens and a background
  scan refreshes discovered games. No modal blocks the library, and there is no
  `Continue without catalog` or `Skip download` action.
- **Progress:** opening the prepared cache reads `Reading the cached catalog`.
  The download percentage and byte amounts come from the actual compressed
  download and its declared total. If the total is unknown, only received bytes
  are shown. The preparing phase reports its own label. No fake percentage is
  used.
- **Actions:** a failed catalog update offers `Retry catalog` beside the status. The
  library remains usable; exact-title Steam Store search still covers official
  artwork while the catalog is unavailable.
- **Space:** status messages wrap within the Library header at narrow sizes.

### Settings Rows

- Settings sections are flat and separated by 1px hairlines and whitespace, not
  nested cards.
- Steam installations use one 6px bordered surface per installation, with a
  header row for `Native Steam` or `Flatpak Steam`, the path and a quiet
  `Read only` label. Accounts sit in divided rows.
- Each account row carries a 36px `Use this account` secondary action. The
  confirmed account reads `Selected target` with a success dot plus text. The
  selected target is the source for Library duplicate checks; selecting a new
  account is an explicit confirmation.
- Scan roots use one divided surface with a destructive `Remove` action per row,
  plus a separate row for `Add executable` with the native file picker.
- The Steam catalog row shows the cached game count and last-check time with a
  `Refresh now` action. While refreshing it shows the same real progress track
  underlying counts as the Library header. It never presents an unverified count as ready.
- Official artwork source uses a 40px select with `Steam Store (default)` and
  `SteamGridDB`. The helper text explains the source and that Steam Store needs
  no key.
- SteamGridDB credentials use one status row with a success dot when configured
  or a shield icon otherwise, a storage-aware badge (`System keyring`, `Local
  file`, `Session only`, `Not configured`, `Checking…` or `Unavailable`), one
  password-style key field, and `Test key`, `Replace key` and `Clear key`
  actions. Editing uses `Save key` and `Cancel`. The saved key is never echoed
  back into the field. The file fallback carries a warning tint and states that
  it is not encrypted at rest.
- Import backups use one divided surface under `Offline import backups` with a
  `Refresh` action. Each row shows the local creation time, the target
  `shortcuts.vdf` path, a `· includes config.vdf` note when the backup also
  covers compatibility mappings, and a status dot plus `Committed`, `Restored`,
  `Failed and rolled back`, `Needs manual recovery` or `Interrupted`. A 36px
  `Restore` action asks for an inline confirmation before replacing the current
  shortcuts, or shortcuts and compatibility mappings; a restored backup is
  disabled. Restore requires Steam to be closed and is refused when any target
  changed after the import or a backup is missing or damaged. Unreadable
  backups appear as damaged-backup error banners.
- Diagnostics use a two-column definition grid with hairline dividers and a
  single-column fallback below 640px.
- One bottom notice carries the live and offline import limits; installation
  status labels and the enabled Steam-writes value are data, not repeated
  banners.

### Empty States and Errors

- **Empty state:** centered in the shelf with a 44×44px rounded-8 icon well
  containing a glyph, an 18px title, a 13px muted description and a 40px action
  where applicable. It says what happened and what to do next.
- **Error banner:** danger 30% border, danger 10% fill, a 16px warning icon, a
  13px compact title, 11px muted message and a 36px danger `Try again` action.
  Errors name the problem and offer recovery; they do not become generic.
- **Inline errors:** compact danger-tinted rows inside the inspector or settings.
  They remain separate from header notices.

### Interaction States

- **Hover:** primary buttons lighten; secondary buttons shift to `line` fill,
  ghost buttons gain a raised fill, and danger buttons gain a danger tint;
  selects shift their border to `lineHover`; list rows and rail items gain a
  raised fill. Hover never reveals an otherwise hidden action.
- **Focus:** every focusable control uses the 2px `focus` outline inset 2px so
  it stays inside scroll and shelf bounds; library cards ring the cover art with
  a 3px inset outline. The skip link becomes visible on focus. Dialogs, menus
  and the inspector trap focus and restore it on close; the inspector returns
  focus to the originating card.
- **Selection:** selected cards get a 2px accent border on the cover and a
  checked accent box; selected list rows get a raised fill; active filters and
  the selected artwork category tab get a raised fill and accent text; selected
  navigation gets a raised fill, primary text and an accent icon. The selection
  footer states the count.
- **Pressed:** the primary button darkens to `accentPressed`; no transform or
  scale is used.
- **Disabled:** buttons drop to 60% opacity and faint text. Only `Not imported`
  games are selectable, so other statuses are inert with a muted checkbox and
  keep opening the inspector. Disabled actions keep explanatory text.
- **Loading:** the library shows raised skeleton cards before the first
  snapshot is available; scanning uses an accent status dot and live folder,
  file and candidate counts in the status rail.
- **Unavailable / error:** the status stays an icon or dot plus label, the cover
  dims, and the inspector remains available. Errors use the danger tint and a
  recovery action.
- **Reduced motion:** the temporary display-name highlight transition is
  suppressed when the system requests reduced motion; status changes remain
  immediate.

## Do's and Don'ts

### Do:

- **Do** follow this document and the tokens in
  `crates/decklink/src/ui/theme.rs` for every new screen; reuse shared controls
  instead of restyling from scratch.
- **Do** use Orbit blue only for primary actions, selection, focus and the brand
  mark.
- **Do** keep the 56px header, 56px rail and frameless window shell.
- **Do** keep the 196px normal-density minimum and show five covers at 1280px and
  four at 960px.
- **Do** keep the inspector in a 328px overlay drawer so opening it never reflows
  the shelf.
- **Do** keep scan and catalog state in the Library header.
- **Do** use sentence case, a two-line title cap and one quiet status line per
  card, with the status directly under the title and `Needs sync` beside
  `In Steam` when the saved shortcut fields differ.
- **Do** use explicit selection mode with checkboxes and the contextual footer
  only while it is active.
- **Do** keep selection and edit targets at 40×40px, buttons and inputs at 40px,
  compact controls at 36px and the selection footer at
  64px.
- **Do** use the deterministic gradient fallback with its gamepad motif when no
  artwork is selected or an image fails to load; selected portrait artwork
  replaces it.
- **Do** move paths, confidence, PICS, engine and discovery reasons into the
  inspector.
- **Do** pair every status with text and a dot or icon.
- **Do** keep click-to-inspect separate from selection and from Steam writes.

### Don't (design anti-patterns)

- **Don't** use decorative gradients, glass, blur, glows, gradient text or
  initials outside the documented fallback-cover gradient. The supplied brand
  lockup is the only other gradient.
- **Don't** add a second accent or use semantic green, amber and red as
  decoration.
- **Don't** use pill buttons, fully rounded navigation or tracked uppercase
  eyebrow labels.
- **Don't** nest cards or wrap every settings section in a card.
- **Don't** put permanent checkboxes, pencils, platform banners, engine names,
  Recommended labels or executable pickers on library cards.
- **Don't** use full paths, confidence labels or reason chips on browsing cards.
- **Don't** use colour alone to communicate status.
- **Don't** hide recovery actions or show the selection footer outside selection mode.
- **Don't** repeat the write-protection notice in the header, rail and every
  panel.
- **Don't** fake window controls or imply that this build writes to Steam without
  an explicit confirmation.
- **Don't** enlarge the library into a marketing-card grid or hide card titles to
  make covers bigger.
- **Don't** make actions hover-only or shrink targets below 40px.
- **Don't** exceed the established radius scale, thicken borders, or add shadows
  outside dialogs, menus and the overlay inspector.
- **Don't** invent live shortcut removal, scan percentages, confidence scores
  or import behaviour that the current build does not implement. Manual removal
  removes only DeckLink's selection and never game files or Steam shortcuts.
- **Don't** add font or icon dependencies; icons are authored as inline SVG in
  `ui/icons.rs` on the shared 1.8px stroke grid.
- **Don't** redesign or reinterpret the established visual direction without an
  explicit brief; extend it.
