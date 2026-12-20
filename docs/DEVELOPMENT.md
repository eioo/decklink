# Development and releases

## Run locally

DeckLink is a native Rust application built with
[Rune](https://github.com/anomalyco/rune). It needs Linux, stable Rust, a
Vulkan-capable GPU and the usual X11/Wayland development packages. The first
build fetches Rune at its pinned revision, so it needs network access and can
take several minutes.

On Ubuntu 24.04:

```sh
sudo apt-get install -y --no-install-recommends \
  build-essential pkg-config libfontconfig1-dev libudev-dev \
  libasound2-dev libvulkan-dev libxkbcommon-dev libwayland-dev \
  libx11-dev libxcb1-dev libxcursor-dev libxi-dev libxinerama-dev \
  libxrandr-dev libxrender-dev
```

Run the app against the real DeckLink data:

```sh
cargo run -p decklink
```

Run a deterministic demo scene with no scanning, Steam access or saved
preferences:

```sh
cargo run -p decklink -- --scene library
cargo run -p decklink -- --scene library-gamepad
cargo run -p decklink -- --scene skip-link
cargo run -p decklink -- --scene catalog
cargo run -p decklink -- --scene inspector-identity
cargo run -p decklink -- --scene library-warning
cargo run -p decklink -- --scene library-no-results
cargo run -p decklink -- --scene library-selection-hidden
cargo run -p decklink -- --scene library-error
cargo run -p decklink -- --scene library-loading
cargo run -p decklink -- --scene library-empty
cargo run -p decklink -- --scene library-scanning
cargo run -p decklink -- --scene library-scan-error
cargo run -p decklink -- --scene catalog-error
cargo run -p decklink -- --scene selection
cargo run -p decklink -- --scene inspector
cargo run -p decklink -- --scene inspector-gamepad
cargo run -p decklink -- --scene name-feedback
cargo run -p decklink -- --scene shortcut
cargo run -p decklink -- --scene import
cargo run -p decklink -- --scene batch-import
cargo run -p decklink -- --scene batch-import-live
cargo run -p decklink -- --scene batch-import-running
cargo run -p decklink -- --scene batch-import-results
cargo run -p decklink -- --scene import-close
cargo run -p decklink -- --scene batch-import-close
cargo run -p decklink -- --scene list
cargo run -p decklink -- --scene artwork
cargo run -p decklink -- --scene match
cargo run -p decklink -- --scene saved-artwork
cargo run -p decklink -- --scene artwork-picker
cargo run -p decklink -- --scene bulk-artwork
cargo run -p decklink -- --scene bulk-artwork-running
cargo run -p decklink -- --scene bulk-artwork-results
cargo run -p decklink -- --scene settings
cargo run -p decklink -- --scene settings-gamepad
cargo run -p decklink -- --scene settings-backup-confirm
```

Add `--prefer reduce-motion` to any snapshot run to exercise the reduced-motion
commit path.

Normal runs use `$XDG_CONFIG_HOME/com.eioo.decklink`,
`$XDG_DATA_HOME/com.eioo.decklink` and `$XDG_CACHE_HOME/com.eioo.decklink`. To
keep a check completely isolated, override all three home variables:

```sh
XDG_CONFIG_HOME=/tmp/decklink-check/config \
XDG_DATA_HOME=/tmp/decklink-check/data \
XDG_CACHE_HOME=/tmp/decklink-check/cache \
cargo run -p decklink
```

Render a headless snapshot at either target size. Pass `--scale 1` so the
output is 1280×800 or 960×600 logical pixels even when the desktop has a HiDPI
scale factor (for example Wayland scale 2):

```sh
cargo run -q -p decklink -- --scene library --size 1280x800 --scale 1 --snap /tmp/library-1280.png
cargo run -q -p decklink -- --scene library --size 960x600 --scale 1 --snap /tmp/library-960.png
```

Headless runs skip spawning the gamepad worker so an attached controller cannot
change deterministic scenes. The `*-gamepad` scenes set the connected state
explicitly.

Follow the [repository instructions](../AGENTS.md). Use temp directories and
sanitized fixtures for automated tests; never use real Steam userdata in the
default suite. Test preservation of unknown fields, stale-plan rejection and
recovery, not just happy-path imports.

## Checks

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
```

For UI changes, check 1280×800 and 960×600 with keyboard, mouse and touch where
available. Do not run all ignored Steam tests together:
[`live_steam.rs`](../crates/decklink/tests/live_steam.rs) includes writes. Only
run a named write test with explicit approval on a disposable Steam profile.
Keep test evidence separate from hardware claims.

## Publish the Steam catalog

[Publish Steam catalog](../.github/workflows/publish-catalog.yml) runs daily and
on demand. It uses the `STEAM_API_KEY` Actions secret and GitHub Pages to publish
a compressed catalog and SHA-256 checksums. The app downloads and verifies the
snapshot; the key never ships with DeckLink.

The first publish requires a manual run with `bootstrap=true` because there is no
prior manifest. Subsequent runs compare against the published manifest and reject
large drops. The network-dependent smoke test can be run separately:

```sh
cargo test -p decklink downloads_the_published_catalog -- --ignored
```

## Package and verify

Build the release binary with:

```sh
cargo build --locked --release -p decklink
```

[Release AppImage](../.github/workflows/release-appimage.yml) builds on a `v*` tag
or manual dispatch and uploads the Linux x86_64 AppImage to GitHub Releases. The
AppImage contains the binary, desktop entry and icon; system graphics and audio
libraries come from the host.

Before a public release:

- Verify a clean AppImage install on Steam Deck Desktop Mode. Record SteamOS,
  Steam client and package versions.
- Connect the built-in controller: confirm the hint band appears, D-pad and
  left-stick focus reaches every Library card, Settings control and dialog
  action, L1/R1 cycle the status filter, Start reaches the sidebar, Right or B
  returns to the active pane, the D-pad leaves search and renames in every
  direction, screens switch with the D-pad, repeat is predictable, and
  disconnecting removes the band.
- Scan internal storage and microSD. Import and launch native and Windows games
  with spaces and Unicode in their paths; confirm Proton behavior in Steam.
- On a disposable profile, test live import and update, offline close/reopen,
  repeated import, saved artwork and backup restore. Confirm unrelated shortcuts
  and custom art survive.
- Test path visibility with Flatpak Steam; a game path DeckLink can read might
  not be visible to Steam. Treat a DeckLink Flatpak and Gaming Mode support as
  separate, unverified work, not release claims.
