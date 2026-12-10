# Live Steam integration

DeckLink uses Steam's local Chrome DevTools Protocol (CDP) endpoint to work with
a running Steam client. This is the preferred path for shortcut, compatibility
and artwork changes because Steam remains the owner of its in-memory library
state and writes its own configuration files.

Direct `shortcuts.vdf` editing remains available as an offline fallback, but only
while Steam is fully closed.

## Current milestone

Implemented and live-verified:

- Detect Steam and the CEF debug flag.
- Discover the local CDP endpoint and `SharedJSContext`.
- Probe available `SteamClient` capabilities.
- Read non-Steam shortcuts.
- Read compatibility settings and available tools for one shortcut.
- Create, update and remove a disposable non-Steam shortcut with field
  read-back.
- Set and reset a compatibility tool with read-back.
- Apply saved portrait, wide, hero and logo artwork through
  `SetCustomArtworkForApp`, with slot read-back where Steam exposes custom-art
  URLs; apply the game's real official icon through `SetShortcutIcon`. DeckLink
  does not generate icons from logos or covers.
- Write the same saved artwork into `config/grid` during a closed-Steam import,
  including the shortcut icon field and default logo position.
- Offer a confirmed graceful close → offline import → reopen flow when Steam is
  running without usable CEF debugging.
- Frontend import review with duplicate detection, sequential shortcut writes,
  bounded-concurrency artwork, determinate batch progress, per-game results,
  retry, and artwork-only updates for an existing executable match.
- Typed Tauri commands and mocked CDP tests.

The offline VDF backend now has a preserving serializer, validated plan,
duplicate policy, stale-fingerprint checks, backup, transaction journal,
rollback and restore. It refuses to write while Steam is running. Offline
import review and Settings recovery UI are implemented. Live write commands
require an explicit `confirm: true`; the import dialog sends that confirmation
after the user presses `Add N games to Steam`.

## Architecture

```text
React frontend
    |
Tauri IPC (typed, named operations only)
    |
Rust Steam live service
    |
CDP transport (loopback WebSocket, Runtime.evaluate)
    |
SteamClient / appStore / appDetailsStore
    |
Running Steam client
```

Rust modules:

| Module | Responsibility |
| --- | --- |
| `steam/live/process.rs` | Observe Steam PID/process state and the debug flag; expose verified PIDs without signalling. |
| `steam/live/discovery.rs` | Probe loopback ports and select a validated Steam target. |
| `steam/live/protocol.rs` | Encode `Runtime.evaluate`, parse correlated CDP responses and exceptions. |
| `steam/live/connection.rs` | One-shot WebSocket evaluation, timeout, message-size limit and close handling. |
| `steam/live/capabilities.rs` | Probe individual API families at runtime. |
| `steam/live/js.rs` | Locate Steam's internal CompatManager transport and decode its protobuf response. |
| `steam/live/shortcuts.rs` | Read all shortcuts, or refresh one shortcut through `RegisterForAppDetails`. |
| `steam/live/shortcut_write.rs` | Validate, create, update and remove shortcuts, then verify by read-back. |
| `steam/live/compatibility.rs` | Read forced/default compatibility state and available tools. |
| `steam/live/compatibility_write.rs` | Set and reset compatibility tools, then verify with the manager selection. |
| `steam/artwork_image.rs` | Shared HTTPS artwork download, validation, limit and image conversion for live and offline writes. |
| `steam/live/artwork.rs` | Apply saved artwork to a live shortcut, write the icon and read back custom-art URLs. |
| `steam/live/service.rs` | Mode detection and live operations used by Tauri commands. |
| `steam/offline_artwork.rs` | Write saved artwork and the icon path into a closed account's `config/grid` folder. |
| `steam/lifecycle.rs` | Explicit graceful Steam close and restart for offline imports; never force-kills. |
| `commands/steam.rs` | Tauri command boundary for live status, lifecycle and shortcuts. |
| `commands/artwork.rs` | Tauri command boundary for saved artwork and live artwork application. |

The offline parser and VDF serializer remain separate under `steam/`.

## Commands

Registered commands:

| Command | Result |
| --- | --- |
| `get_steam_live_status` | Integration mode, endpoint/target, capabilities, warnings |
| `close_steam` | Gracefully close Steam after explicit confirmation, then wait for it to exit |
| `launch_steam` | Reopen the selected Steam installation after an offline import |
| `list_live_shortcuts` | Non-Steam shortcuts currently known to Steam |
| `get_live_compatibility` | Forced/default compatibility state and tool list for one shortcut AppID |
| `create_live_shortcut` | Create a validated shortcut and report read-back verification |
| `update_live_shortcut` | Update a validated shortcut and report read-back verification |
| `remove_live_shortcut` | Remove by AppID after name confirmation and verify absence |
| `set_live_compatibility` | Force a registered compatibility tool and verify selection |
| `reset_live_compatibility` | Restore default compatibility behaviour and verify selection |
| `apply_live_artwork` | Apply the saved artwork for one candidate to its live shortcut and report per-slot results |

Every write command requires `confirm: true`. Removal also requires the exact
display name loaded by the caller; a mismatch aborts before writing. An empty
`compatibilityTool` on create means Steam's default; on update it leaves the
existing selection unchanged. Use `reset_live_compatibility` to clear it.

The commands return a typed error object:

```ts
type SteamLiveError = {
  code: string;
  message: string;
  retryable: boolean;
};
```

## Integration modes

| Mode | Meaning | Behaviour |
| --- | --- | --- |
| `live` | Steam is running and a usable CDP/`SteamClient` connection exists. | Live operations are enabled according to capabilities. |
| `runningDisconnected` | Steam is running but CDP is unreachable, not yet ready, or lacks `SharedJSContext`. | Explain how to enable debugging or retry. The import review offers one explicit action that closes Steam, runs the offline import with artwork, and reopens Steam. Do not edit Steam files until Steam is closed. |
| `offline` | Steam is not running. | Offline VDF import remains available; no live API is assumed. |
| `incompatible` | CDP is reachable but required `SteamClient` APIs are missing or changed. | Keep unaffected capabilities available and show the exact failure. |

## Setup requirements

CEF remote debugging is not enabled by default. A one-time setup may be needed.

If Decky Loader is already installed and working, it normally keeps a local CEF
endpoint available for its own injection. DeckLink probes that endpoint and can
use it directly; no Decky plugin or DeckLink-specific setup is required. This is
still the same CEF security boundary, not a lower-risk path.

Otherwise:

- On SteamOS / Steam Deck Game Mode: **Settings → System → Developer → CEF
  Remote Debugging**, then restart Steam.
- On desktop Linux: launch Steam with `-cef-enable-debugging`, or create the
  empty flag file `.cef-enable-remote-debugging` in the Steam installation root
  before starting Steam.

DeckLink does not create the flag file or change launch arguments. It may close
and reopen Steam only through the import review's explicit user-confirmed flow.
Closing uses a graceful SIGTERM request and never escalates to a force-kill; the
app reopens Steam only when it observed that Steam was running before the
import. After debugging is enabled, normal live operations should not require
another restart.

Known ports:

| Platform | Port |
| --- | --- |
| Desktop Linux | 8080 |
| SteamOS / Steam Deck | 8081 |
| Some debugger setups | 9222 |

DeckLink probes only loopback `127.0.0.1` on those ports.

## Capability detection

Capabilities are checked independently:

```ts
type SteamCapabilities = {
  listShortcuts: boolean;
  addShortcut: boolean;
  updateShortcut: boolean;
  removeShortcut: boolean;
  listCompatibilityTools: boolean;
  readCompatibilitySettings: boolean;
  setCompatibilityTool: boolean;
  resetCompatibilityTool: boolean;
  setArtwork: boolean;
  removeArtwork: boolean;
};
```

Unavailable artwork or compatibility APIs must not block shortcut management.
Missing shortcut APIs must not be mistaken for a disconnected endpoint.

## Read-back and persistence states

Write operations report these distinctly:

- **Applied live**: Steam accepted the call and the running app store reflects it.
- **Verified live**: read-back fields match the requested values. Shortcut reads
  use `RegisterForAppDetails` so a stale `appDetailsStore` cache cannot mask a
  failed update.
- **Persisted**: not yet verified; Steam has not been restarted or flushed.
- **Partial**: some fields or operations succeeded and others did not.
- **Failed**: no verified change.

A successful JavaScript call alone is not success. Steam's shortcut APIs can
silently ignore writes until the app is registered. The disposable live test
created a shortcut, updated its name and launch arguments, set Proton
Experimental, reset to default, and removed it; every step passed read-back.

## Security

The CDP endpoint is unauthenticated and grants arbitrary JavaScript execution
inside Steam. DeckLink therefore:

- Never exposes a generic JavaScript evaluation command over Tauri IPC.
- Accepts no endpoint host or port from the frontend.
- Rebuilds target WebSocket URLs against loopback.
- Validates AppIDs and only operates on non-Steam shortcuts.
- Downloads artwork only from the saved selection's validated SteamGridDB or
  Steam Store host, follows no redirects, limits bytes and decoded image
  dimensions, and converts unsupported WebP artwork to PNG before sending.
- Applies expression and response size limits and request timeouts.
- Does not log authentication data, tokens or credentials.

Enabling CEF debugging also means other local processes running as the same user
may be able to reach the endpoint. This must be disclosed before DeckLink offers
to enable it.

## Known limitations

- Read-only status, shortcut listing, compatibility-tool enumeration,
  per-shortcut compatibility reading and the disposable shortcut lifecycle are
  verified against a live Linux Steam client with CEF debugging on
  `127.0.0.1:8080`. The lifecycle covered create, rename, launch-argument update,
  compatibility set, compatibility reset and removal. Artwork parity across all
  five slots still needs a disposable live check.
- Offline artwork uses Steam's documented-by-convention `config/grid` files
  (`<appid>p`, `<appid>`, `<appid>_hero`, `<appid>_logo`, `<appid>_icon`) and
  points the shortcut `icon` field at the generated icon. The grid writer and the
  close → import → reopen flow need disposable-profile and Steam Deck hardware
  verification.
- Closing Steam is a graceful SIGTERM request with a 30-second wait. DeckLink
  does not force-kill or reopen Steam it did not close.
- `list_live_shortcuts` can return Steam's cached app details briefly after an
  update. Targeted write read-back uses `RegisterForAppDetails` and waits for
  the requested fields.
- Native Steam Deck hardware has not been tested.
- Changes made through the live API are confirmed in the running client but not
  yet confirmed to persist to `shortcuts.vdf` without a clean Steam shutdown.
- The exact target title and available APIs can change between Steam builds.
- `GetAvailableCompatTools` and `GetGlobalCompatTools` are absent on the
  verified client. DeckLink uses the internal `CompatManager.GetCompatTools#1`
  path and keeps the public APIs only as capability fallbacks.
- The internal transport and message classes are found by source shape rather
  than fixed module IDs, but a large Steam UI refactor can still break them.
- Newly installed compatibility tools may need a Steam restart before they are
  registered.
- Shortcut icons may not refresh until Steam restarts even when other artwork
  updates immediately.
- Flatpak Steam and a Flatpak DeckLink may not share the same loopback or path
  view; this is unverified and must fail safely.
- Offline VDF writing while Steam is running remains forbidden.

## Next implementation steps

1. Run the full live artwork and import suite on a disposable Steam profile and
   then on Steam Deck hardware.
2. Run the offline VDF import, backup and restore flow against disposable Steam data and Deck hardware.
3. Preserve existing artwork on replacement imports and expose per-slot retry
   beyond the current import result.
4. Harden reconnection, capability fallbacks, stale list refreshes and Steam
   restart handling.
