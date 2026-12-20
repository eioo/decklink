<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logos/horizontal-dark.svg">
    <img src="assets/logos/horizontal-light.svg" alt="DeckLink" width="300">
  </picture>
</p>

<p align="center">
  <strong>Your games. Your Steam library.</strong><br>
  Find local games, add artwork, and bring them into Steam as non-Steam shortcuts.<br>
  Built for Steam Deck Desktop Mode and Linux.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Linux%20x86__64-101722?style=flat-square" alt="Platform: Linux x86_64">
</p>

<p align="center">
  <a href="https://github.com/eioo/decklink/releases"><strong>Download</strong></a> ·
  <a href="#features">Features</a> ·
  <a href="#getting-started">Getting started</a> ·
  <a href="docs/README.md">Docs</a>
</p>

![DeckLink Library showing fictional sample games, Steam shortcut matches, and bulk import controls](docs/screenshots/library.png)

> [!NOTE]
> DeckLink is a native Rust application built with Rune. It scans approved
> folders, resolves Steam matches, edits installation identity, manages artwork
> and imports or updates shortcuts through a live Steam client or the
> closed-Steam offline workflow.

## Features

- **Find your games.** Scan your folders for Windows and Linux games. DeckLink groups executables by installation and suggests titles from the Steam catalog.
- **Make them yours.** Choose the launch executable and artwork. Use official Steam artwork or browse SteamGridDB for alternatives.
- **Import in batches.** Preview new shortcuts and existing matches before applying changes. A compatible live Steam client can add or update shortcuts and apply your choice of installed Proton tool without a restart.
- **Import with Steam closed.** No debugger required. DeckLink backs up `shortcuts.vdf` and, when compatibility changes, `config.vdf` before writing, and you can restore them in **Settings → Offline import backups**.
- **Play with a controller.** Connect a gamepad and DeckLink adds a Steam Deck-style hint band. Use the D-pad or left stick to move, A to select, B to go back, L1/R1 to cycle the shelf filter and Start to focus the sidebar.

## Installation

On Steam Deck, switch to **Desktop Mode**. Download the Linux x86_64 AppImage from [GitHub Releases](https://github.com/eioo/decklink/releases) when available. In your file manager, make it executable under **Properties → Permissions**, then open it.

## Getting started

1. In **Settings → Steam target**, confirm the account that should receive the shortcuts.
2. In **Settings → Scan roots**, choose **Add folder** to scan a folder or **Add executable** to pick one game.
3. Check each game's launch target and optionally choose artwork. Official Steam artwork needs no key; for SteamGridDB, add an [API key](https://www.steamgriddb.com/profile/preferences/api) under **Settings → Artwork**.
4. Select your games and choose **Import N games**, or choose **Import all** to import every eligible game. To update an existing shortcut, open the game's details and choose **Update in Steam library**. If live Steam isn't available, exit it before applying, or let DeckLink close and reopen it after you confirm.

### Import without restarting Steam

Enable Steam's **CEF remote debugger** to add or update shortcuts and apply artwork while Steam is running. Compatibility tools work either way, including offline while Steam is closed. You only need to restart Steam to enable debugging, not for each import.

- **Steam Deck:** In Gaming Mode, enable **Developer Mode** under **Settings → System**. Then turn on **Settings → Developer → CEF Remote Debugging**. Restart Steam and open DeckLink in Desktop Mode.
- **Desktop Linux:** Fully quit Steam, then launch it from a terminal with `steam -cef-enable-debugging`. Use the same flag whenever you start Steam for a live session.

Sign in to the account you selected in DeckLink. Open **Import all** / **Import N games**, or **Update in Steam library** from a game's details, and look for **Live Steam** before confirming. If it doesn't appear, make sure Steam was fully restarted, or use the closed-Steam workflow. Decky Loader is not required.

> [!IMPORTANT]
> CEF debugging gives local software access to Steam's UI session. Never expose the debugger to the network. To turn it off, disable the toggle or start Steam again without the flag.

## Building from source

Install the Linux prerequisites in the [development guide](docs/DEVELOPMENT.md), then run:

```sh
git clone https://github.com/eioo/decklink.git
cd decklink
cargo run -p decklink
```

To check the UI without scanning your real game folders:

```sh
cargo run -p decklink -- --scene library
```

Release AppImages are built by
[the release workflow](.github/workflows/release-appimage.yml).

## Credits and license

Thanks to [BoilR](https://github.com/PhilipK/BoilR) for inspiration and [SteamGridDB](https://www.steamgriddb.com/) for community artwork. DeckLink is independent and not affiliated with Valve.

DeckLink is licensed under the [MIT License](LICENSE). [Report an issue](https://github.com/eioo/decklink/issues).
