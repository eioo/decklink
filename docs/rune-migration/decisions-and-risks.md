# Decisions, risks and verification

Status: migration decisions below are implemented on the `rune` branch. Remaining
risks are mostly hardware and platform verification items.

## Implemented decisions

### 1. Rune dependency source

Pinned the GitHub `dev` rev used by the local checkout
(`2c6764ffb503a59d28bcd64191d766c27aa29cee`) and repeated Rune's five
`[patch.crates-io]` entries in the workspace root. CI and fresh clones do not
need the git-excluded `rune/` checkout. Do not commit a path dependency.

### 2. Backend crate layout

Moved the backend into `crates/decklink` with `app/`, `ui/`, `services/`,
`artwork/`, `catalog/`, `discovery/`, `steam/` and `storage/` inside one crate.
No Tauri types remain. Extract `decklink-core` only if compile times or
boundaries later demand it.

### 3. Shared controls vs rune-kit

`rune-kit` is not a dependency. Shared DeckLink controls are built directly on
Rune primitives in `crates/decklink/src/ui/components.rs`, with tokens in
`ui/theme.rs` and inline SVG icons in `ui/icons.rs`. Feature views own their
dialogs and screens. This kept the exact 40/36px controls, focus rings, status
rules and no-pill design contract in one place.

### 4. Legacy stack

The legacy Tauri/React app is deleted on `rune` and remains only as reference
on `master`. One runnable stack keeps the dependency graph and CI small.

### 5. Window chrome on Linux

Implemented with `Titlebar::new(56.0).controls(false).own_frame(true)`,
app-drawn 40×40 controls and a 12px clipped root. Compositor behaviour still
needs verification on KDE/X11, Wayland and Steam Deck Desktop Mode; fallbacks
are `borderless(true)` with interior resize bands or native decorations if a
compositor refuses client-side frames.

### 6. Artwork caching

Implemented app-owned fetching off the UI thread with validated HTTPS URLs, no
redirects, bounded response sizes and image counts, and a disposable on-disk
cover cache with age/size pruning, backed by Rune's image cache for decoded
pixels. Provider keys never reach the UI and image requests never carry tokens.

### 7. Gamepad support

The original plan listed gamepad/spatial navigation as a non-goal. It was
implemented because Steam Deck Desktop Mode is the primary target: a dedicated
gilrs worker reports connection state, a contextual 44px hint band appears only
while a controller is connected, and spatial focus/actions are covered by
headless state tests. Real controller hardware verification remains pending.

### 8. Discovery report

The early plan reserved a flat discovery report above the shelf. The
implemented design removed it in favour of the inspector's `Detection details`
identity editor, which edits local App ID, SteamGridDB identity and
preferred/alternative/ignored targets and validates the drafted App ID with
PICS. `DESIGN.md` and the migration docs describe the implemented design.

## Sequencing record

Slices were ordered so the app stayed runnable early:

1. Workspace + Rune shell + theme + icons.
2. Backend without Tauri + service bridge + image service.
3. Read-only library + scan + catalog + selection.
4. Inspector + identity editor + artwork picker/match/saved/bulk.
5. Import review + settings + backups.
6. Tests, snapshots, CI, AppImage, docs and JS/Tauri deletion.

Each slice ended with formatting, clippy, tests, a headless snapshot check at
1280×800 and 960×600, and an updated phase checklist.

## Remaining risks

### Rune is pre-release

Rune is `0.0.1`, `dev`-pinned and changes quickly. An API change can break the
build on a bump.

Mitigation: pin one rev for the whole port; do not bump casually. Keep Rune API
usage confined to `ui/` and a few service helpers so a bump is a contained
change.

### Text and font differences

Rune uses Parley and its own hinting; Linux glyph advances differ from Chromium.
Portrait titles and dense 11px metadata may wrap differently.

Mitigation: layout targets are bounds, not pixel-perfect clones. Check the two
target sizes and long/unbroken titles. Use `max_lines`, `wrap_anywhere` and the
reserved title block.

### Window chrome / transparency on Linux

Transparent borderless windows, client-side frames and rounded corners depend on
the compositor.

Mitigation: verify early on KDE/X11, Wayland and Steam Deck Desktop Mode. Keep
the fallback plan (native decorations or square corners) and document any
platform difference.

### Remote artwork and memory

A large library with many remote covers can allocate a lot of decoded pixels.

Mitigation: virtualized shelf, thumbnails by size, bounded decoded-image cache,
request coalescing/deduplication, stale-result fencing and cancellation when a
row unmounts. Count pixels and encoded bytes, not only file count.

### Async bridge complexity

Rune's model is state + `poll` + waker. Fire-and-forget calls can arrive stale.

Mitigation: use `Latest<T>`/`Load<T>` for latest-wins queries, `StreamJob` for
streaming progress/results, and generation fences for import/artwork flows so a
stale answer cannot replace newer state. Headless state tests cover stale and
retry paths.

### Steam write safety

The migration must not weaken confirmation, backup, verification, recovery
journal or “never force-kill Steam” rules.

Mitigation: backend write modules stay isolated and tested. Live/offline import
requires explicit confirmation and fresh plans; offline writes back up and
journal before writing. Run ignored live tests only on a disposable profile with
explicit approval.

### User data path

Tauri and Rune resolve config directories differently.

Mitigation: both use `com.eioo.decklink` under the XDG config, data and cache
directories. Storage tests read/write temporary paths and malformed files; never
copy real userdata into the repo.

### AppImage bundling

The Rune binary needs Vulkan/X11/Wayland/xkbcommon runtime libraries from the
host. The release workflow assembles an explicit AppDir with the binary, desktop
entry and 256px icon and caches/retries the appimagetool download.

Mitigation: verify a clean AppImage on Steam Deck Desktop Mode, record SteamOS
and package versions, and document what is bundled versus expected from
SteamOS. Keep headless mode free of display dependencies.

## Non-goals

- Launcher integrations, stores, emulator discovery or background services.
- Automatic Proton setup.
- Redesigning DeckLink. The layout and design contract stay the same.
- Supporting Windows/macOS as shipping targets during the port; Linux first.
