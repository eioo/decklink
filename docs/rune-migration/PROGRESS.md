# Progress tracker

Update this file at the end of each work session. Keep it short; details live in
the phase files.

## Milestones

- [x] M0 — native Rune window opens; no Tauri/React in the run path.
- [x] M1 — backend services callable from Rune; no `tauri` symbols.
- [x] M2 — read-only library usable at 1280×800 and 960×600.
- [ ] M3 — inspector and artwork flows usable.
- [ ] M4 — live and offline import usable; settings and report usable.
- [ ] M5 — tests, CI, AppImage and docs mostly complete; Steam Deck hardware verification remains.

## Phase status

| Phase | File | Status |
| --- | --- | --- |
| 0 — branch + skeleton | [`01-foundation.md`](01-foundation.md) | Done |
| 1 — backend without Tauri | [`01-foundation.md`](01-foundation.md) | Done |
| 2 — read-only library | [`02-read-only-library.md`](02-read-only-library.md) | Done |
| 3 — inspector + artwork | [`03-inspector-artwork.md`](03-inspector-artwork.md) | In progress |
| 4 — import + settings | [`04-import-settings.md`](04-import-settings.md) | In progress |
| 5 — parity + packaging | [`05-parity-packaging.md`](05-parity-packaging.md) | In progress; hardware checks remain |

## Done in the first slice

- Root Cargo workspace and `crates/decklink`; no Bun manifest or Tauri crate.
- Rune pinned to `2c6764ffb503a59d28bcd64191d766c27aa29cee` with the four required
  `[patch.crates-io]` forks.
- Native frameless translucent window, custom 56px drag header, 40×40 window
  controls, 12px window radius, 56px rail and responsive 48px mobile nav.
- Backend moved from `src-tauri/src` to `crates/decklink/src`; Tauri command
  attributes, `AppHandle`, paths and async-runtime calls replaced by
  `services::context`.
- Same Linux paths as Tauri (`~/.config|.local/share|.cache/com.eioo.decklink`).
- Library reads the real cached/merged snapshot, approved roots and live Steam
  status; startup scan runs and progress polls from `AppSpec::poll`.
- Search, empty/loading/error states, fallback covers and 5/4-column grid.
- Installation grouping, title/status sorting, status filters, list mode, compact /
  normal / large density, persisted view preferences.
- Selection mode with 28px card checkboxes, accent outlines, keyboard activation
  and a 64px selection footer.
- Saved-artwork covers: validated URLs, no redirects, 20s timeout, 8 MiB cap,
  four concurrent fetches, 256-image bound, decoded through Rune `ImageCache`.
- Right-hand 328px inspector above the shelf: hero, editable display name,
  draft launch-settings disclosure (executable, working directory, launch
  arguments), Windows compatibility select, collapsible detection details and a
  dirty footer with discard prompt. Launch-target switching uses a native picker
  and persists through `update_installation`; compatibility tools load in the
  background and keep a removed saved tool visible as `Saved (id)`.
- Virtualized shelf with `El::virtual_grid` and `El::virtual_rows`, one viewport
  of overscan and a cached group list keyed by library revision, query, filter
  and sort; a 500-game headless test keeps the mounted window below 80 cards.
- Settings screen at a centered 768px column with Steam target detection,
  explicit account confirmation, scan-root add/remove through the native folder
  picker, manual executable setup through the native file picker, Steam catalog
  status/refresh with byte progress, and read-only diagnostics.
- The Library empty state opens Settings, and manually added executables remain
  visible without an approved scan root.
- Artwork panel and saved-artwork dialog: live count/provider, `Use official
  artwork` through the configured provider, bounded gallery loaded with
  `ImageCache`, and local-only deletion with close guards.
- Steam match chooser: 480px modal, search, up to five candidates, confirmed
  match persistence and optional DeckLink display-name update. Official artwork
  retries once after confirmation.
- Artwork Settings: official-source select, keyring/file/session status,
  password-style key entry with Save/Test/Replace/Clear and file-fallback
  warning. Saved keys are never echoed.
- SteamGridDB artwork picker: 672px dialog, debounced match search with stale
  result fencing, confirmed-match row, five category tabs, bounded 24-image
  galleries, per-category retry, selection, save and clear. Search, Escape,
  close and save restore focus to `Use SteamGridDB`.
- Inspector existing-shortcut row from live shortcut matches, plus manual
  removal with explicit confirmation and the existing candidate override
  service.
- Single-game import review: live/offline status with capability checks,
  executable duplicate updates, name conflicts, offline plan warnings, saved
  artwork application, library refresh and a 640px modal that blocks closing
  while writing.
- Header batch import: `Review import` uses selected games in selection mode and
  eligible shown games in browse mode. The 640px review lists every game,
  pre-checks live duplicates and name or in-batch conflicts, plans one offline
  `shortcuts.vdf` transaction, and runs live writes one game at a time with a
  progress bar, per-row outcomes, deduplicated warnings, a batch summary and
  `Check again` after a blocked or failed run. Imported games are marked
  `In Steam`, removed from the selection and followed by a library refresh.
- Header bulk official artwork: a 480px scope confirmation offers selected games,
  games without saved artwork and all games, ignoring search and filters. The
  apply pass runs one game at a time with a progress bar and per-row saved,
  needs-match and failed states. `Review match` opens the game in the inspector
  and reuses the Steam match chooser. Saved portraits refresh in the Library;
  nothing is written to Steam.
- Close/reopen batch import: when Steam is running but live writes are
  unavailable, the batch review offers an inline-confirmed graceful close,
  plans and applies the offline transaction, and reopens Steam only if DeckLink
  stopped it. Planning or write failures still trigger the reopen. The status
  block distinguishes closing, planning offline, importing and reopening.
- Match and saved-artwork dialogs restore focus to their inspector actions; the
  display name briefly gains an accent border after a confirmed Steam rename,
  suppressed under reduced motion.
- Gamepad support uses gilrs on a dedicated worker thread. A connected
  controller adds a contextual 44px hint band with Steam Deck button glyphs;
  D-pad and left stick move focus geometrically, A confirms, B backs out, X
  toggles selection, L1/R1 cycle the shelf filter and Start focuses the sidebar
  for screen switching. Controller hardware verification is still pending.
- The catalog bootstraps from the prepared cache on launch, refreshes stale
  snapshots in the background, polls phases every 350 ms without blocking the
  library, and reports download percentage or received bytes with `Retry
  catalog` on failure.
- Selection mode uses one stable header toggle; exiting from the header, footer
  or Escape clears the selection and restores focus to it.
- The discovery report opens from the toolbar shield or the inspector detection
  link, scrolls to the top, shows installation/target confidence, identity,
  shortcuts, evidence and debug JSON, and closes with focus return. Installation
  decisions edit title, local App ID, SteamGridDB identity, confirmed state and
  preferred/alternative/ignored targets; `Save decisions` uses the existing
  update service and `Validate with PICS` uses the identity validation service.
- The Library status rail keeps notices and warnings beside each other, splits
  scan counts out of the live announcement, and keeps catalog progress within
  the 960px layout. Scan completion, cancellation and failure have distinct
  notices, and the live Steam status refreshes every 45 seconds and on focus.
  Tab traversal is covered for the Library and report.
- Settings lists offline-import backups with status, target path, damaged-journal
  errors, inline restore confirmation and restored-row disabling. Diagnostics use
  a two-column definition grid; the import-limits notice sits at the bottom.
- Headless scenes cover a keyboard skip link, loading, cached, scanning,
  empty-root, empty-result, hidden-selection, scan-error and library-error
  states. Selection offers select/deselect shown, deselect all, a hidden count
  and `Show all`. Library, scan and root failures show inline error banners with
  retry, while the 44px status rail keeps a concise danger status.
- `cargo test -p decklink`: 388 passed, 8 ignored; workspace 389 passed, 8 ignored.

## Remaining in Phase 2

- None.

## Next in Phase 3

- Hardware verification of PICS validation against a live Steam account.

## Decisions

- [x] Rune dependency source confirmed: git rev
      `2c6764ffb503a59d28bcd64191d766c27aa29cee`.
- [x] Crate layout confirmed: single `crates/decklink` crate for now; extract
      `decklink-core` only when navigation demands it.
- [ ] rune-kit reuse confirmed.
- [ ] Linux window chrome approach confirmed on hardware.
- [x] Artwork cache strategy confirmed: app-side fetch and decode, validated
      saved URLs only, no redirects, bounded bytes and image count.

## Current blockers

None in implementation. Remaining work is hardware verification of PICS
validation, live/offline Steam writes, close/reopen process control and backup
restore. The SteamGridDB picker, its Settings, official Steam
artwork, bulk official artwork, saved-artwork viewing, report decision editing,
single-game and batch import and Settings backup restore are implemented.

## Verification log

| Date | Commit | Check | Result |
| --- | --- | --- | --- |
| 2026-12-11 | 79d1f52 | `cargo check -p decklink` | Pass |
| 2026-12-11 | 79d1f52 | `cargo clippy -p decklink --all-targets -- -D warnings` | Pass |
| 2026-12-11 | 79d1f52 | `cargo test -p decklink` | 371 passed, 8 ignored |
| 2026-12-11 | 79d1f52 | Headless snapshots at 1280×800 and 960×600 | 5 and 4 covers; grid, list, selection, covers, inspector, shortcut row, artwork panel, Steam match, saved artwork, SteamGridDB picker, name highlight, catalog progress/error, library warning + notice + catalog, skip link, loading, empty roots, no results, hidden selection, scanning and scan error, library error with retry banners, report/evidence/report grid, import review, batch import, bulk artwork scope/results, settings backups/restore confirmation, diagnostics and import notice |
| 2026-12-11 | 1478c38 | `cargo check -p decklink` | Pass |
| 2026-12-11 | 1478c38 | `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| 2026-12-11 | 1478c38 | `cargo test --workspace` | 383 passed, 8 ignored |
| 2026-12-11 | 1478c38 | Headless snapshots at 1280×800 and 960×600 | import and batch reviews, import close action, batch close action; library and remaining scenes unchanged |
| 2026-12-12 | bdffb3e | `cargo check -p decklink` | Pass |
| 2026-12-12 | bdffb3e | `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| 2026-12-12 | bdffb3e | `cargo test --workspace` | 388 passed, 8 ignored |
| 2026-12-12 | bdffb3e | Headless snapshots at 1280×800 and 960×600 | live-ready batch, live-running batch progress, partial/failed batch results, bulk artwork progress, backup restore confirmation and reduced-motion batch/bulk commits |

