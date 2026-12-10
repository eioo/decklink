<p align="center">
  <img src="assets/social/banner.svg" alt="DeckLink — Your games. Your library." width="100%" />
</p>

<p align="center">
  <a href="https://github.com/eioo/decklink/actions/workflows/ci.yml"><img src="https://github.com/eioo/decklink/actions/workflows/ci.yml/badge.svg?branch=master" alt="CI" /></a>
  <a href="https://github.com/eioo/decklink/actions/workflows/release-appimage.yml"><img src="https://github.com/eioo/decklink/actions/workflows/release-appimage.yml/badge.svg" alt="Release AppImage" /></a>
  <a href="https://github.com/eioo/decklink/releases"><img src="https://img.shields.io/github/v/release/eioo/decklink" alt="Latest release" /></a>
</p>

DeckLink is a lightweight, Steam Deck-first desktop app for bringing local games
into your Steam library. It discovers Windows and Linux games, resolves their
Steam titles, curates official artwork from Steam or SteamGridDB, and adds them
as non-Steam shortcuts with preview, backup, verification and rollback.

It is a manager, not a launcher, storefront or compatibility layer. DeckLink is
an independent project and is not affiliated with Valve.

## What it does

- **Find your games.** Scan chosen folders for playable Windows and Linux
  executables, then group multiple executables from one installation into a
  single library card with a launch-target selector.
- **Get the details right.** Match games against a verified Steam catalog, edit
  display metadata, choose a launch target and save Proton compatibility for
  Windows games.
- **Make it look good.** Use Steam Store artwork by default, or search
  SteamGridDB for portrait, wide, hero, logo and icon artwork. Selections persist
  locally and are applied during import.
- **Add to Steam safely.** Preview every change, confirm explicitly, and rely on
  a preserving serializer, stale-plan checks, backup, transaction journal,
  read-back verification and rollback. Writes go through the running Steam
  client or the offline backend only when Steam is closed.
- **Stay responsive.** Open the cached library immediately while DeckLink scans
  in the background, downloads the daily Steam catalog and reports real progress
  in the status rail.

## Status

M0 is complete and M1 is in progress.

- Tauri 2, React, TypeScript, Vite and Tailwind CSS desktop shell.
- Touch-friendly Library with discovery, manual executable selection, editing,
  filters, selection and grouped installations.
- Typed IPC boundary for Steam, discovery, import and artwork commands.
- Read-only Steam detection for native and Flatpak roots, account labels and
  existing shortcut counts.
- Folder picker, atomically persisted scan roots, bounded PE/ELF discovery,
  progress polling and cooperative cancellation.
- Offline `shortcuts.vdf` import with a preserving serializer, duplicate policy,
  SHA-256 stale-plan checks, backups, transaction journal, rollback and restore.
- Live Steam import through the running client, with duplicate skipping,
  artwork application, field read-back and per-game retry.
- SteamGridDB credentials stored in the system keyring, with a disclosed
  owner-only file fallback.
- A daily verified Steam catalog published to GitHub Pages, downloaded,
  checksummed and cached locally.
- Read-only binary KeyValues parser and shortcut AppID spike, covered by
  synthetic fixtures. BoilR findings are recorded in
  [`docs/REFERENCE.md`](docs/REFERENCE.md).

The Deck WebKit smoke test is still pending. See
[`docs/ROADMAP.md`](docs/ROADMAP.md) for the current milestone order and
[`docs/M2_SAFE_IMPORT_PLAN.md`](docs/M2_SAFE_IMPORT_PLAN.md) for the offline
import design.

## Safety model

Live shortcut, compatibility and artwork writes require explicit confirmation.
DeckLink validates paths, URLs and launch arguments in Rust, never executes
discovered binaries, preserves unrelated shortcut fields and refuses destructive
offline writes while Steam is running. Tests use temporary fixtures and never
touch real Steam files.

## Steam catalog publishing

[`.github/workflows/publish-catalog.yml`](.github/workflows/publish-catalog.yml)
runs daily and on manual dispatch. It fetches the Steam app list with the
`STEAM_API_KEY` Actions secret, rejects suspiciously small snapshots or control
characters, delta-encodes and Brotli-compresses the list, publishes SHA-256
checksums, and deploys `catalog-dist/` to GitHub Pages. The app has no API key
and reads only the fixed Pages manifest and snapshot.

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

Run the checks before opening a pull request:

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

## Releases

Release AppImages are built by
[`.github/workflows/release-appimage.yml`](.github/workflows/release-appimage.yml)
on a `v*` tag push or from the Actions tab. The workflow publishes the AppImage
to the matching GitHub Release. See
[`docs/PACKAGING.md`](docs/PACKAGING.md) for Steam Deck compatibility and size
notes.

## Documentation

Start at [`docs/README.md`](docs/README.md). Product, architecture and
integration specs live under `docs/`. The visual contract is
[`DESIGN.md`](DESIGN.md). `boilr-reference/` is a read-only upstream clone and
is ignored by Git.

## Brand assets

The banner, lockups, app icons and social artwork live under
[`assets/`](assets/). Use the horizontal dark lockup on dark surfaces, the light
lockup on light surfaces, and the standalone symbol for app icons and avatars.
See [`assets/brand/GUIDELINES.md`](assets/brand/GUIDELINES.md) for usage and
clear-space guidance.
