# Phase 0–1 — foundation and backend without Tauri

Status: completed. The layout uses `crates/decklink/src/lib.rs` for the Rune
`AppSpec` and `crates/decklink/src/ui/components.rs` for shared controls.

## Phase 0 — branch, workspace and runnable Rune window

- [x] Create the branch: `git switch master && git switch -c rune`.
- [x] Move the crate: `git mv src-tauri crates/decklink`.
- [x] Add a root workspace `Cargo.toml` with `members = ["crates/decklink"]`,
      `resolver = "3"` and the Rune patches from Rune’s root manifest.
- [x] Pin Rune to a `dev` rev: `2c6764ffb503a59d28bcd64191d766c27aa29cee`.
      Add the `rune` dependency and the five `[patch.crates-io]` entries
      (`winit`, `sctk-adwaita`, `parley_engine`, `wgpu-hal`, `naga`). `rune-kit`
      was not needed; shared controls are built on Rune primitives.
- [x] Enable Rune’s `native-file-dialog` feature.
- [x] Remove `tauri`, `tauri-build` and `tauri-plugin-dialog` from the crate
      manifest; delete `build.rs`, `tauri.conf.json`, `capabilities/`, `gen/`
      and Tauri-specific icons until the packaging slice.
- [x] Keep the icon artwork for the final bundle under `assets/app-icons/`.
- [x] Add `src/main.rs` with `AppSpec::new("DeckLink", (1280.0, 800.0), init, view)`,
      `min_size(960.0, 600.0)` and a placeholder root.
- [x] Configure the window:
      transparent, borderless/own-frame, resizable, 12px root radius,
      56px titlebar band and `.window_drag()` on the empty header area.
      Prefer `Titlebar::new(56.0).controls(false).own_frame(true)` plus
      `Tx::minimize`, `Tx::toggle_maximized`, `Tx::close_window`.
- [x] Add `ui/theme.rs` with every token from `DESIGN.md`:
      window, surface, raised, sunken, line, line-subtle, line-hover, fg,
      fg-muted, fg-faint, accent, accent-hover, accent-pressed, accent-ink,
      success, warning, danger, focus, cover-1…6.
- [x] Add typography helpers for page/library/inspector/section/dialog/card/
      body/compact/metadata/label sizes, weights, line heights and tracking.
- [x] Add spacing/radius helpers: 4px base, 6px default radius, 8px cards/dialogs,
      12px window, 40px controls, 36px compact controls, 44px rail/status rail.
- [x] Register system UI and mono families:
      `system-ui, "Noto Sans", "Cantarell", "Segoe UI", sans-serif` and the
      system monospace stack. Do not depend on bundled Inter as the visual font.
- [x] Add `ui/icons.rs` with embedded inline SVG `Icon` constants drawn on
      the 1.8px stroke grid, 18px controls and 24px rail.
- [x] Add `ui/components.rs` shared controls for the primitives in
      [`component-map.md`](component-map.md).
- [x] Add a `--scene`/headless smoke scene that renders the shell at 1280×800 and
      960×600 and writes PNG/tree output.

**Exit criteria**

- [x] `cargo run -p decklink` opens a native responsive window with the correct
      ground, rounded corners, header band, rail and empty content.
- [x] No JS process, webview or Tauri runtime is involved.
- [x] `cargo fmt --all -- --check` and
      `cargo clippy --locked --all-targets -- -D warnings` pass.

## Phase 1 — services, paths and async bridge

The backend modules stay; only the boundary changes.

- [x] Add `AppPaths` (config/data/cache dirs) built once at startup.
      Resolve `com.eioo.decklink` so existing Tauri user data keeps working.
- [x] Replace the Tauri command boundary with typed service functions in
      `services/`; remove `tauri::Manager`, `tauri::State`,
      `tauri::async_runtime` and every `#[tauri::command]`.
- [x] Rename `commands/` to `services/` and group methods by capability:
      app info, library, discovery, steam, artwork, catalog, offline import.
- [x] Keep validation where it is today: canonical paths, scan-root identity,
      Steam targets, artwork URLs/providers, confirmation flags.
- [x] Add `AppContext` (aliased as the service-layer `AppHandle = Arc<AppContext>`):
      - `AppPaths` plus shared state: `DiscoveryState`, `ArtworkState`,
        `CatalogState`, `OfflineImportState`;
      - one tokio runtime and shared `reqwest` client for async backend work;
      - `Load<T>`/`Latest<T>` and `StreamJob` for latest-value and streaming
        background results, with Rune wakers or `AppHandle::update` delivering
        changes to `poll`.
- [x] Keep the existing scan worker thread. UI reads `ScanJobView` from `poll`
      every 500 ms; cancellation stays an atomic flag.
- [x] Keep catalog progress polling at 350 ms from `poll` while refreshing.
- [x] Keep Steam live-status refresh at 45 s and on window focus.
- [x] Replace Tauri folder/executable pickers with `Tx::open_folder` and
      `Tx::open_file` (`FileDialogOptions`, `.filter(..)` for executables).
- [x] Replace Tauri localStorage for library view preferences with a versioned
      settings file under `AppPaths::config` (view, density, sort). Keep defaults
      and tolerant parsing.
- [x] Keep typed Rust inputs/outputs at the service boundary, including
      normalized account IDs and camelCase wire fields where the UI consumes
      them.
- [x] Port the legacy fixtures into `app/sample.rs` for headless scenes and UI
      tests. Do not ship fixtures in release behaviour paths.
- [x] Delete browser-only branches (`isTauri`, preview API promises, mock API
      selection).
- [x] Add app-owned artwork image loading:
      - reqwest client with timeout and byte cap, no redirects;
      - URL allowlist / provider validation reused from the artwork backend;
      - in-flight request deduplication and bounded image counts;
      - disposable disk cover cache in `artwork/cover_cache.rs`;
      - `ImageCache::load_scaled` for thumbnails and `load` for full images;
      - redraw wake-up through the `ImageCache` waker;
      - explicit loading/error states for cover and gallery placeholders.
- [x] Add Rust formatting helpers for the UI-only `Intl` uses:
      counts/bytes (grouping), catalog checked time, import-backup local time,
      discovery scanned time, release year.

**Exit criteria**

- [x] Backend tests pass without Tauri: `cargo test -p decklink`.
- [x] Services expose every operation from the legacy IPC contract with typed
      Rust inputs/outputs.
- [x] No `tauri` symbol remains in `crates/decklink/src`.
- [x] The app still opens and can call `list_library`, `list_scan_roots`,
      `get_steam_live_status`, `steam_catalog_status` and app info from a scene.
- [x] A folder picker and an executable picker work through Rune on Linux.
