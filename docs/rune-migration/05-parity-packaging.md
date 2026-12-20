# Phase 5 — parity, tests, packaging and deletion

Status: completed for automated parity, CI, packaging and legacy deletion.
Steam Deck hardware verification of live/offline Steam writes, controller input
and a clean AppImage remains pending.

## Test strategy

The legacy React tests were not ported one-for-one. They were split by what they
prove.

### Pure Rust logic tests

- [x] Library filtering, grouping, search and sorting, plus the cached group
      index keyed by library revision, query, filter, sort and artwork state.
- [x] Library view preferences (tolerant parse, defaults, persistence).
- [x] Duplicates, installation identity editing, merge decisions, outcomes and
      batch summaries.
- [x] Identity / executable keys and discovery fixtures.
- [x] Game status label/tone/description (`Needs sync` beside `In Steam`,
      conflict, unavailable) and platform kind labels.
- [x] Cover fallback tone hash and cover-store deduplication/eviction.
- [x] Catalog formatting (byte formatting, phase labels, counts).
- [x] Artwork picker state, category MIME filters, `.ico` dimensions and
      year/presentation helpers.
- [x] URL, query, name and asset normalization rules.
- [x] Error-message equivalents and malformed-response handling.
- [x] Import review readiness and duplicate-state derivation.
- [x] Artwork search request fencing and client reuse.
- [x] Discovery layout and responsive breakpoint helpers.

### Rune headless UI tests

- [x] App shell: header, navigation switching, skip link and mobile nav threshold.
- [x] Dialog/menu: modal trap, Escape, focus return and click-outside scrim.
- [x] Library browsing: load, scan, search, filter, sort, density, empty,
      no-result, error, loading and scanning states.
- [x] Library editing: dirty draft, discard prompt, save, compatibility and
      target updates.
- [x] Library import: single and batch review, duplicate states, progress,
      failure, `Check again`, close/reopen and close protection.
- [x] Live scan: start/cancel/completed partial results.
- [x] Selection: selectable-only, hidden count, select shown, clear and footer.
- [x] Artwork: picker categories, choice/save/clear, match chooser, saved dialog
      and name-change highlight.
- [x] Bulk artwork: scope, row states, retry and nested picker return.
- [x] Settings: target confirmation, roots, manual executable, catalog,
      credentials and backup restore confirmation.
- [x] Inspector identity editor: layout, save, PICS validation and draft edits.
- [x] Accessibility: roles, names, checked/selected/expanded states, live
      announcements and focus rings.
- [x] Keyboard: Return on buttons, Escape, Tab order, directional focus and
      focus return.
- [x] Gamepad state and spatial-navigation tests, plus reduced-motion paths.

### Scenes and visual snapshots

- [x] Named scenes for the library, inspector, artwork, import, settings and
      backup states, including gamepad variants.
- [x] Headless snapshots render at 1280×800 and 960×600 with `--scale 1` so
      HiDPI desktops still produce logical-pixel output.
- [x] Snapshots are evidence, not pixel-perfect gates. Layout checks cover the
      56px header and rail, card widths, five/four cover counts, 328px inspector,
      44px status rail, 64px selection footer and 40px controls.
- [x] Verify no offscreen or clipped controls at 960×600 and that the toolbar
      wraps.
- [x] Headless runs work without a display server and skip spawning the gamepad
      worker so an attached controller cannot alter deterministic scenes.

### Backend tests

- [x] Keep all existing Rust tests.
- [x] Tests use `AppPaths` temporary directories instead of Tauri `AppHandle`.
- [x] Live/offline Steam write tests remain ignored and named. Never run write
      tests without explicit approval and a disposable profile.
- [x] Image service tests cover URL validation, byte caps, disk cache pruning
      and stale-entry removal, request coalescing/eviction, decode failures and
      stale-result fencing.

## CI

- [x] Replace the Bun frontend job with one Rust job on Ubuntu 24.04 in
      `.github/workflows/ci.yml`.
- [x] Install only what Rune and the backend need: build-essential, pkg-config,
      libfontconfig1-dev, libudev-dev, libasound2-dev, libvulkan-dev,
      libxkbcommon-dev, libwayland-dev and the X11/XCB development libraries.
      WebKitGTK, libxdo and appindicator packages are not required.
- [x] Run:
      - `cargo fmt --all -- --check`
      - `cargo clippy --locked --all-targets -- -D warnings`
      - `cargo test --locked`
      - `cargo build --locked`
- [x] Cache Cargo registry/git and `target` with `Swatinem/rust-cache`.
- [x] Keep the catalog publish workflow; it does not use the app UI.
- [x] CI triggers on pull requests, `master`, `rune` and manual dispatch.

## Release and packaging

- [x] Replace `bun tauri build --bundles appimage` with a cargo release build.
- [x] Build `cargo build --locked --release -p decklink`.
- [x] Assemble an explicit AppDir in `.github/workflows/release-appimage.yml`:
      - `target/release/decklink` binary;
      - `packaging/com.eioo.decklink.desktop` with the `com.eioo.decklink` app id;
      - 256px transparent icon from `assets/app-icons/transparent/256.png` as
        the hicolor icon, root icon and `.DirIcon`;
      - `AppRun` symlink and an `APPIMAGE_EXTRACT_AND_RUN=1` appimagetool run;
      - appimagetool downloaded to `~/.cache/decklink-appimagetool`, cached
        between runs and retried on transient download failures.
- [x] Keep the release tag/version source in the workspace manifest instead of
      `tauri.conf.json`; manual dispatch can pass a tag.
- [ ] Verify a clean AppImage on Steam Deck Desktop Mode:
      - Vulkan adapter present;
      - window transparency and 12px corners;
      - drag, resize, minimize, maximize, close;
      - folder/executable pickers;
      - 1280×800 layout;
      - Steam live and offline import on a disposable profile.
- [ ] Verify the binary starts without a display for headless tests on a clean
      machine (local headless runs pass).

## Deletion checklist

- [x] Delete `src/` (React app, tests, assets copied to Rune assets).
- [x] Delete `package.json`, `bun.lock`, `node_modules/` references,
      `vite.config.ts`, `index.html`, `tsconfig*.json`, `.oxlintrc.json`,
      `.oxfmtrc.json`, `dist/`.
- [x] Delete `tailwindcss` and `@tailwindcss/vite` from dependencies.
- [x] Delete `src-tauri/tauri.conf.json`, `capabilities/`, `gen/` and
      `build.rs`.
- [x] Remove `src-tauri` naming and docs references; update
      `docs/ARCHITECTURE.md`, `docs/DEVELOPMENT.md`, `README.md`, `AGENTS.md`
      and `DESIGN.md` code paths.
- [x] Move the design token source of truth note in `DESIGN.md` from
      `src/styles.css` to `crates/decklink/src/ui/theme.rs`.
- [x] Remove Bun from CI and release workflows.
- [x] Remove Tauri prerequisites from development docs.
- [x] Confirm no JS runtime, `node`, `bun` or webview dependency remains in the
      dependency graph (`cargo tree`).

## Final acceptance

- [x] `cargo tree -p decklink | grep -E 'tauri|wry|webkit'` is empty.
- [x] `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`,
      `cargo test --locked` and `cargo build --locked` pass.
- [ ] The app opens, browses, edits, imports and restores on a clean profile.
      Local scenes and automated tests pass; clean-profile Steam Deck verification
      is pending.
- [ ] Live Steam import and offline import still require confirmation.
      Confirmation paths are implemented and state-tested; live hardware
      verification is pending.
- [x] Unknown shortcut fields and unrelated artwork are preserved by backend
      tests and unchanged write paths.
- [x] 1280×800 and 960×600 layouts, keyboard, mouse, touch and reduced-motion
      checks are recorded in automated tests and headless scenes.
- [x] Documentation distinguishes automated, mock and hardware verification.
