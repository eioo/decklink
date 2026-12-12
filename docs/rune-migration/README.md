# DeckLink → Rune migration

Status: implementation started on the `rune` branch. The Rune shell and the
backend without Tauri are in place; the read-only library is the current slice.

Goal: one native Rust application using Rune (`github.com/anomalyco/rune`; local
reference checkout at `rune/`). Remove Bun, React, TypeScript, Vite, Tailwind,
Tauri and the webview. Keep the existing backend behaviour for discovery,
catalog, Steam, artwork and storage.

## Branch

The working branch exists:

```sh
git switch rune
```

`master` remains the reference implementation. Do not merge or delete it during
the migration.

## Current baseline

| Area | Before | Now |
| --- | --- | --- |
| React UI | `src/` — about 17.9k lines of TS/TSX | Deleted on `rune` |
| Rust backend | `src-tauri/src/` — about 26k lines | `crates/decklink/src`, no Tauri types |
| Tauri shell | `src-tauri/`, `tauri.conf.json`, capabilities, bundler | Deleted; Rune `AppSpec` entry point |
| JS toolchain | `package.json`, `bun.lock`, Vite, Tailwind, oxlint/oxfmt | Deleted |
| GitHub workflows | Bun frontend checks, Tauri AppImage build | Replaced by Rust CI and cargo AppImage workflows |
| Rune checkout | `rune/` at `2c6764ffb503a59d28bcd64191d766c27aa29cee` | Reference only; dependency pinned to the same rev |

Rune is a Rust crate, not an npm package. “@rune/” in this plan means the Rune
framework at `github.com/anomalyco/rune` (or the local `rune/` checkout while
developing). No JavaScript remains in the final application.

## Target shape

Recommended first cut: rename the existing crate and add a platform-native UI
module inside it. Extract crates later only if a boundary proves necessary.

```text
Cargo.toml                      workspace root: members + Rune [patch.crates-io]
crates/decklink/
  Cargo.toml                    no tauri, tauri-build or plugin-dialog
  src/main.rs                   rune::run / AppSpec entry point
  src/app/
    mod.rs                      AppState, AppSpec, poll, key routing, scenes
    services.rs                 typed service API + tokio bridge
    navigation.rs               Library / Settings screen state
  src/ui/
    mod.rs                      root shell view
    theme.rs                    DESIGN.md tokens and typography
    icons.rs                    embedded Lucide SVG icons
    components/                 shared DeckLink components
    library/                    header, toolbar, shelf, card, row, footer
    inspector/                  game details drawer
    artwork/                    picker, match chooser, saved-artwork dialog
    import/                     live/offline review and batch runner
    settings/                   settings sections
    report/                     discovery report
  src/services/                 former src-tauri/src/commands: no Tauri types
  src/artwork/                  unchanged backend modules
  src/catalog/
  src/discovery/
  src/steam/
  src/storage/
```

If the crate becomes hard to navigate, extract `decklink-core` (backend only) and
keep the binary crate for `app`, `ui`, `services` and assets. Do not split before
the first working Rune window; the split adds churn without proving a boundary.

## Architecture rules for the port

1. **One owned state, one pure view.** `AppState` owns screen, library data,
   selection, inspector drafts, dialog state, import jobs and image handles.
   `fn view(&AppState, &mut Cx<AppState>) -> El` only reads it.
2. **Handlers mutate state directly.** `.on_press(|s: &mut AppState, tx: &mut Tx| ..)`.
   No hooks, effect cleanups or component instances.
3. **No IPC.** The UI calls typed functions on `AppServices` directly. Rust still
   validates every path, URL and Steam target at that boundary.
4. **No blocking work on the UI thread.** Keep a tokio runtime inside
   `AppServices` for `reqwest` and Steam WebSocket work. Deliver results with
   `Latest<T>`, `AppHandle::update` or a wake-up, never by blocking `view`.
5. **Polling becomes frame work.** Scan status, catalog progress and Steam status
   poll from `AppSpec::poll` or a timer-backed service; each poll returns `true`
   only when visible state changed.
6. **Retained identity is explicit.** Every card, row, dialog, field and menu gets
   a stable scoped `.key(..)`. Never use collection indices as keys.
7. **Focus and accessibility are part of the port.** Use `.modal_tx`,
   `.on_escape`, `.focus_return`, `.autofocus`, `.focusable`, `.role`, `.label`
   and `Tx::announce`. Preserve the design contract’s focus return and live
   regions.
8. **Images are app-owned.** Native Rune does not fetch HTTP image URLs. A
   bounded `ArtworkImageService` fetches validated artwork URLs off-thread and
   hands bytes to `ImageCache::load`/`load_scaled`.
9. **Keep existing user data.** Use the same config directory as Tauri
   (`com.eioo.decklink`) for scan roots, overrides, snapshots, artwork selections,
   Steam target, catalog cache and credentials.
10. **No design reinvention.** Port the layout, tokens, control sizes and states
    from `DESIGN.md`. Rune-kit components may supply behaviour; DeckLink wrappers
    supply the exact visual contract.

## Phase overview

- [x] **Phase 0 — branch and skeleton.** Workspace, Rune dependency pin, empty
      native window, theme and icon foundation.
- [x] **Phase 1 — backend without Tauri.** `AppPaths`, service API, tokio bridge,
      native file dialogs, image fetching; backend tests stay green.
- [x] **Phase 2 — read-only library.** Snapshot, scan roots, startup scan,
      catalog/Steam status, grid/list, filters, selection mode, covers, preferences.
- [ ] **Phase 3 — inspector and artwork.** Details, edits, compatibility, launch
      target, artwork panels, picker, match chooser, saved artwork, bulk pass.
- [ ] **Phase 4 — import and settings.** Live/offline review, batch import,
      progress, backups, Steam settings, catalog settings, credentials, report.
- [ ] **Phase 5 — parity, packaging and deletion.** Headless tests and snapshots,
      cargo CI, AppImage, docs, remove all JS/Tauri files, hardware checks.

Detailed slices and acceptance criteria:

- [`01-foundation.md`](01-foundation.md)
- [`02-read-only-library.md`](02-read-only-library.md)
- [`03-inspector-artwork.md`](03-inspector-artwork.md)
- [`04-import-settings.md`](04-import-settings.md)
- [`05-parity-packaging.md`](05-parity-packaging.md)
- [`component-map.md`](component-map.md)
- [`decisions-and-risks.md`](decisions-and-risks.md)

## Definition of done

- [ ] `cargo run -p decklink` opens the app with no Bun, Node, Vite or webview.
- [ ] Every workflow listed in `DESIGN.md` is reachable and behaves the same:
      browse, search/filter/sort, select, inspect, edit, choose artwork, apply
      official artwork, review import, live import, offline import, restore
      backup, settings, discovery report.
- [ ] 1280×800 and 960×600 layouts match the documented geometry: 56px header,
      56px rail, five/four covers at normal density, 328px inspector, 40px
      controls, 44px status rail, 64px selection footer.
- [ ] Keyboard, pointer, focus return, Escape dismissal, live regions and reduced
      motion work.
- [ ] No Steam write path changed. Existing backend tests still pass. Write tests
      only use disposable profiles.
- [ ] `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` pass.
- [ ] The release AppImage is built by cargo and verified on Steam Deck Desktop
      Mode.
- [ ] `package.json`, `bun.lock`, `src/`, Vite/Tailwind/TS configs, Tauri configs
      and frontend CI jobs are gone.
