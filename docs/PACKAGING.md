# Packaging and SteamOS

Target Linux x86_64 first. Develop on Linux or a suitable VM/container; test on actual Deck. Do not require disabling SteamOS read-only mode or installing host packages for end users.

## Distribution

Flatpak is the intended release route; AppImage may be a development fallback after compatibility testing. Tauri uses WebKitGTK on Linux; Flatpak must supply compatible runtime libraries. Follow https://v2.tauri.app/distribute/flatpak/ and current Flathub requirements. Choose app ID, icons, desktop entry, metainfo and license before submission. No automatic updater in MVP; let package manager handle updates.

## Sandbox

Start with minimal permissions and document each. Need network for optional SGDB calls; access to selected game roots (read) and selected Steam userdata (write). Use file chooser portals where possible; a portal-selected directory may not grant persistent recursive access or map to the host path Steam needs. Test and explain additional grants. Avoid broad home/host filesystem access as a default; use narrowly justified grants for native and Flatpak Steam roots and removable media when supported. Do not request host shell execution just to bypass sandbox limits.

Check that generated shortcut paths refer to real paths accessible to Steam, not transient document portal aliases or DeckLink-only sandbox paths. Flatpak Steam may itself lack access to external game directories; explain this independently of DeckLink permissions. Do not silently alter another application's Flatpak overrides. Verify Steam-running detection with sandbox constraints; fail closed if uncertain and provide actionable guidance.

## Game Mode

Desktop Mode is the primary workflow. Live writes work while Steam is running
with CEF debugging; direct file writes require Steam to be fully closed. Game
Mode support is initially a read-only/browsing compatibility investigation; do
not promise file writes while the Steam client owns the session. Test WebKit
compositing, focus and controller input under Gamescope. Document any workarounds
only after reproduction. No Decky plugin required.
