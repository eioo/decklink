# Phase 0–1 — foundation and backend without Tauri

## Phase 0 — branch, workspace and runnable Rune window

- [ ] Create the branch: `git switch master && git switch -c rune`.
- [ ] Move the crate: `git mv src-tauri crates/decklink`.
- [ ] Add a root workspace `Cargo.toml` with `members = ["crates/decklink"]`,
      `resolver = "3"` and the Rune patches from Rune’s root manifest.
- [ ] Pin Rune to a `dev` rev. Start with the local reference revision:
      `2c6764ffb503a59d28bcd64191d766c27aa29cee`. Add `rune` and `rune-kit`
      dependencies and the five `[patch.crates-io]` entries
      (`winit`, `sctk-adwaita`, `parley_engine`, `wgpu-hal`, `naga`).
- [ ] Enable Rune’s `native-file-dialog` feature.
- [ ] Remove `tauri`, `tauri-build` and `tauri-plugin-dialog` from the crate
      manifest; delete `build.rs`, `tauri.conf.json`, `capabilities/`, `gen/`
      and Tauri-specific icons until the packaging slice.
- [ ] Keep `icons/` artwork for the final bundle; move it to a neutral path
      (for example `assets/icons/`) when packaging changes.
- [ ] Add `src/main.rs` with `AppSpec::new("DeckLink", (1280.0, 800.0), init, view)`,
      `min_size(960.0, 600.0)` and a placeholder root.
- [ ] Configure the window:
      transparent, borderless/own-frame, resizable, 12px root radius,
      56px titlebar band and `.window_drag()` on the empty header area.
      Prefer `Titlebar::new(56.0).controls(false).own_frame(true)` plus
      `Tx::minimize`, `Tx::toggle_maximized`, `Tx::close_window`.
- [ ] Add `ui/theme.rs` with every token from `DESIGN.md` / `src/styles.css`:
      window, surface, raised, sunken, line, line-subtle, line-hover, fg,
      fg-muted, fg-faint, accent, accent-hover, accent-pressed, accent-ink,
      success, warning, danger, focus, cover-1…6.
- [ ] Add typography helpers for page/library/inspector/section/dialog/card/
      body/compact/metadata/label sizes, weights, line heights and tracking.
- [ ] Add spacing/radius helpers: 4px base, 6px default radius, 8px cards/dialogs,
      12px window, 40px controls, 36px compact controls, 44px rail/status rail.
- [ ] Register system UI and mono families:
      `system-ui, "Noto Sans", "Cantarell", "Segoe UI", sans-serif` and the
      system monospace stack. Do not depend on bundled Inter as the visual font.
- [ ] Add `ui/icons.rs` with the 26 icons currently imported from `lucide-react`
      as embedded SVG `Icon` constants, drawn at 1.8px stroke, 18px controls and
      24px rail.
- [ ] Add `ui/components/` placeholders for the shared primitives in
      [`component-map.md`](component-map.md).
- [ ] Add a `--scene`/headless smoke scene that renders the shell at 1280×800 and
      960×600 and writes PNG/tree output.

**Exit criteria**

- [ ] `cargo run -p decklink` opens a native responsive window with the correct
      ground, rounded corners, header band, rail and empty content.
- [ ] No JS process, webview or Tauri runtime is involved.
- [ ] `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` pass.

## Phase 1 — services, paths and async bridge

The backend modules stay; only the boundary changes.

- [ ] Add `AppPaths` (config/data/cache dirs) built once at startup.
      Resolve `com.eioo.decklink` so existing Tauri user data keeps working.
- [ ] Replace every `AppHandle` parameter in `commands/` with `&AppPaths`
      or `&AppServices`; remove `tauri::Manager`, `tauri::State`,
      `tauri::async_runtime` and every `#[tauri::command]`.
- [ ] Rename `commands/` to `services/` and group methods by capability:
      app info, library, discovery, steam, artwork, catalog, offline import.
- [ ] Keep validation where it is today: canonical paths, scan-root identity,
      Steam targets, artwork URLs/providers, confirmation flags.
- [ ] Add `AppServices`:
      - shared state: `DiscoveryState`, `ArtworkState`, `CatalogState`,
        `OfflineImportState`;
      - one tokio runtime for async backend work;
      - a request/result bridge that posts `AppHandle::update` or wakes `poll`.
- [ ] Keep the existing scan worker thread. UI reads `ScanJobView` from `poll`
      every 500 ms; cancellation stays an atomic flag.
- [ ] Keep catalog progress polling at 350 ms from `poll` while refreshing.
- [ ] Keep Steam live-status refresh at 45 s and on window focus.
- [ ] Replace Tauri folder/executable pickers with `Tx::open_folder` and
      `Tx::open_file` (`FileDialogOptions`, `.filter(..)` for executables).
- [ ] Replace Tauri localStorage for library view preferences with a versioned
      settings file under `AppPaths::config` (view, density, sort). Keep defaults
      and tolerant parsing.
- [ ] Port `src/lib/ipc/normalize.ts` rules into Rust where the wire shape needed
      normalization (camelCase and legacy account IDs). Prefer making the service
      return the final typed value once.
- [ ] Port `src/lib/ipc/mock*.ts`, `src/test/fixtures/` and
      `src/lib/ipc/mockArtwork.ts` into a Rust fixture module for headless scenes
      and UI tests. Do not ship fixtures in release behaviour paths.
- [ ] Delete browser-only branches (`isTauri`, preview API promises, mock API
      selection).
- [ ] Add an `ArtworkImageService`:
      - reqwest client with timeout and byte cap;
      - URL allowlist / provider validation reused from the artwork backend;
      - in-flight request coalescing;
      - barely-decoded LRU bounded by decoded pixels, not encoded bytes;
      - `ImageCache::load_scaled` for thumbnails and `load` for full images;
      - redraw wake-up through the `ImageCache` waker;
      - explicit loading/error states for cover and gallery placeholders.
- [ ] Add Rust formatting helpers for the UI-only `Intl` uses:
      counts/bytes (grouping), catalog checked time, import-backup local time,
      discovery scanned time, release year.

**Exit criteria**

- [ ] Backend tests pass without Tauri: `cargo test -p decklink`.
- [ ] Services expose every operation from `src/lib/ipc/contract.ts` with typed
      Rust inputs/outputs.
- [ ] No `tauri` symbol remains in `crates/decklink/src`.
- [ ] The app still opens and can call `list_library`, `list_scan_roots`,
      `get_steam_live_status`, `steam_catalog_status` and app info from a scene.
- [ ] A folder picker and an executable picker work through Rune on Linux.
