# DeckLink

DeckLink is a lightweight, Steam Deck-first desktop app for discovering local
games and adding them to Steam as non-Steam shortcuts, with optional
SteamGridDB artwork.

DeckLink is not affiliated with Valve. It is a manager, not a launcher,
storefront or compatibility layer.

## Status

M0 is complete and M1 is in progress:

- Tauri 2 + React + TypeScript + Vite + Tailwind CSS shell.
- Touch-friendly library with real discovered candidates, manual executable
  selection, editing, filters and selection.
- Typed IPC boundary with read-only Steam and discovery commands.
- Read-only Steam detection for native and Flatpak roots, `loginusers.vdf`
  labels and existing shortcut counts.
- Folder picker, atomically persisted scan roots, bounded PE/ELF discovery,
  progress polling and cooperative cancellation.
- Persisted candidate edits and manual selections with missing-file states.
- Persisted SteamGridDB key (system keyring, with a disclosed owner-only file
  fallback), debounced search, match confirmation and portrait/wide/hero/logo/icon
  selection persisted locally. A keyless `Use official artwork` action loads the
  Steam Store's default set for an exact title match. Selected portrait artwork
  renders in the library; nothing is written to Steam.
- The editor can save an installed Proton compatibility choice for Windows games.
  It is stored locally with the game for a future import and is not written to
  Steam yet.
- Read-only binary KeyValues parser and shortcut AppID spike, covered by
  synthetic fixtures and tests.
- BoilR findings recorded in [`docs/REFERENCE.md`](docs/REFERENCE.md).

Steam, discovery and artwork operations only read metadata or save DeckLink-local
selection and credential metadata; no Steam file is written and no import is
implemented.
Steam target confirmation and duplicate/in-Steam indicators are next. The Deck
WebKit smoke test is still pending. See
[`docs/ROADMAP.md`](docs/ROADMAP.md).

## Development

Prerequisites: Linux, Rust stable, Bun, and the Tauri 2 Linux prerequisites
including WebKitGTK 4.1 development libraries. See
[`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md).

```sh
bun install
bun tauri dev          # desktop shell
bun run dev            # browser-only shell with mock data
```

Checks:

```sh
bun run typecheck
bun run lint
bun run test
bun run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
bun tauri build --no-bundle
```

## Documentation

Start at [`docs/README.md`](docs/README.md). Product and integration specs live
under `docs/`. `boilr-reference/` is a read-only upstream clone and is ignored
by Git.
