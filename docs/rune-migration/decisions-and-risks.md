# Decisions, risks and sequencing

## Decisions to confirm

### 1. Rune dependency source

**Recommended:** pin the GitHub `dev` rev used by the local checkout
(`2c6764ffb503a59d28bcd64191d766c27aa29cee`) and copy Rune’s five
`[patch.crates-io]` entries into the DeckLink workspace root.

Why: CI and fresh clones do not have the git-excluded `rune/` folder. A path
dependency makes the repo non-reproducible.

Alternative: use `path = "rune/crates/rune"` during the first slices for faster
local iteration, then switch to the git rev before opening the PR. Do not commit
a path dependency.

### 2. Backend crate layout

**Recommended:** `git mv src-tauri crates/decklink`, keep the backend modules,
add `app/`, `ui/` and `services/` inside the same crate. Extract
`decklink-core` only if compile times or boundaries demand it.

Alternative: split immediately into `decklink-core` + `decklink`. Cleaner
dependency direction, but a large mechanical diff before any UI works.

### 3. Reuse rune-kit or build everything

**Recommended:** reuse rune-kit for behaviour-heavy controls and overlays
(`Dialog`, `Menu`, `Select`, `Checkbox`, `TextInput`, `Tooltip`, `Progress`,
`Collapsible`), wrapped by DeckLink components for the exact tokens and metrics.
Build DeckLink-specific surfaces (header, rail, cards, covers, inspector,
artwork/import/settings screens) from Rune primitives.

Alternative: build every control locally. More control, more accessibility and
focus work, slower.

### 4. Keep the legacy app buildable on the branch

**Recommended:** no. `master` remains the reference. Each slice should leave the
`rune` branch runnable, but not both stacks. This avoids duplicate dependency
graphs and a large Tauri lockfile during the port.

Alternative: add the Rune app beside the Tauri app and delete later. Useful for
visual comparison but doubles maintenance and CI.

### 5. Window chrome on Linux

**Recommended:** `Titlebar::new(56).controls(false).own_frame(true)` + app-drawn
controls. Verify on KDE/X11 and Wayland (SteamOS Desktop Mode). If a compositor
refuses client-side frames, fall back to `borderless(true)` with Rune’s interior
resize bands, or accept native decorations temporarily and document it.

### 6. Artwork caching level

**Recommended:** memory-only bounded image cache first. Add a disk cache only if
launch or gallery scrolling proves it necessary.

## Sequencing

Slices are ordered so the app is runnable early and each later slice can be
checked visually and headlessly.

| Order | Slice | Why first |
| --- | --- | --- |
| 1 | Workspace + Rune shell + theme + icons | Proves the native window, font stack, tokens and build |
| 2 | Backend without Tauri + service bridge + image service | All later UI needs typed calls and images |
| 3 | Read-only library + scan + catalog + selection | Largest surface; validates layout and virtualization |
| 4 | Inspector + artwork picker/match/saved/bulk | Largest state machine after import |
| 5 | Import review + settings + report + backups | Write paths; needs Steam verification |
| 6 | Tests, snapshots, CI, AppImage, delete JS/Tauri | Only after parity evidence |

Each slice should end with:

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- a headless snapshot at 1280×800 and 960×600
- a short note in the phase file’s checklist

## Effort estimate

Rough order of magnitude for one experienced Rust/Rune developer:

| Area | Estimate |
| --- | --- |
| Workspace, window, theme, icons, primitives | 3–5 days |
| Backend decoupling, service bridge, image fetch/cache | 4–6 days |
| Read-only library and selection | 5–7 days |
| Inspector and artwork | 5–7 days |
| Import, settings, report, backups | 5–7 days |
| Tests, snapshots, CI, AppImage, cleanup | 4–6 days |
| **Total** | **26–38 working days** |

The first useful milestone is a native read-only library (end of slice 3). Do not
promise a release date before the Steam write paths have been exercised on a
disposable profile.

## Risks

### Rune is pre-release

Rune is `0.0.1`, `dev`-pinned and changes quickly. An API change can break the
build on a bump.

Mitigation: pin one rev for the whole port; do not bump mid-migration. Keep Rune
API usage confined to `ui/` and a few service helpers so a bump is a contained
change.

### Text and font differences

Rune uses Parley and its own hinting; Linux glyph advances differ from Chromium.
Portrait titles and dense 11px metadata may wrap differently.

Mitigation: layout targets are bounds, not pixel-perfect clones. Check the two
target sizes and long/unbroken titles. Use `max_lines`, `wrap_anywhere` and the
reserved two-line block.

### Window chrome / transparency on Linux

Transparent borderless windows, client-side frames and rounded corners depend on
the compositor.

Mitigation: verify early on KDE/X11 and Wayland. Keep a fallback plan
(native decorations or square corners) and document the platform difference.

### Remote artwork and memory

A large library with many remote covers can allocate a lot of decoded pixels.

Mitigation: virtualized shelf, thumbnails by size, bounded decoded-byte LRU,
request coalescing, cancellation when a row unmounts. Count pixels, not encoded
bytes.

### Async bridge complexity

The current UI uses promise-based IPC. Rune’s model is state + `poll` + waker.
Fire-and-forget calls can arrive stale.

Mitigation: use `Latest<T>` for latest-wins queries, generation/`Attempt` fences
for import/artwork flows, and `AppHandle::update_if` only when the result still
matches the current state.

### Steam write safety

The migration must not weaken confirmation, backup, verification, recovery
journal or “never force-kill Steam” rules.

Mitigation: keep the backend write modules unchanged. Only replace the command
wrapper. Run the existing ignored live tests only on a disposable profile with
explicit approval.

### User data path

Tauri and Rune may resolve config directories differently.

Mitigation: verify the Tauri path on Linux for `com.eioo.decklink`, use the same
directory with `AppDirs`/`dirs`, and add a test that reads a pre-migration settings
file. Never migrate by copying real userdata into the repo.

### AppImage bundling

The Tauri bundle carried WebKit runtime libraries. The Rune binary needs
Vulkan/X11/Wayland/xkbcommon runtime libraries.

Mitigation: build an explicit AppDir with linuxdeploy or equivalent, test on a
clean Steam Deck, and document what is bundled versus expected from SteamOS.
Keep headless mode free of display dependencies.

## Non-goals

- Launcher integrations, stores, emulator discovery or background services.
- Automatic Proton setup.
- Gamepad/spatial navigation.
- Redesigning DeckLink. The layout and design contract stay the same.
- Supporting Windows/macOS as shipping targets during the port; Linux first.
