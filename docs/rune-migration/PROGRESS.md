# Progress tracker

Status: migration implementation and automated verification complete on the
`rune` branch. Remaining work is hardware verification on a Steam Deck / real
Steam profile. Current setup and checks are documented in
[`docs/DEVELOPMENT.md`](../DEVELOPMENT.md); this file records migration progress.

## Milestones

- [x] M0 — native Rune window opens; no Tauri/React in the run path.
- [x] M1 — backend services callable from Rune; no `tauri` symbols.
- [x] M2 — read-only library usable at 1280×800 and 960×600.
- [x] M3 — inspector, identity editing and artwork flows usable.
- [x] M4 — live/offline import review, settings and backups usable.
- [x] M5 — automated tests, CI, AppImage workflow, docs and deletion complete.
- [ ] M6 — Steam Deck hardware verification: controller, live/offline writes,
      PICS validation, close/reopen and packaged AppImage.

## Phase status

| Phase | File | Status |
| --- | --- | --- |
| 0 — branch + skeleton | [`01-foundation.md`](01-foundation.md) | Done |
| 1 — backend without Tauri | [`01-foundation.md`](01-foundation.md) | Done |
| 2 — read-only library | [`02-read-only-library.md`](02-read-only-library.md) | Done |
| 3 — inspector + artwork | [`03-inspector-artwork.md`](03-inspector-artwork.md) | Done |
| 4 — import + settings | [`04-import-settings.md`](04-import-settings.md) | Done |
| 5 — parity + packaging | [`05-parity-packaging.md`](05-parity-packaging.md) | Done automated; hardware checks remain |

## Implemented

- Root Cargo workspace and `crates/decklink`; no Bun manifest, JS toolchain or
  Tauri crate.
- Rune pinned to `2c6764ffb503a59d28bcd64191d766c27aa29cee` with the required
  `[patch.crates-io]` forks.
- Native frameless translucent window, custom 56px drag header, 40×40 window
  controls, 12px window radius, 56px rail and responsive 48px mobile nav.
- Backend moved from `src-tauri/src` to `crates/decklink/src`; Tauri command
  attributes, `AppHandle`, paths and async-runtime calls replaced by typed
  service functions.
- Same Linux paths (`~/.config|.local/share|.cache/com.eioo.decklink`).
- Library reads the real cached/merged snapshot, approved roots and live Steam
  status; startup scan runs and progress polls from `AppSpec::poll`.
- Search, empty/loading/error states, fallback covers, status rail and 5/4-column
  grid; toolbar includes `Missing artwork` and `Needs sync` toggles.
- Installation grouping, title/status sorting, status filters, list mode, compact
  / normal / large density and persisted view preferences.
- Selection mode with 28px card checkboxes, accent outlines, keyboard activation
  and a 64px selection footer.
- Saved-artwork covers: validated URLs, no redirects, 20s timeout, 8 MiB cap,
  four concurrent fetches, 256-image bound, decoded through Rune's image cache.
- Right-hand 328px overlay inspector: portrait cover hero, editable display name,
  draft launch settings, Windows compatibility select, collapsible detection
  details and identity editor, dirty footer with discard prompt and manual
  removal confirmation. Installation decisions edit title, local App ID,
  SteamGridDB identity and preferred/alternative/ignored targets in the
  inspector; `Validate with PICS` checks the drafted App ID. The earlier
  discovery report was removed in favour of this inspector editor.
- Virtualized shelf with Rune virtual grid/rows, one viewport of overscan and a
  cached group list keyed by library revision, query, filter and sort.
- Settings screen at a centered 768px column with Steam target detection,
  explicit account confirmation, scan-root add/remove, manual executable setup,
  Steam catalog status/refresh, artwork source and credentials, offline-import
  backups, diagnostics and import notice.
- Artwork panel and saved-artwork dialog: live count/provider, official artwork,
  bounded gallery, read-only adaptive preview dialog and local-only deletion.
- Steam match chooser: 480px modal, search, up to five candidates, confirmed
  match persistence and optional DeckLink display-name update.
- Artwork Settings: official-source select, keyring/file/session status,
  password-style key entry with Save/Test/Replace/Clear and file-fallback
  warning. Saved keys are never echoed.
- SteamGridDB artwork picker: 672px dialog, debounced match search with stale
  result fencing, confirmed-match row, five category tabs, bounded 24-image
  galleries, per-category retry, selection, save and clear.
- Inspector existing-shortcut row from live shortcut matches, plus manual
  removal with explicit confirmation.
- Single-game import review and header batch import: live/offline status,
  capability checks, duplicate updates, name conflicts, offline plan warnings,
  saved artwork application, library refresh, progress bar, per-row outcomes,
  deduplicated warnings, `Check again` and close protection while writing.
- Close/reopen batch import: graceful close, offline plan/apply, and reopen only
  if DeckLink stopped Steam; failures still trigger reopen. Nothing force-kills
  Steam.
- Header bulk official artwork: 480px scope confirmation (selected, missing,
  all), then 560px results with progress, saved/needs-match/failed rows and
  `Review match` opening the inspector match chooser.
- Gamepad support uses gilrs on a dedicated worker thread. A connected
  controller adds a contextual 44px hint band with Steam Deck button glyphs;
  D-pad/left stick move focus, A confirms, B backs out, X toggles selection,
  L1/R1 cycle the shelf filter and Menu focuses the sidebar. Headless runs skip
  the gamepad worker.
- Catalog bootstraps from the prepared cache, refreshes stale snapshots in the
  background, polls phases without blocking the library and reports download
  progress with `Retry catalog` on failure.
- Library status rail keeps notices, warnings and catalog progress beside each
  other; live Steam status refreshes every 45 seconds and on focus.
- Headless scenes cover keyboard skip link, loading, cached, scanning, empty,
  no-result, hidden-selection, error and gamepad states, inspector, artwork,
  picker, match, bulk artwork, import, batch import, settings and backup
  confirmation. Scene fixtures use fictional game titles and App IDs.
- Settings backup restore lists status, target path, damaged-journal errors,
  inline confirmation and restored-row disabling.
- Rust CI runs formatting, clippy, tests and build; the release workflow builds
  the release binary and AppImage with a cached, retried tool download; the
  catalog workflow remains independent.

## Remaining

- Steam Deck hardware verification: controller hint band and spatial navigation,
  live/offline Steam writes on a disposable profile, PICS validation, graceful
  close/reopen process control, backup restore with a real Steam client, and a
  clean AppImage launch.

## Decisions

- [x] Rune dependency source confirmed: git rev
      `2c6764ffb503a59d28bcd64191d766c27aa29cee`.
- [x] Crate layout confirmed: single `crates/decklink` crate; extract
      `decklink-core` only if navigation demands it.
- [x] Shared components built directly on Rune primitives in
      `crates/decklink/src/ui/components.rs`; rune-kit is not a dependency.
- [x] Linux window chrome implemented with app-drawn controls and
      `Titlebar::new(56.0).controls(false).own_frame(true)`; hardware check remains.
- [x] Artwork cache strategy confirmed: app-side fetch and decode, validated
      saved URLs only, no redirects, bounded bytes and image count.

## Verification log

Automated verification commands are in [`docs/DEVELOPMENT.md`](../DEVELOPMENT.md).
The last full local run passed `cargo fmt --all -- --check`,
`cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` and
`cargo build --locked`, with headless snapshots checked at 1280×800 and 960×600.
Ignored live Steam and network tests were not run.
