# DeckLink design direction

**Status:** implemented. See [DESIGN.md](../DESIGN.md) for the recorded system.

**Scope:** application shell, Library, shared controls, and a full Settings and candidate-editor redesign. Import, artwork and backup screens are later work.

**Inspected:** current Library at 1280×800 and 960×600, current Settings at 1280×800, the supplied concept picture and palette, `src/app`, `src/components`, `src/features`, `src/styles.css`, and the current docs.

## 1. What the current build actually does

The current interface already has the right functional bones: read-only discovery, a portrait game grid, search and status filters, selection, manual executable selection, editing, scanning progress and empty/error states. It is a working utility.

Visually, it reads as a web dashboard wearing dark colours rather than a desktop library companion:

- At 1280×800 the grid uses four oversized portrait cards. Only one row is visible; the sticky selection bar covers the bottom of the cards.
- At 960×600 the footer covers most of the covers. A no-match search at that size leaves the "Clear filters" action behind the footer, so the recovery action is unreachable.
- Selection survives filter changes: the footer can report "1 game selected" while the filtered view shows no selected game. The count is correct but the state is invisible.
- Placeholder covers are large gradients with initials. This is the generic pattern the brief explicitly rejects.
- Cards display full working-directory paths, confidence labels, "Selectable" and an Edit text link. Technical discovery metadata competes with the game title.
- Read-only status is repeated in the sidebar, a full-width banner, the footer and the disabled import button.
- "Scan games" is the same grey as the secondary actions, so there is no clear primary action.
- The 180px rail, large rounded selected pill and uppercase letter-spaced eyebrows feel like a web app, not KDE/Steam.
- Search, filters and "Select all" are three separate visual objects rather than one toolbar.
- The sticky footer floats over content instead of taking its own row.
- Settings uses nested cards inside section cards and more uppercase eyebrows. It is readable but not part of the same system.
- The candidate editor fits at 1280×800 and its focus handling works, but it repeats the uppercase eyebrow and reason-chip pattern and uses the old accent.

## 2. Design direction: Graphite Deck

A restrained desktop utility that sits naturally beside KDE Plasma 6 and Steam. The identity comes from proportion, layering and one confident blue accent, not decoration.

**One-line thesis:** the game library is the interface; DeckLink is the quiet frame around it.

The visual world:

- Cool graphite surfaces with a clear window → panel → raised-surface hierarchy.
- A single Steam-like blue accent (`#3DAEE9`) for primary action, selection and focus.
- System Noto Sans / system-ui at a compact desktop scale; sentence case; no tracked uppercase labels.
- Modest 6–8px radii, 1px separators, low-contrast borders and almost no shadow.
- Authored line icons at one stroke weight; no emoji or mixed icon families.
- Portrait game artwork is the only saturated, image-led surface. UI colour stays neutral.
- A persistent bottom status rail, not a floating bar, owns read-only, scan and selection state.
- A neutral "cover slot" fallback: graphite plate, line-art controller mark and platform label. No inner frame, initials or decorative gradient.

This is deliberately close to the supplied concept picture, but resolved as a real desktop layout: native OS title bar, compact rail, clear toolbar, five-column cover shelf and a non-overlapping status rail.

## 3. Visual system

### Colour

| Token | Value | Use |
| --- | --- | --- |
| Window | `#1B1E23` | app ground, sidebar, body |
| Surface | `#23272E` | cards, panels, content blocks |
| Raised | `#2C323B` | selected nav, segmented control thumb, dialogs |
| Sunken | `#171A1F` | inputs, status rail, cover fallback |
| Border | `#3B424C` | standard 1px borders |
| Border subtle | `#2E343D` | internal separators |
| Text | `#EFF0F1` | primary text |
| Text muted | `#9BA6B3` | secondary text and metadata |
| Text faint | `#8A94A1` | low-priority labels that still meet 4.5:1 |
| Accent | `#3DAEE9` | primary action, selection, focus |
| Accent hover | `#5CC0F2` | hover |
| Accent pressed | `#2A96CE` | pressed |
| Accent ink | `#0B1116` | text on accent |
| Success | `#65C18C` | in Steam / complete |
| Warning | `#E5B567` | needs review |
| Danger | `#E07979` | unavailable / error |

Key contrast checks: `#EFF0F1` on `#1B1E23` 14.6:1; `#9BA6B3` on `#23272E` 6.1:1; `#3DAEE9` on `#23272E` 6.0:1; `#0B1116` on `#3DAEE9` 7.6:1. Status colours are used with text and an icon, never alone.

Selection tint is a low-opacity accent wash (`rgba(61, 174, 233, 0.12)`) plus a 1px accent border; no glow.

### Typography

System stack: `system-ui, "Noto Sans", "Cantarell", "Segoe UI", sans-serif`.

| Role | Size / weight | Notes |
| --- | --- | --- |
| Page title | 20px / 600 | Library, Settings |
| Section title | 16px / 600 | dialog title, settings section |
| Card title | 14px / 600 | one line, ellipsis |
| Body / control | 13px / 400–500 | buttons, inputs, list rows |
| Metadata | 12px / 400 | status line, helper copy |
| Caption | 11px / 500 | build status, counters |

Line height 1.35–1.5. No display type above 24px. Counts use tabular numerals. Controls and labels are sentence case.

### Spacing and shape

4px base scale: 4, 8, 12, 16, 20, 24, 32. Main content padding 20–24px. Sidebar padding 12px. Card gap 16px. Section separation 24px. More space above a heading than below it.

Radii: 6px controls, 8px cards/panels, 10px dialogs. No pills except an explicitly circular checkbox check or icon-only button. Borders carry separation; shadows are reserved for the modal only.

### Controls

- Primary button: 36–40px high, 6px radius, accent fill, dark accent-ink text, one 16px icon.
- Secondary button: transparent, 1px border, text-muted; hover raised surface; no fill at rest.
- Ghost button: no border, text-muted; hover raised surface.
- Segmented filter: 32–36px high, 1px border container, selected segment on raised surface, no pill.
- Input: 36–40px high, sunken background, 1px border, accent focus ring with 2px offset.
- Checkbox: 18px square, 4px radius, 40px hit area, accent fill when checked.
- Focus: 2px `#66C6F5` outline, 2px offset, always visible on keyboard focus.

### Iconography

One authored SVG set, 1.5px stroke, round joins, 16/18/20px sizes: library grid, settings, folder, file-plus, refresh/scan, search, grid view, list view, pencil, check, close, shield/lock, controller, hard-drive, warning, chevron. No Unicode glyphs.

### Motion

120–160ms ease-out for hover, selection and dialog entry. The dialog uses opacity plus a 0.98→1 scale. Scan progress uses counts and a static/indeterminate strip, not continuous decorative animation. `prefers-reduced-motion` disables transforms and transitions.

## 4. Shell blueprint

```text
┌──────────────────────────────────────────────────────────────┐
│ native OS window title bar                                   │
├───────────────┬──────────────────────────────────────────────┤
│ DeckLink      │ Library             Add folder  Add exe  Scan│
│ Steam library │ 9 games · 1 folder                           │
│               ├──────────────────────────────────────────────┤
│ ▣ Library     │ search…   [All][New][In Steam][Needs review] │
│ ⚙ Settings    │                              grid/list       │
│               ├──────────────────────────────────────────────┤
│               │                                              │
│               │        portrait cover shelf                  │
│               │                                              │
│               ├──────────────────────────────────────────────┤
│ Read-only     │ shield Read-only · No Steam writes  1 selected│
└───────────────┴──────────────────────────────────────────────┘
```

- **Sidebar:** 200px at desktop; collapses to a compact top bar under 768px. Horizontal Orbit Refined lockup; Library and Settings at 40px height. Selected item is a raised surface with accent icon and text, not a pill. No separate build-status block; the status rail owns read-only state.
- **Header:** compact page title and context line on the left; actions on the right. `Add folder` and `Add executable` secondary; `Scan games` primary blue. Actions wrap at narrow widths rather than shrinking below 40px.
- **Toolbar:** search, segmented filter and grid/list switch on one row. `Select all new` is a quiet text action at the right. At narrow widths the search takes the full row and filters scroll horizontally or wrap.
- **Content:** independently scrollable; footer never overlays it.
- **Status rail:** 44px, full width, sunken background, top border. Left: shield icon, "Read-only", "No Steam writes". Middle: scan state or last scan time plus compact Steam catalog status. Right: selection count, Clear, Apply official artwork, disabled Review import. This consolidates the repeated safety copy and keeps startup work visible without blocking the library.

## 5. Library screen

- Grid uses `repeat(auto-fill, minmax(160px, 1fr))`, gap 16px. At 1280px that is five covers with the new rail; at 960px four; one game looks intentional, hundreds scroll normally.
- Cover stays 2:3, 6px radius, 1px border. Selected: accent border plus accent check. Unavailable: cover art at 55% opacity, a full-contrast platform footer and a warning status; still editable.
- Card body: title at 13px semibold and one status line at 11px (`New`, `In Steam`, `Needs review`). The platform and Manual label sit in the cover footer; the compact list row carries the platform inline with the status.
- Full paths, confidence and reasons move into the editor. Card actions: checkbox at top-left and pencil at top-right, each a 40px target anchored to the cover corner with a 6px inset visible control. Both are visible at rest (no hover-only action); subtle at rest, stronger on hover/focus/selection.
- List view: 56–64px rows with a 40×60 thumbnail, title, metadata, status, checkbox and edit action. Useful for long names and short windows.
- In Steam and Needs attention are status states, not separate card designs. Filters do the grouping.
- "Games already in Steam" keep the selection checkbox disabled and use a success dot plus text; no colour-only cue.

## 6. States

| State | Treatment |
| --- | --- |
| First launch / no folders | In-content start panel: line illustration, "Bring your local games into Steam", one sentence, primary Add folder, secondary Add executable. |
| Folders approved, no scan | "1 folder ready to scan" with primary Scan games and a quiet note that discovery is read-only. |
| Scanning | Slim toolbar/status-rail progress: folder/file/candidate counts, Cancel, no fake percentage. |
| Empty result | "No games found in these folders", explanation of PE/ELF support, Add folder and Scan again. |
| Populated | Cover shelf. Counts in header and status rail. |
| Selected | Accent check, accent border, selection count and Clear in the rail. |
| In Steam | Success dot and text; checkbox disabled; filter available. |
| Needs attention | Warning/danger dot and text; still editable; filter available. |
| Error | Inline banner with icon, problem, recovery action; no full-width repeated notice. |

## 7. Settings and candidate editor

**Settings:** keep the same commands and information, but replace nested cards with flat sections separated by hairlines and whitespace. Steam installation rows become compact rows with model label, path and shortcut count; warnings sit inline. Scan roots become a simple list with Remove actions. One read-only statement in the bottom notice; no repeated "Read only" badges. The page gets a bounded reading width, not a left-hugging column.

**Candidate editor:** keep the modal and all focus behaviour. Restyle as a compact 560–640px dialog on the raised surface, with a header, plain field rows, one secondary discovery-reason line, and a footer with Remove (manual only), Cancel and Save. No reason chips, no uppercase eyebrow, no oversized title.

## 8. Accessibility and responsive behaviour

- 1280×800 is the primary composition; 960×600 and narrower are explicit breakpoints, not afterthoughts.
- Minimum 40×40px targets, 44px where practical; no hover-only actions.
- Keyboard order follows sidebar → header actions → search → filters → view switch → grid → footer. Dialogs keep the existing focus trap and restoration.
- Focus rings remain visible on dark surfaces.
- Status always pairs text with a dot/icon; errors name the problem and the recovery.
- Reduced motion respected. No expensive blur, no continuous animation.
- Theme text selection, caret and scrollbars from the graphite palette.

## 9. Implementation plan (after approval)

1. Establish tokens in `src/styles.css`: graphite palette, system type stack, focus ring, selection, scrollbar, reduced motion.
2. Rebuild the shell: `src/app/App.tsx`, `src/components/NavRail.tsx`, new compact status rail.
3. Rebuild Library composition: header, toolbar, grid/list, cards, empty/scan/error states, and `LibraryStatusBar` as a real status rail.
4. Replace `GameCover` gradient initials with the neutral cover slot and platform mark.
5. Restyle `CandidateEditor` and `SettingsScreen` for system consistency.
6. Add tests for list/grid switching, selection, filters, empty states and keyboard focus; keep all existing tests.
7. Run typecheck, lint, Vitest, production build, Rust checks and Tauri build; capture 1280×800 and 960×600 renders.
8. Write the verified system to `DESIGN.md` and update `UI_UX.md`/`PRODUCT.md` where the direction changes durable guidance.

## 10. Approved decisions

1. **Accent:** Steam blue `#3DAEE9`.
2. **View toggle:** grid plus compact list view.
3. **Scope:** full shell + Library + Settings/editor redesign.
4. **Native chrome:** keep the OS window title bar.
5. **Steam target:** keep the current local-target label and reserve a header slot for the future account switcher; no non-functional target UI.

## 11. Non-goals

No new commands, no Steam writes, no import behaviour, no artwork download, no launcher integrations, no framework or dependency change, no invented data. The redesign changes composition, hierarchy, tokens and shared components only.
