# Phase 5 — parity, tests, packaging and deletion

## Test strategy

The React tests are not ported one-for-one. Split them by what they prove.

### Pure Rust logic tests

Port these TypeScript modules and their tests to Rust unit tests next to the
implementation:

- [ ] `libraryFilters`, `libraryGroups` (search, filters, sort, auxiliary).
- [ ] `libraryViewPreferences` (tolerant parse, defaults, persistence).
- [ ] `duplicates`, `draft`, `outcomes`, `batchSummary`.
- [ ] `identity` / `executableKey` and identity-key fixture.
- [ ] `libraryPresentation` (status label/tone/description, kind labels).
- [ ] `coverFallback` (stable title hash, six tones).
- [ ] `catalogFormat` (byte formatting, received/total text).
- [ ] `artworkPickerState`, `artworkPresentation` (aspect, grid, fit, year).
- [ ] `normalize` and wire-shape rules.
- [ ] `errorMessage` equivalents.
- [ ] Import review readiness and duplicate state derivation.
- [ ] Artwork search cache/request fencing.
- [ ] Any new `Layout` breakpoint helper.

### Rune headless UI tests

Use `Runtime::new(...)` / `App::headless_runtime` and the existing Rune testing
surface. Prefer key-based queries.

- [ ] `App` shell: header status labels, nav switching, mobile nav threshold.
- [ ] Dialog/menu: focus trap, Escape, focus return, click outside.
- [ ] Library browsing: load, scan, filter, sort, density, empty/error states.
- [ ] Library editing: dirty form, discard prompt, save, compatibility, target.
- [ ] Library import: review, duplicate states, progress, failure, retry.
- [ ] Live scan: start/cancel/completed partial results.
- [ ] Selection: selectable-only, hidden count, select shown, clear.
- [ ] Artwork: picker categories, choice/save/clear, match chooser, saved dialog.
- [ ] Bulk artwork: scope, row states, retry, nested picker return.
- [ ] Settings: target confirmation, roots, catalog, credentials, backups.
- [ ] Discovery report: layout, save, PICS validation, report link.
- [ ] Accessibility: roles, names, checked/selected/expanded states, live
      announcements.
- [ ] Keyboard: Return on buttons, Escape, Tab order, focus return.
- [ ] Reduced motion scenes.

### Scenes and visual snapshots

- [ ] Add named scenes for every dialog/state above and render:
      - 1280×800;
      - 960×600;
      - reduced motion.
- [ ] Keep snapshots as evidence, not pixel-perfect gates. Compare layout bounds
      and key geometry: header 56px, rail 56px, card min widths, cover count,
      inspector 328px, footer 64px, 40px controls.
- [ ] Verify no offscreen/clipped controls at 960×600 and that the toolbar wraps.
- [ ] Add a headless smoke test that runs with no display server.

### Backend tests

- [ ] Keep all existing Rust tests.
- [ ] Update tests that referenced `AppHandle` to use `AppPaths` temp dirs.
- [ ] Keep live/offline Steam write tests ignored and named. Never run write tests
      without explicit approval and a disposable profile.
- [ ] Add tests for the image service: URL validation, byte cap, LRU eviction,
      coalescing, decode failure and stale result fencing.

## CI

- [ ] Replace the Bun frontend job with one Rust job on Ubuntu 24.04.
- [ ] Install only what Rune needs: build-essential, pkg-config, libudev-dev,
      libxkbcommon0, libwayland-client0, libxkbcommon-x11-0,
      mesa-vulkan-drivers and the headers needed by the backend. Remove
      WebKitGTK, libxdo and appindicator packages unless still required.
- [ ] Run:
      - `cargo fmt --all --check`
      - `cargo clippy --workspace --all-targets -- -D warnings`
      - `cargo test --workspace`
      - `cargo check --workspace`
- [ ] Cache Cargo registry/git and `target`.
- [ ] Keep the catalog publish workflow; it does not use the app UI.
- [ ] Add a headless snapshot job or run snapshots inside the test job.

## Release and packaging

- [ ] Replace `bun tauri build --bundles appimage` with a cargo release build.
- [ ] Build `cargo build --release -p decklink`.
- [ ] Assemble an AppImage:
      - binary;
      - `.desktop` entry with `com.eioo.decklink` app id and icon;
      - 256/512px icon from the existing artwork;
      - runtime libraries not guaranteed on SteamOS, via linuxdeploy or an
        explicit AppDir recipe;
      - `bundleMediaFramework: false` equivalent is irrelevant after removing
        WebKit.
- [ ] Verify the binary starts without a display for headless tests.
- [ ] Verify a clean AppImage on Steam Deck Desktop Mode:
      - Vulkan adapter present;
      - window transparency and 12px corners;
      - drag, resize, minimize, maximize, close;
      - folder/executable pickers;
      - 1280×800 layout;
      - Steam live and offline import on a disposable profile.
- [ ] Keep the release tag/version source in the workspace manifest instead of
      `tauri.conf.json`.

## Deletion checklist

Only after parity is demonstrated:

- [ ] Delete `src/` (React app, tests, assets copied to Rune assets).
- [ ] Delete `package.json`, `bun.lock`, `node_modules/` references,
      `vite.config.ts`, `index.html`, `tsconfig*.json`, `.oxlintrc.json`,
      `.oxfmtrc.json`, `dist/`.
- [ ] Delete `tailwindcss` and `@tailwindcss/vite` from dependencies.
- [ ] Delete `src-tauri/tauri.conf.json`, `capabilities/`, `gen/` and
      `build.rs`.
- [ ] Remove `src-tauri` naming and docs references; update
      `docs/ARCHITECTURE.md`, `docs/DEVELOPMENT.md`, `README.md`, `AGENTS.md`
      and `DESIGN.md` code paths.
- [ ] Move the design token source of truth note in `DESIGN.md` from
      `src/styles.css` to `crates/decklink/src/ui/theme.rs`.
- [ ] Remove Bun from CI and release workflows.
- [ ] Remove Tauri prerequisites from development docs.
- [ ] Confirm no JS runtime, `node`, `bun` or webview dependency remains in the
      dependency graph (`cargo tree`).

## Final acceptance

- [ ] `cargo tree -p decklink | grep -E 'tauri|wry|webkit'` is empty.
- [ ] `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
      `cargo test --workspace` pass.
- [ ] The app opens, browses, edits, imports and restores on a clean profile.
- [ ] Live Steam import and offline import still require confirmation.
- [ ] Unknown shortcut fields and unrelated artwork are preserved.
- [ ] 1280×800 and 960×600 layouts, keyboard, mouse, touch and reduced motion
      checks are recorded.
- [ ] Documentation distinguishes automated, mock and hardware verification.
