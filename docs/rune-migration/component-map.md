# Component and capability map

Status: current implementation map for the native Rune UI on the `rune` branch.
The legacy React components are gone; this file maps the design contract in
`DESIGN.md` to the shared controls and feature views under
`crates/decklink/src/ui/`.

## Design primitives and shared controls

DeckLink does not depend on `rune-kit`. Shared controls are built directly on
Rune primitives in `ui/components.rs`, with tokens in `ui/theme.rs` and inline
SVG icons in `ui/icons.rs`. This keeps exact metrics, focus rings and states
under one roof and avoids a second component vocabulary.

| Design contract | Implementation | Notes |
| --- | --- | --- |
| Colour, typography and geometry tokens | `ui/theme.rs` (`Theme`, `type_`, `CONTROL`, `COMPACT_CONTROL`, `HEADER`, `HEADER_WIDE`, `RAIL`, `STATUS_RAIL`, `RADIUS`, `RADIUS_CARD`, `RADIUS_WINDOW`) | `Theme::dark()` is the token source of truth. No literal hex colours in views. |
| Buttons | `ui/components.rs`: `button`, `button_with_label`, `button_compact`, `icon_button` | 40px default / 36px compact, 6px radius, primary/secondary/ghost/danger, accessible names, Return activation, focus ring. |
| Navigation targets | `ui/components.rs`: `nav_button` | 44×44px targets in the 56px rail; raised ground and accent icon when active. |
| Status indicators | `ui/components.rs`: `status_dot`, `status_badge`, `status_line` | Dot or icon plus text, never colour alone. |
| Select triggers | `ui/components.rs`: `select_trigger` | 40px button trigger opening the shared in-window menu; `expanded`/`has_popup` state exposed. |
| Labeled fields | `ui/components.rs`: `labeled_input` plus Rune `text_input` | Secure key entry, 40px height, inline error/help text. |
| Icons | `ui/icons.rs` | Embedded inline SVG `Icon` constants on the Lucide 24px grid; 18–20px in controls and 24px in the rail. No icon crate. |
| Menus and select lists | `ui/popup_menu.rs`, `app/menu.rs` | Shared in-window pop-up with click-outside scrim, Escape, modal focus, checked current value and disabled items. |
| Scroll areas | `ui/scroll.rs` | Shared scrollbar styling and scroll container for the shelf, inspector body, Settings and dialogs. |
| Cover fallback | `ui/mod.rs` (`cover_tone`, `cover_gradient`), `ui/cover.rs` | Deterministic title hash over six tones, gradient fallback, controller motif and wordmark. |
| Header and window controls | `ui/header.rs` | 56px drag header (64px wide), app-drawn 40×40 minimize/maximize/restore/close controls. |
| Navigation rail | `ui/nav.rs` | 56px icon rail; compact mobile navigation below the narrow threshold. |
| Gamepad hint band | `ui/controller.rs` | 44px contextual band with Steam Deck glyphs, shown only while gilrs reports a connected controller. |
| Library views | `ui/library/` (`mod.rs`, `status.rs`, `toolbar.rs`, `card.rs`, `item.rs`, `footer.rs`, `errors.rs`) | Header actions, 44px status rail, compact toolbar, virtual grid/rows, selection footer and error banners. |
| Inspector | `ui/inspector/` (`mod.rs`, `fields.rs`, `artwork.rs`) | Right-hand overlay drawer with portrait cover hero, disclosure sections, identity editor, dirty footer and manual removal confirmation. |
| Artwork views | `ui/artwork/` (`picker.rs`, `match_dialog.rs`, `saved.rs`) and `ui/artwork/bulk/` | 672px picker, 480px match chooser, 760px saved-artwork dialog and 480/560px bulk scope/results dialogs. |
| Import views | `ui/import/` (`mod.rs`, `body.rs`, `status.rs`) and `ui/import/batch/` | 640px single and batch review dialogs, shared status/progress/outcome rendering. |
| Settings views | `ui/settings/` (`mod.rs`, `steam.rs`, `roots.rs`, `artwork.rs`, `catalog.rs`, `backups.rs`) | Centered 768px column with flat divided sections, no nested cards. |
| Formatting helpers | `ui/catalog_format.rs`, `ui/relative_time.rs`, `ui/game_status.rs` | Byte/phase formatting, local relative time and status label/tone derivation. |

## Capability decisions

### 1. Remote artwork image loading

**Resolved:** `ArtworkImageService`-style fetching lives in the app service
layer. Validated HTTPS URLs are fetched off-thread with bounded bytes and no
redirects, cached on disk with age/size pruning, and handed to Rune's image
cache. The UI never fetches HTTP URLs directly and never sees provider tokens.

### 2. Responsive breakpoints

**Resolved:** small layout helpers read the window size and switch the primary
1280×800 and 960×600 compositions, the 1100px inspector overlay threshold, the
640px diagnostics/toolbar rules and narrow mobile navigation. No CSS or
container queries are involved.

### 3. Window frame and 12px corners

**Resolved in code:** transparent borderless window,
`Titlebar::new(56.0).controls(false).own_frame(true)`, app-drawn controls and a
12px clipped root. Visual compositor behaviour on Steam Deck Desktop Mode still
needs hardware verification.

### 4. Native window controls

**Resolved:** app-drawn 40×40 minimize, maximize/restore and close controls call
Rune `Tx` window operations. Maximized state is read from Rune's window state.
No Tauri window API remains.

### 5. Date/number localisation

**Resolved:** local dates use the `time` crate; counts and bytes use small
grouping/formatting helpers. No `Intl` or JS runtime remains.

### 6. DeckLink-specific surfaces

**Resolved:** empty state, status line, search field, navigation rail, cover
fallback, brand lockup, header, inspector and dialogs are app-owned views built
on Rune primitives. No browser layout engine is involved.

### 7. Artwork lazy loading

**Resolved:** the shelf is virtualized and requests only visible rows and
thumbnails. Gallery images are bounded and loaded through the app image cache.

### 8. Text selection, copy and links

**Resolved:** editable values use Rune `TextEdit`; paths and diagnostics use
read-only text. DeckLink has no user-facing web links requiring browser styling.

## Geometry checklist

- [x] 40px buttons, inputs and selection/edit targets.
- [x] 36px compact controls, toolbar filters and search.
- [x] 44px navigation and status rail targets.
- [x] 64px selection footer.
- [x] 6px default radius; 8px cards, inspector hero and dialogs; 12px window.
- [x] 1px hairline borders.
- [x] 144/196/220px compact/normal/large density card widths; five/four covers
      at 1280×800 and 960×600.
- [x] 56px navigation rail; no sidebar pattern introduced.
- [x] Hover, focus-visible, selected, pressed, disabled, unavailable, loading,
      empty, error and reduced-motion states present.
- [x] Status is dot/icon + text, never colour alone.
- [x] Steam blue only for primary action, selection, focus and brand.
- [x] No gradients outside the documented fallback cover, no glass, blur, glows,
      pills, tracked uppercase, nested cards, fake window controls or fake
      percentages.
