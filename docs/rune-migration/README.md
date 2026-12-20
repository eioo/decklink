# DeckLink → Rune migration

Status: completed on the `rune` branch. The application is one native Rust
process using Rune, with no Bun, React, TypeScript, Vite, Tailwind, Tauri or
webview. Automated tests, headless scenes, Rust CI, the catalog workflow and the
AppImage release workflow are in place. Steam Deck hardware verification of
live/offline Steam writes, PICS validation, controller input and the packaged
AppImage remains pending.

Current implementation guidance lives in [`AGENTS.md`](../../AGENTS.md),
[`docs/DEVELOPMENT.md`](../DEVELOPMENT.md), [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md)
and [`DESIGN.md`](../../DESIGN.md). The phase files below are the completed
migration record; where an early plan mentions a discovery report or an overflow
menu, the implemented design replaced it with the inspector's identity editor
and the compact toolbar toggles described in `DESIGN.md`.

## Branch

The working branch is `rune`:

```sh
git switch rune
```

`master` remains the legacy Tauri/React reference implementation.

## Migration baseline

| Area | Before | Now |
| --- | --- | --- |
| React UI | `src/` — about 17.9k lines of TS/TSX | Deleted on `rune` |
| Rust backend | `src-tauri/src/` — about 26k lines | `crates/decklink/src`, no Tauri types |
| Tauri shell | `src-tauri/`, `tauri.conf.json`, capabilities, bundler | Deleted; Rune `AppSpec` entry point |
| JS toolchain | `package.json`, `bun.lock`, Vite, Tailwind, oxlint/oxfmt | Deleted |
| GitHub workflows | Bun frontend checks, Tauri AppImage build | Rust CI and cargo AppImage workflows |
| Rune checkout | `rune/` at `2c6764ffb503a59d28bcd64191d766c27aa29cee` | Excluded local reference; dependency pinned to the same rev |

Rune is a Rust crate, not an npm package. No JavaScript remains in the
application.

## Implemented layout

```text
Cargo.toml                      workspace root: members + Rune [patch.crates-io]
crates/decklink/
  Cargo.toml                    no tauri, tauri-build or plugin-dialog
  src/main.rs                   binary entry point
  src/lib.rs                    Rune AppSpec, window options, scenes, startup
  src/app/                      AppState, polling, scenes, overlays, feature state
  src/ui/
    theme.rs                    DESIGN.md tokens, typography and geometry
    icons.rs                    embedded inline SVG icons
    components.rs               shared DeckLink controls and status helpers
    header.rs, nav.rs, controller.rs, scroll.rs, popup_menu.rs
    library/                    header, toolbar, status rail, card, row, footer
    inspector/                  game details drawer and identity editor
    artwork/                    picker, match chooser, saved-artwork dialog, bulk pass
    import/                     single and batch import review dialogs
    settings/                   Steam, roots, artwork, catalog, backups, diagnostics
  src/services/                 typed service API and async bridge
  src/artwork/                  artwork providers, clients and cache
  src/catalog/                  catalog snapshot, verification and downloads
  src/discovery/                scanning, grouping, ranking, identity and metadata
  src/steam/                    targets, live client, offline import, compatibility
  src/storage/                  preferences, snapshots, overrides and backups
```

## Architecture rules

1. **One owned state, one pure view.** `AppState` owns screen, library data,
   selection, inspector drafts, dialog state, import jobs and image handles.
   `app::view` reads it and builds the Rune element tree.
2. **Handlers mutate state directly.** `.on_press(|s: &mut AppState, tx: &mut Tx| ..)`.
   No hooks, effect cleanups or component instances.
3. **No IPC.** The UI calls typed service functions directly. Rust validates
   every path, URL and Steam target at the service boundary.
4. **No blocking work on the UI thread.** A tokio runtime inside the service
   layer handles `reqwest` and Steam WebSocket work. Results arrive through
   `Latest<T>`, `AppHandle::update` or a wake-up, never by blocking `view`.
5. **Polling is frame work.** Scan status, catalog progress, import runs and
   Steam status poll from `AppSpec::poll` or timers; each poll returns `true`
   only when visible state changed.
6. **Retained identity is explicit.** Cards, rows, dialogs, fields and menus use
   stable scoped `.key(..)` values, never collection indices.
7. **Focus and accessibility are part of the UI.** Use `.modal_tx`,
   `.on_escape`, focus restore, `.autofocus`, `.focusable`, `.role`, `.label`
   and live regions. Preserve focus return and polite announcements.
8. **Images are app-owned.** Rune does not fetch HTTP image URLs. The artwork
   image service fetches validated URLs off-thread and hands bytes to Rune's
   image cache.
9. **Keep existing user data.** Use `com.eioo.decklink` under the XDG config,
   data and cache directories for scan roots, overrides, snapshots, artwork
   selections, Steam target, catalog cache and credentials.
10. **No design reinvention.** Follow `DESIGN.md` tokens, control sizes and
    states. Shared DeckLink controls wrap Rune primitives for exact metrics.

## Phase overview

- [x] **Phase 0 — branch and skeleton.** Workspace, Rune dependency pin, native
      window, theme and icon foundation.
- [x] **Phase 1 — backend without Tauri.** `AppPaths`, service API, tokio bridge,
      native file dialogs, image fetching; backend tests stay green.
- [x] **Phase 2 — read-only library.** Snapshot, scan roots, startup scan,
      catalog/Steam status, grid/list, filters, selection mode, covers, preferences.
- [x] **Phase 3 — inspector and artwork.** Details, edits, compatibility, launch
      target, identity editor, artwork panels, picker, match chooser, saved
      artwork, bulk pass.
- [x] **Phase 4 — import and settings.** Live/offline review, batch import,
      progress, backups, Steam settings, catalog settings, credentials.
- [x] **Phase 5 — parity, packaging and deletion (automated).** Headless tests
      and snapshots, Rust CI, AppImage workflow, docs, JS/Tauri deletion.
- [ ] **Hardware verification.** Steam Deck controller, live/offline Steam
      writes, PICS validation, close/reopen process control and packaged AppImage.

Detailed records:

- [`01-foundation.md`](01-foundation.md)
- [`02-read-only-library.md`](02-read-only-library.md)
- [`03-inspector-artwork.md`](03-inspector-artwork.md)
- [`04-import-settings.md`](04-import-settings.md)
- [`05-parity-packaging.md`](05-parity-packaging.md)
- [`component-map.md`](component-map.md)
- [`decisions-and-risks.md`](decisions-and-risks.md)

## Definition of done

- [x] `cargo run -p decklink` opens the app with no Bun, Node, Vite or webview.
- [x] Workflows are reachable: browse, search/filter/sort, select, inspect, edit,
      choose artwork, apply official artwork, review import, live import,
      offline import, restore backup, settings and inspector identity editing.
- [x] 1280×800 and 960×600 layouts match the documented geometry: 56px header,
      56px rail, five/four covers at normal density, 328px inspector, 40px
      controls, 44px status rail, 64px selection footer.
- [x] Keyboard, pointer, focus return, Escape dismissal, live regions and reduced
      motion paths are implemented and covered by automated tests.
- [x] No Steam write path changed; existing backend tests pass. Write tests use
      disposable profiles and stay ignored by default.
- [x] `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` pass.
- [ ] The release AppImage is verified on Steam Deck Desktop Mode.
- [x] `package.json`, `bun.lock`, `src/`, Vite/Tailwind/TS configs, Tauri configs
      and frontend CI jobs are gone.
