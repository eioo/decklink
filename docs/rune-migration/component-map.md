# Component and capability map

## React → Rune

| Current React | Rune target | Notes |
| --- | --- | --- |
| `Button` (`src/components/Button.tsx`) | Local `ui::Button` over `rune-kit::Button` or plain `El` | Preserve 40px/36px, 6px radius, primary/secondary/ghost/danger, icon-only, hover/press/disabled/focus. |
| `Dialog` | `rune_kit::Dialog` or `.modal_tx` + `.on_escape` + focus return | Use modal trap and focus restore. Right placement is an inspector drawer. |
| `DropdownMenu` | `rune_kit::Menu` | Arrow keys, Escape, Tab close, disabled items, details, focus restore. |
| `Select` | `rune_kit::Select` | Overlay listbox, keyboard and typeahead from rune-kit. |
| `ProgressBar` | `rune_kit::Progress` | `Some(value)` determinate, `None` indeterminate (Rune animates the slide). |
| Checkboxes / radios | `rune_kit::Checkbox`, `RadioGroup` | Selection mode uses a 28px checkbox with a 40×40 hit target. |
| Tooltips | `rune_kit::Tooltip` or `.help(..)` | Icon-only controls need accessible name + title-equivalent. |
| Disclosure (`<details>`) | `rune_kit::Collapsible` / `Accordion` | Artwork open by default; launch/detection closed. |
| `SearchField` | Compose `TextInput` + leading search icon + clear button | No dedicated Rune component; build the 40px sunken field. |
| `StatusBadge` | Compose row + dot/icon + text | Do not use a pill badge; `DESIGN.md` forbids pill geometry. |
| `EmptyState` | Compose bounded column + 44px icon well + title + text + actions | Not in rune-kit; app-specific. |
| `ErrorBanner` | `rune_kit::Callout` danger, or compose exact 30% border / 10% fill | Preserve inline variant. |
| `NavRail` / `MobileNav` | Compose rail and top bar | `rune-kit::shell::Sidebar` is a wide navigation surface, wrong shape for a 56px icon rail. |
| `AppHeader` + native controls | Compose header with `.window_drag()` + `Tx::minimize` / `toggle_maximized` / `close_window` | Use `Titlebar::new(56).controls(false)` and app-drawn controls; keep the brand lockup. |
| `GameCover` | Compose `pixels_fit` + `Shape`/`canvas` fallback | `Fill` for portrait, `Fit` for other categories. |
| `BrandLogo` | `ImageCache` SVG or `Icon::svg` + text wordmark | Preserve supplied artwork; no recolour/stretch. |
| `LibraryCard` / `LibraryRow` | Compose keyed buttons with `.auto_fill_columns` / list rows | Keep accessible names and two-line title block. |
| `SelectionFooter` | Compose fixed footer | At least 64px, live count, hidden warning. |
| `LibraryHeaderStatus` | Compose reserved status line | Never move the shelf; no fake percentage. |
| `ArtworkPicker`, `SteamMatchDialog`, `SavedArtworkDialog`, `BulkArtworkDialog` | App-specific Rune views over the same services | Not generic Rune components. Build with `Dialog`, `TextInput`, `Select`, `Progress`, image elements. |
| `ImportReviewDialog` | App-specific Rune view | Use a state machine for phases/outcomes; keep sequential writes and bounded artwork concurrency. |
| `InstallationReport` | App-specific flat section | Two columns at ≥1024px; debug JSON disclosure. |
| `SettingsScreen` sections | App-specific Rune views | Flat sections, 768px column, no nested cards. |
| `Icon` (Lucide) | `ui/icons.rs` embedded `Icon` constants | Rune supports the SVG subset Lucide uses. No icon crate needed. |
| Date/number formatting (`Intl`) | Rust formatting helpers | Counts/bytes with grouping; local date/time for catalog, backups and report; release year. |
| `localStorage` view preferences | Versioned settings file in `AppPaths::config` | Keep the same semantics: view, density, sort. |

## Rune-kit components worth reusing

`Button`, `IconButton`, `Checkbox`, `RadioGroup`, `SegmentedControl`, `Select`,
`TextInput`, `Field`, `Dialog`, `Menu`, `Tooltip`, `Callout`, `Badge`, `Progress`,
`Collapsible`, `Accordion`, `ScrollBarStyle`, `Toast`/`ToastRegion` (if needed),
`Divider`, `Card`, `Spinner`/`Loader`.

Use them for **behaviour** (keyboard, focus, accessibility, overlays) and wrap
them in DeckLink components that apply the exact tokens and metrics. Do not use
pill-shaped variants, nested-card styles or OpenCode theme tokens.

## Missing Rune components and options

These are the genuine gaps. Each has a recommendation and a fallback.

### 1. Remote artwork image loading

**Gap:** Native `ImageCache::url` handles paths/`file:` URLs only. Rune has no
native HTTP client. DeckLink currently renders remote SteamGridDB/CDN URLs in an
`<img>`.

**Options:**

1. **Recommended:** add `ArtworkImageService` in the app. Fetch validated URLs
   with the existing reqwest dependency off-thread, decode through
   `ImageCache::load`/`load_scaled`, coalesce in-flight requests and bound the
   cache by decoded bytes.
2. Pre-download artwork into a local cache directory and load with
   `ImageCache::file`. More disk I/O and cache invalidation, but simple and
   offline-friendly.
3. Add an HTTP fetcher feature to `rune-image` upstream. Correct long-term, but
   couples the port to an upstream Rune change.

**Recommendation:** option 1 now; option 2 as a disk-cache layer later if needed.

### 2. Responsive breakpoints

**Gap:** no CSS media queries. DeckLink has 1536/1100/1024/768/640px rules.

**Options:**

1. **Recommended:** a small `Layout` helper read from `cx.window_size()` in the
   root view and passed to child views.
2. Read `cx.layout_size(key)` per section (more granular, but more invalidation
   risk).
3. Container queries if Rune exposes them; do not rely on them for the shell.

### 3. Window frame and 12px corners

**Gap:** not a missing feature, but platform behaviour must be verified.

Rune has transparent windows, borderless windows, `Titlebar`, `.window_drag()`,
interior resize bands and `El::clip_rounded`. Use
`WindowOptions::default().transparent(true)` + `Titlebar::new(56).controls(false)`
and a root `.radius(12).clip_rounded(12)`. Verify on KDE/X11 and Wayland; if a
compositor draws its own frame, `Titlebar::own_frame(true)` is the fallback.

### 4. Native window controls

**Gap:** the React header uses `@tauri-apps/api/window`.

**Options:**

1. **Recommended:** app-drawn 40×40 controls + `Tx::minimize`,
   `Tx::toggle_maximized`, `Tx::close_window`; read maximized state from
   `Cx::is_maximized` / `Tx::window_maximized`.
2. Let Rune draw its own `Titlebar` controls (`controls(true)`), which does not
   match the DeckLink header and is not recommended.

### 5. Date/number localisation

**Gap:** no `Intl`.

**Options:**

1. **Recommended:** small formatting module using `time` (already a backend
   dependency) for local dates and manual grouping for counts/bytes.
2. Add `icu`/`jiff` if locale-aware formatting becomes a requirement.

### 6. Empty state, status line, search field, nav rail, game cover, brand lockup

**Gap:** no direct rune-kit equivalent with the DeckLink geometry.

**Options:**

1. **Recommended:** compose from Rune primitives and keep one shared app
   component for each. This is how DeckLink’s design contract is preserved.
2. Generalise into rune-kit and upstream it. Only if another app needs the same
   component; do not block the port.

### 7. Artwork `srcset` / lazy images

**Gap:** no browser `srcset` or lazy-loading.

**Options:**

1. **Recommended:** virtualize the shelf; load only visible rows/thumbnails.
   Use `thumbUrl` for cards and full `url` only in the inspector/gallery.
2. Load full images eagerly for simplicity; acceptable for small selections but
   not for a large artwork gallery.

### 8. Text selection, copy and link styling

**Gap:** none for current DeckLink (no user-facing links and only fields select
text). Use Rune `TextEdit` for fields and `selectable(true)` if copyable path
text is desired.

## Geometry checklist for every component

- [ ] 40px buttons, inputs and selection/edit targets.
- [ ] 36px compact controls.
- [ ] 44px navigation and status rail.
- [ ] 64px selection footer.
- [ ] 6px default radius; 8px cards, navigation, menus, dialog; 12px window.
- [ ] 1px hairline borders.
- [ ] 160px minimum card width; 144/196/220 density widths.
- [ ] 200px sidebar only if a sidebar pattern is ever introduced; DeckLink uses a
      56px rail.
- [ ] Hover, focus-visible, selected, pressed, disabled, unavailable, loading,
      empty, error and reduced-motion states all present.
- [ ] Status is dot/icon + text, never colour alone.
- [ ] Steam blue only for primary action, selection, focus and brand.
- [ ] No gradients, glass, blur, glows, pills, tracked uppercase, nested cards,
      fake window controls or fake percentages.
