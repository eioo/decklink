# DeckLink

DeckLink is a lightweight, Steam Deck-first desktop app for discovering local
games and adding them to Steam as non-Steam shortcuts, with official artwork
from Steam or SteamGridDB.

DeckLink is not affiliated with Valve. It is a manager, not a launcher,
storefront or compatibility layer.

## Status

M0 is complete and M1 is in progress:

- Tauri 2 + React + TypeScript + Vite + Tailwind CSS shell.
- Touch-friendly library with real discovered candidates, manual executable
  selection, editing, filters and selection.
- Typed IPC boundary for Steam, discovery and artwork commands.
- Read-only Steam detection for native and Flatpak roots, `loginusers.vdf`
  labels and existing shortcut counts.
- Folder picker, atomically persisted scan roots, bounded PE/ELF discovery,
  progress polling and cooperative cancellation.
- Persisted candidate edits and manual selections with missing-file states.
- Persisted SteamGridDB key (system keyring, with a disclosed owner-only file
  fallback), debounced search, match confirmation and portrait/wide/hero/logo/icon
  selection persisted locally. Settings chooses the official-artwork source;
  Steam Store is the default and needs no key. Selected portrait artwork renders
  in the library. Saved artwork is applied to the live shortcut during import.
- The editor can save an installed Proton compatibility choice for Windows games.
  It is applied to the live shortcut during import.
- Live Steam import review creates shortcuts sequentially through the running
  client, skips duplicates, applies saved artwork, verifies shortcut fields by
  read-back and reports per-game warnings or failures with retry. Shortcut,
  compatibility and artwork commands require explicit confirmation.
- A verified daily Steam catalog is published from this repository to GitHub
  Pages at <https://eioo.github.io/decklink/manifest.json>. Rust downloads,
  verifies and caches it locally, then resolves titles before loading official
  Steam artwork. After the first build, a prepared binary index is cached so
  startup skips decompression, delta parsing and title normalization. The last
  library snapshot is cached too: DeckLink opens the library immediately, scans
  in the background, and reports cached-index opening, real download progress
  and failures in the status rail.
- Read-only binary KeyValues parser and shortcut AppID spike, covered by
  synthetic fixtures and tests.
- BoilR findings recorded in [`docs/REFERENCE.md`](docs/REFERENCE.md).

Steam, discovery and artwork operations validate their inputs; live writes go
only through the running Steam client after explicit confirmation. The offline
`shortcuts.vdf` backend now has a preserving serializer, validated plan,
duplicate policy, SHA-256 stale-plan checks, backup, transaction journal,
rollback and restore; it refuses to write while Steam is running. Offline
import review and Settings recovery UI are implemented. A confirmed Steam
account is persisted as the Library target, and its existing shortcuts are matched offline
for duplicate and `In Steam` indicators; the running client refreshes the same
state. The Library groups executables into one card per installation with a
launch-target selector. Official Steam ownership is not inferred from local
AppIDs. The Deck WebKit smoke test is still pending. See
[`docs/ROADMAP.md`](docs/ROADMAP.md) and
[`docs/M2_SAFE_IMPORT_PLAN.md`](docs/M2_SAFE_IMPORT_PLAN.md).

## Steam catalog publishing

`.github/workflows/publish-catalog.yml` runs daily and on manual dispatch. It
fetches the Steam app list with the `STEAM_API_KEY` Actions secret, rejects
suspiciously small snapshots or control characters, delta-encodes and Brotli
compresses the list, publishes SHA-256 checksums, and deploys `catalog-dist/` to
GitHub Pages. The app has no API key and reads only the fixed Pages manifest and
snapshot.

The first publication requires a manual run with `bootstrap=true` because no
previous manifest exists:

```sh
gh workflow run publish-catalog.yml -f bootstrap=true
```

After that, the scheduled run compares against the last manifest and refuses to
publish a catalog that drops by more than 10%.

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
cargo test --manifest-path src-tauri/Cargo.toml downloads_the_published_catalog -- --ignored
bun tauri build --no-bundle
```

Release AppImages are built by
[`.github/workflows/release-appimage.yml`](.github/workflows/release-appimage.yml)
on a `v*` tag push or from the Actions tab. The workflow publishes the AppImage
to the matching GitHub Release. See
[`docs/PACKAGING.md`](docs/PACKAGING.md) for the Steam Deck compatibility and
size notes.

## Documentation

Start at [`docs/README.md`](docs/README.md). Product and integration specs live
under `docs/`. `boilr-reference/` is a read-only upstream clone and is ignored
by Git.
