# Development and releases

## Run locally

Use Linux, [Bun](https://bun.sh/), stable Rust and the [Tauri 2 Linux prerequisites](https://v2.tauri.app/start/prerequisites/#linux), including the WebKitGTK 4.1 development libraries. See [CI](../.github/workflows/ci.yml) for the exact Bun version and Ubuntu packages.

```sh
bun install --frozen-lockfile
bun tauri dev          # desktop app
bun run dev            # browser with mock IPC; no real Steam files
```

Follow the [repository instructions](../AGENTS.md). Use temp directories and sanitized fixtures for automated tests; never use real Steam userdata in the default suite. Test preservation of unknown fields, stale-plan rejection and recovery, not just happy-path imports.

## Checks

```sh
bun run typecheck
bun run lint
bun run format:check
bun run test
bun run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --locked
```

For UI changes, check 1280×800 and 960×600 with keyboard, mouse and touch where available. Do not run all ignored Steam tests together: [`live_steam.rs`](../src-tauri/tests/live_steam.rs) includes writes. Only run a named write test with explicit approval on a disposable Steam profile. Keep test evidence separate from hardware claims.

## Publish the Steam catalog

[Publish Steam catalog](../.github/workflows/publish-catalog.yml) runs daily and on demand. It uses the `STEAM_API_KEY` Actions secret and GitHub Pages to publish a compressed catalog and SHA-256 checksums. The app downloads and verifies the snapshot; the key never ships with DeckLink.

The first publish requires a manual run with `bootstrap=true` because there is no prior manifest. Subsequent runs compare against the published manifest and reject large drops. The network-dependent smoke test can be run separately with `cargo test --manifest-path src-tauri/Cargo.toml downloads_the_published_catalog -- --ignored`.

## Package and verify

[Release AppImage](../.github/workflows/release-appimage.yml) builds on a `v*` tag or manual dispatch and uploads the Linux x86_64 AppImage to GitHub Releases. Manual dispatch without a tag uses the version in [`tauri.conf.json`](../src-tauri/tauri.conf.json). The bundle carries WebKitGTK and related runtime libraries; users should not need to modify SteamOS or install system packages.

Before a public release:

- Verify a clean AppImage install on Steam Deck Desktop Mode. Record SteamOS, Steam client and package versions.
- Scan internal storage and microSD. Import and launch native and Windows games with spaces and Unicode in their paths; confirm Proton behavior in Steam.
- On a disposable profile, test live import and update, offline close/reopen, repeated import, saved artwork and backup restore. Confirm unrelated shortcuts and custom art survive.
- Test path visibility with Flatpak Steam; a game path DeckLink can read might not be visible to Steam. Treat a DeckLink Flatpak and Gaming Mode support as separate, unverified work, not release claims.
