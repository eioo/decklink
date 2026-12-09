# Steam live API research

Research date: 2026-12-09. This document records what was read in existing
implementations before DeckLink committed to a live integration design. It
distinguishes upstream claims from behaviour DeckLink has actually verified.
DeckLink has not yet been tested against a live Steam client in this workspace;
only mocked CDP tests and compilation have run.

## Reference repositories

All references were cloned read-only outside DeckLink's Git tree:

```text
/tmp/opencode/steam-references/
```

| Project | Revision | Licence | Relevant files |
| --- | --- | --- | --- |
| Heroic Games Launcher | `bdeb63e86df3c1e12b3d5b4c9c02412a7265e4a7` | GPL-3.0-only (`COPYING`) | `src/backend/shortcuts/nonesteamgame/steamClient.ts`, `steamProcess.ts`, `steamUrlHandler.ts`, `nonesteamgame.ts` |
| Heroic PR #5804 | merged `a508a95eff988d2ae9e029b06bbb3a8f8612beba` (2026-09-12) | GPL-3.0-only | Adds live `SteamClient` shortcut management plus URL-handler fallback |
| Decky Add Non-Steam Games | `7f77800b715f5b17efc6a394c9edeb8be6a58841` | BSD-3-Clause | `src/steam.ts`, `README.md`, `main.py` |
| SteamGridDB Decky plugin | `52630a7854840487f3159ab01b7a786e5e112698` | GPL-3.0 | `src/hooks/useSGDB.tsx`, `src/constants.ts`, `main.py` |
| Decky frontend library | `2e6689eb6696f44aca31995263c25209e30e2e85` | LGPL-2.1 | `src/globals/steam-client/App.ts`, `Settings.ts`, `src/globals/stores/appstore.ts` |
| Steam Debug | `0599deaa280347c275b258b3dcb37c2d05db95a0` | CC0-1.0 | `steam-debug.mjs`, `reference/remote.md`, `reference/steam-client-api.md`, `docs/steam-client/*` |
| Decky Proton Pulse | `7968cdf91fd6ca1990aa2bd4b0d05700272bb898` | GPL-3.0 | `src/lib/steamApps.ts`, `lib/compat_tools.py`, `docs/proton-pulse-walkthrough.md` |
| Shortcut Forge | `e4259b786a7adb5371704c4ba659e27dba033965` | BSD-3-Clause | `src/steam.ts`, `src/compatTools.ts`, `DEVELOPMENT.md`, `README.md` |

DeckLink does not copy implementation code from GPL projects. The Rust CDP
client and Steam operation scripts are independently written against observed
protocol behaviour and the documented findings below. The BSD/CC0 references
were read for API names, quirks and test cases, not copied wholesale.

## 1. Connection and enablement

Steam's desktop UI is a Chromium Embedded Framework application. When remote
debugging is enabled it exposes a Chrome DevTools Protocol endpoint over a
loopback HTTP/WebSocket pair.

Reference findings:

- `steam-debug` probes `/json/version` and `/json/list` on ports `8080`, `8081`
  and `9222`. It documents `8080` for desktop Steam and `8081` for SteamOS /
  Steam Deck. `reference/remote.md` says the Deck toggle is **Settings → System
  → Developer → CEF Remote Debugging**, followed by a Steam restart.
- Heroic uses `http://127.0.0.1:8080/json` and selects the target titled
  `SharedJSContext` (`src/backend/shortcuts/nonesteamgame/steamClient.ts`).
- Heroic enables the interface for the next start by creating the empty flag
  file `<Steam install>/.cef-enable-remote-debugging`
  (`nonesteamgame.ts::enableSteamClientApiOnNextStart`).
- `steam-debug` documents the Linux launch argument
  `-cef-enable-debugging`; flags are read only at startup. Its README also warns
  that Steam's own `StartRestart()` loses the debug flag.
- The endpoint is unauthenticated. Anyone able to reach it can execute
  arbitrary JavaScript in the Steam UI. DeckLink will only connect to local
  loopback endpoints.

DeckLink decision:

- Probe only `http://127.0.0.1:{8080,8081,9222}/json/list`.
- Require a page target whose title/URL identifies Steam's shared UI context.
- Rebuild the WebSocket URL against `127.0.0.1` and the discovered port rather
  than trusting the advertised host.
- Never create the flag file, change launch options, restart Steam or open a
  firewall port without explicit user action.
- Document that live integration may require one Steam restart to enable CEF
  debugging. Normal operations after that do not restart Steam.

Not yet verified by DeckLink: which enablement method works on each SteamOS
build, whether the Deck toggle always writes the flag file, and whether all
Steam builds advertise the same target title.

## 2. CDP target and protocol

`SharedJSContext` is the only target that exposes Steam's `SteamClient` bridge
and webpack modules; Big Picture, Quick Access and menu renderers do not
(`steam-debug/reference/targets.md`, `reference/steam-client-api.md`).

Reference request shape:

```json
{
  "id": 1,
  "method": "Runtime.evaluate",
  "params": {
    "expression": "(async () => { ... })()",
    "awaitPromise": true,
    "returnByValue": true,
    "timeout": 10000
  }
}
```

Heroic, `steam-debug` and the Decky plugins all use CDP `Runtime.evaluate` with
promise awaiting and by-value results. `steam-debug` correlates response ids,
ignores unrelated events, reports `exceptionDetails`, and applies connection and
request timeouts.

DeckLink decision:

- One short-lived WebSocket connection per operation for the first milestone.
- Correlate one request id; ignore events and unrelated ids.
- Cap incoming messages at 8 MiB and expressions at 256 KiB.
- Apply an operation timeout and do not enable arbitrary `Runtime.evaluate` over
  Tauri IPC. Only predefined operations are callable.
- Encode all user strings as JSON literals, never by concatenating source.

## 3. Shortcut APIs

Candidate signatures from `decky-frontend-lib` and `steam-debug` definitions:

```ts
SteamClient.Apps.AddShortcut(
  appName: string,
  executablePath: string,
  directory: string,
  launchOptions: string,
): Promise<number>

SteamClient.Apps.RemoveShortcut(appId: number): void
SteamClient.Apps.SetShortcutName(appId: number, name: string): void
SteamClient.Apps.SetShortcutExe(appId: number, path: string): void
SteamClient.Apps.SetShortcutStartDir(appId: number, directory: string): void
SteamClient.Apps.SetShortcutLaunchOptions(appId: number, options: string): void
SteamClient.Apps.SetShortcutIcon(appId: number, path: string): void
SteamClient.Apps.RegisterForAppDetails(
  appId: number,
  callback: (data: AppDetails) => void,
): Unregisterable
```

Observed quirks in current plugins:

- Add Non-Steam Games and Shortcut Forge call
  `AddShortcut(name, exe, "", "")`, not the full four arguments. They report
  that some builds return `0` when a start directory or launch options are
  supplied. They then call the `Set*` methods after Steam registers the app.
- `AddShortcut` can resolve before the app exists in `appStore`; `Set*` calls
  can silently do nothing until `appStore.GetAppOverviewByAppID(appId)` returns
  an overview. Shortcut Forge polls for up to 5 seconds.
- Add Non-Steam Games and Shortcut Forge report that the target passed to
  `SetShortcutExe` must be quoted, while the start directory must not be. Heroic
  instead strips quotes before calling the API. This is a genuine
  build-sensitive difference that DeckLink must verify against the target
  client instead of hardcoding one convention blindly.
- Read-back uses `RegisterForAppDetails`; success must be based on the returned
  fields, not merely on the JavaScript call not throwing.
- AppIDs must be treated as unsigned 32-bit values. Heroic converts with
  `>>> 0` before using them.
- Shortcut Forge says current clients write shortcuts and compatibility
  settings to disk within seconds, so a restart is not required for those.
  Add Non-Steam Games still documents the older "only on clean shutdown"
  behaviour and keeps a restart prompt. This is unverified here.
- Shortcut icons are the exception: they are a path stored in the shortcut
  definition and may not appear until the UI reloads or Steam restarts.
- Removing a shortcut removes the Steam entry only; nothing in the game folder
  or compat prefix should be touched.

DeckLink decision:

- Treat Steam's returned AppID as authoritative.
- Verify creation and updates by reading the shortcut and its fields back.
- Writes require explicit confirmation and a disposable lifecycle test before
  release; the current lifecycle passed against a live client.
- Never write `shortcuts.vdf` while Steam is running.

## 4. Compatibility tool APIs

Available candidates:

```ts
SteamClient.Apps.GetAvailableCompatTools(appId): Promise<CompatibilityTool[]>
SteamClient.Apps.SpecifyCompatTool(appId, strToolName): void
SteamClient.Apps.ClearProton(appId): Promise<void>
SteamClient.Settings.GetGlobalCompatTools(): Promise<CompatibilityTool[]>
```

`CompatibilityTool` in the community definitions has `strToolName` and
`strDisplayName`. App details expose `strCompatToolName`,
`strCompatToolDisplayName`, and `nCompatToolPriority`.

Important findings:

- Verified live on the development client: `GetAvailableCompatTools` and
  `GetGlobalCompatTools` are both absent. `SpecifyCompatTool`,
  `SpecifyCompatExperiment` and `GetCompatExperiment` are present.
- Shortcut Forge's `CompatManager.GetCompatTools#1` path works on that client.
  DeckLink now reads the tool catalog through the same webpack transport and
  protobuf body mapping. The request uses field 1 as the optional `appid`; the
  response lists tools in field 1 and aliases in field 2.
- `SpecifyCompatTool` is documented as accepting an empty string to remove the
  forced tool. `ClearProton` exists but its exact semantics versus restoring the
  global default are not established by the references.
- Proton Pulse explicitly filters values such as `default`, `proton_default`,
  `steam_default` and the empty string. Those mean "Steam decides", not a real
  forced tool.
- Proton Pulse separately discovers installed tools on disk under
  `steamapps/common` and `compatibilitytools.d`; that list is not the same as
  the tools the running client has registered.
- Custom tools are found through `compatibilitytool.vdf`; Steam's internal id is
  the top-level compatibility tool key, not necessarily the directory name.
- Newly installed tools can require a Steam restart or compat-cache refresh
  before the running client reports them. This must be shown as a limitation,
  not guessed around.
- The `CompatManager` request accepts an optional `appid` and returns the same
  catalog with per-app `is_active`/`is_incompatible` flags. The alias entries
  are valid `SpecifyCompatTool` values too, so DeckLink includes them and
  deduplicates by internal name.

DeckLink decision:

- Read the forced identifier, never substitute a display name.
- Distinguish `usingDefault` from a forced tool explicitly.
- Report installed-but-unregistered tools rather than silently omitting them.
- Use the internal `CompatManager` path because the public catalog APIs are
  absent on the verified client. Keep the public `GetAvailableCompatTools` and
  `GetGlobalCompatTools` paths as capability fallbacks for other builds.

## 5. Artwork APIs

Community definitions and plugins agree on the asset identifiers:

```ts
enum ELibraryAssetType {
  Capsule = 0,
  Hero = 1,
  Logo = 2,
  Header = 3,
  Icon = 4,
  HeroBlur = 5,
}
```

Relevant methods:

```ts
SteamClient.Apps.SetCustomArtworkForApp(
  appId: number,
  base64: string,
  imageType: 'jpg' | 'png',
  assetType: ELibraryAssetType,
): Promise<void>

SteamClient.Apps.ClearCustomArtworkForApp(
  appId: number,
  assetType: ELibraryAssetType,
): Promise<void>
```

Findings:

- Do not write files directly into `userdata/<account>/config/grid` while Steam
  is running. Add Non-Steam Games, Shortcut Forge and the SteamGridDB plugin all
  report that a running client does not reliably notice direct file writes.
  Those files remain the right offline fallback.
- Existing art must be cleared first. `ClearCustomArtworkForApp` resolves before
  the clear has finished; the SteamGridDB plugin and its forks wait 500 ms
  before calling `SetCustomArtworkForApp`.
- The `imageType` argument names the file Steam writes, not a validation of the
  decoded bytes. The plugins pass `'png'` for every asset. SteamGridDB's plugin
  still downloads and previews the real image; DeckLink must validate the image
  itself before applying it.
- A shortcut with no saved logo position can render an applied logo blank. Both
  Add Non-Steam Games and SteamGridDB write a default logo position when the
  shortcut has none.
- The icon is not a library art slot. It is a file path stored on the shortcut
  and applied with `SetShortcutIcon`; it may require a restart to appear.
- Artwork and shortcut/API failures must be separable: a failed artwork apply
  must not duplicate an otherwise created shortcut.

DeckLink decision:

- Add live artwork only after shortcut creation is verified.
- Clear, wait, set, then read back existing custom image URLs where available.
- Keep the existing offline artwork file path for the closed-Steam fallback.
- Report icon refresh limitations separately from the other four asset types.

## 6. URL-handler fallback

Heroic PR #5804 and `steam-add-nonsteam-game` use
`steam://addnonsteamgame/<encoded path>` plus a `/tmp/addnonsteamgamefile`
sentinel. Heroic creates a persistent `.desktop` wrapper so it can carry a title
and launch options.

Limitations:

- Linux native only in practice. A Windows executable hidden behind a
  `.desktop` wrapper loses Steam's Proton/compatibility association.
- The handler is undocumented and has no read-back API.
- Heroic disables it inside Flatpak because the sentinel and Steam binary live
  on the host.
- It is a fallback for "Steam running without CDP", not a replacement for the
  live API.

DeckLink will not use this as the primary import path. If CEF debugging is
unavailable, DeckLink should explain how to enable it or use the closed-Steam
offline import; it must not silently fall back to a lower-fidelity mechanism.

## 7. Reliability, persistence and identity

- Steam is authoritative for the AppID and for current shortcut/compat state.
- Repeated imports must match by executable identity and name, not by a
  DeckLink-calculated shortcut id. Steam's assigned AppID wins.
- Live read-back proves the running client accepted a change. It does not prove
  the change has been flushed to disk. DeckLink must label these separately.
- Do not terminate Steam to force a flush.
- Steam restart or UI reload must invalidate the cached target/socket and
  require a fresh discovery.
- Operations that mutate the same account must be serialized.

## 8. Decky companion and the CEF trade-off

A Decky plugin companion does **not** remove the need for CEF debugging. Decky
Loader itself injects into Steam through the same mechanism.

Inspected revision: `SteamDeckHomebrew/decky-loader`
`374ac9bbe242945d5a2bbe83deb23e16437dbf4e`.

- `backend/decky_loader/injector.py` connects to `http://localhost:8080`, lists
  CDP tabs, opens a WebSocket and calls `Runtime.evaluate` to inject its frontend.
- `backend/decky_loader/main.py` starts the
  `steam-web-debug-portforward.service` unit when the `cef_forward` setting is
  enabled.
- Decky's locale string for that setting describes it as allowing
  unauthenticated access to the CEF debugger to anyone on the network. Remote
  forwarding is therefore an additional risk; the default local endpoint is
  still same-machine privileged.
- Decky requires root for installation and loads third-party plugin code. A
  companion plugin changes where the trusted code lives; it does not remove the
  privileged surface.

A companion could reuse Decky's existing injected context and expose only a
narrow RPC surface, avoiding DeckLink's own CDP connection. It would still
depend on Decky's CEF injection, would be Steam Deck-only, and would add plugin
supply-chain risk. It is not a security-neutral alternative.

However, DeckLink does not need a companion plugin to benefit from an existing
Decky install. If Decky is already running, its local CEF endpoint is normally
available at `localhost:8080`; DeckLink's discovery probes that endpoint and can
use it without any Decky-specific integration. Multiple CDP clients can connect
to the same target, and DeckLink uses short-lived one-shot connections so a
Decky restart simply forces the next discovery.

DeckLink therefore keeps the standalone CDP path optional and local-only. Users
who do not want CEF debugging should use the closed-Steam offline import path.

## 9. Security model

- CDP offers arbitrary JavaScript execution inside Steam; it is privileged.
- Local-only connections, no configurable host or port from the webview.
- No arbitrary evaluation command. Rust exposes only named operations.
- Validate every AppID, path and artwork payload in Rust.
- Never log Steam auth data, tokens, cookies, SteamGridDB API keys or unrelated
  account information.
- Verify that an AppID belongs to a non-Steam shortcut before changing it.
- Explain that enabling CEF debugging exposes an unauthenticated local interface
  to other processes running as the same user.

## 10. Verified versus unverified

Verified in this workspace:

- The project compiles with a loopback CDP client and mocked WebSocket tests.
- Target selection rejects non-page targets, non-loopback advertised hosts and
  non-`ws` URLs.
- CDP request correlation, event ignoring, timeout, socket-close and JavaScript
  exception handling pass tests.
- Capability parsing and shortcut/compatibility payload parsing pass tests.
- Steam process detection finds the running local Steam client without
  signalling it.
- Against a live Linux Steam client with CEF debugging on `127.0.0.1:8080`, the
  `SharedJSContext` target is discovered and the full capability probe reports
  shortcut management, compatibility and artwork APIs as available.
- Live `CompatManager.GetCompatTools#1` reads Proton Experimental, Proton
  11.0-3 through 3.7-8, Proton Hotfix, Proton Stable and the Steam Linux runtime
  entries.
- A disposable non-Steam shortcut appeared in the library, read back with the
  expected name, executable and start directory, and exposed the default
  compatibility state plus the full tool catalog. It was then removed by AppID
  and the live shortcut list returned to empty.
- A full disposable write lifecycle passed: create a Windows PE shortcut,
  rename it and change launch arguments, set Proton Experimental, reset to the
  default compatibility tool, remove it, and verify absence.
- Shortcut read-back must use `RegisterForAppDetails`; `appDetailsStore` can
  return cached values after a write. The manager selection is authoritative for
  compatibility read-back.
- The internal service path is now implemented; the public
  `GetAvailableCompatTools` and `GetGlobalCompatTools` APIs are absent on this
  client.

Not verified against a live Steam client here:

- Persistence of live shortcut changes to `shortcuts.vdf` without a clean Steam
  shutdown.
- Exact quoting required by other installed Steam builds; this client stored the
  target with surrounding quotes when DeckLink supplied them.
- Artwork clear/set timing and logo-position behaviour.
- Flatpak path/process visibility.
- Steam Deck hardware behaviour.

## 11. Outstanding research questions

1. Which SteamOS builds expose CDP on 8081, and does the developer toggle set
   the same flag as the desktop launch argument?
2. Does `SetShortcutExe` want quotes on every currently supported build, or must
   DeckLink detect the client's convention?
3. Does `ClearProton` fully restore the global default, or is
   `SpecifyCompatTool(appId, "")` the safer reset?
4. Which present client still exposes `GetGlobalCompatTools`? The verified
   client does not, so DeckLink treats the `CompatManager` path as primary and
   the public APIs as fallbacks.
5. Does live shortcut creation flush to `shortcuts.vdf` without a clean
   shutdown on the target Deck build?
6. How do Flatpak Steam and a Flatpak DeckLink share the CDP endpoint and
   artwork paths?
7. Which artwork slots update immediately, and which require a UI reload?
