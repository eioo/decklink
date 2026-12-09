# Compatibility tools

DeckLink may read and later select Steam compatibility tools for non-Steam
shortcuts. The source of truth for whether a tool is forced is the running Steam
client, not a DeckLink-local setting and not a display name.

## Three different lists

These are related but not interchangeable:

1. **Installed tools on disk** — Proton builds under `steamapps/common` and
   custom tools under `compatibilitytools.d`. DeckLink's existing
   `list_compatibility_tools` command reads these.
2. **Tools registered by the running client** — what Steam currently offers for
   a shortcut. This is the list a selector must show.
3. **The tool forced for one shortcut** — `strCompatToolName` in app details or
   the per-app compatibility API.

A tool can exist on disk before the running client knows about it. Newly
installed custom tools may require a Steam restart or compatibility-cache
refresh before they appear in list 2. DeckLink must not silently treat list 1 as
list 2.

## Internal identifiers

Use Steam's internal `strToolName`, never a display label.

Examples observed in references:

```text
proton_experimental
proton_hotfix
proton_9
GE-Proton9-20
proton-stable
```

Display names such as `Proton Experimental`, `Proton 9.0` and
`GE-Proton9-20` are presentation only. A display name can change between Steam
builds and custom-tool releases.

Custom tool identity comes from the top-level key in `compatibilitytool.vdf`.
Decky Proton Pulse documents that the directory name and internal name may
differ. The current filesystem fallback in DeckLink is therefore not sufficient
for a live selector.

## Forced versus default

Steam supports:

- **Use Steam default** — no per-shortcut tool is forced. Steam chooses from
  global settings, compatibility configuration or its own defaults.
- **Force a specific tool** — a particular internal tool name applies to this
  shortcut.

The references disagree about the exact reset call:

- Community definitions document `SpecifyCompatTool(appId, "")` as clearing the
  forced tool.
- `ClearProton(appId)` also exists, but its exact equivalence to restoring the
  global default has not been established.

Proton Pulse filters these values as "not a forced tool":

```text
""
default
proton_default
steam_default
```

DeckLink models this as `usingDefault: boolean`. It must not display the sentinel
`default` as if it were an installed Proton version.

## Read path

For one existing shortcut:

```ts
SteamClient.Apps.RegisterForAppDetails(appId, callback)
```

Useful fields include:

```text
strCompatToolName
strCompatToolDisplayName
strLaunchOptions
strShortcutExe
strShortcutStartDir
```

`appStore.GetAppOverviewByAppID(appId)` can also expose compatibility fields on
some builds. It is useful as a fast path and as a fallback while details load.
Early empty callbacks from `RegisterForAppDetails` must be ignored.

Available tools may be read with:

```ts
SteamClient.Apps.GetAvailableCompatTools(appId)
```

Current clients may no longer expose:

```ts
SteamClient.Settings.GetGlobalCompatTools()
```

Shortcut Forge instead calls Steam's internal transport:

```text
CompatManager.GetCompatTools#1
```

That response is protobuf and requires Steam webpack discovery for the transport
and message classes. The field mapping used by Shortcut Forge and
decky-wine-cellar is:

```text
Request:  1 = appid (optional uint32)
Response: 1 = tool, 2 = alias, 3 = selected identifier, 4 = default identifier
Tool:     1 = name, 2 = display name, 4 = active, 6 = incompatible
Alias:    1 = alias, 2 = display name, 3 = current tool name
```

DeckLink implements this path in `src-tauri/src/steam/live/js.rs`. It locates the
transport and message wrapper by source shape instead of hard-coded webpack
module IDs, sends the request with the AppID encoded as a varint, and decodes
only the fields it reads. The live development client returned 15 tools and
aliases, including Proton Experimental and Proton Stable.

## Write path

Candidate calls:

```ts
SteamClient.Apps.SpecifyCompatTool(appId, toolName)
SteamClient.Apps.ClearProton(appId)
```

Write safety rules:

1. Verify the AppID is a non-Steam shortcut.
2. Read the current state and confirm whether a tool is forced.
3. Reject a tool that the running client does not list as available.
4. Apply the selected tool or reset.
5. Read back the manager's `selected_tool_identifier` and confirm it matches.
6. Report partial failure rather than claiming success.
7. Make clear that the change may persist asynchronously.

Do not replace an unavailable selected tool with a different Proton version
silently. If the forced tool is missing from the current available list, keep its
identifier and mark it unavailable.

## Persistence

Shortcut Forge reports that compatibility settings reach disk within seconds on
current clients. Older documentation says Steam persists library state only on a
clean shutdown. DeckLink must distinguish:

- accepted by the live client,
- verified by read-back,
- confirmed persisted to disk.

Do not force Steam to flush by terminating or restarting it.

## Current DeckLink implementation

Read:

- `get_live_compatibility(appId)` reads the manager selection, the available
  catalog and the displayed tool state.
- The manager's `selected_tool_identifier` is authoritative; app details can
  report the global default for a Windows shortcut that is actually using
  Steam's default.
- It rejects AppIDs that are not non-Steam shortcuts.
- It filters default sentinels and incompatible tools.
- It includes aliases such as Proton Stable and deduplicates by internal name.
- It distinguishes a failed catalog read from a genuine empty catalog in its
  warnings.
- It uses the existing filesystem detector only for the offline candidate
  editor.

Write:

- `set_live_compatibility(appId, toolName)` requires explicit confirmation,
  verifies the shortcut, rejects unregistered tools, applies
  `SpecifyCompatTool` and waits for the manager selection.
- `reset_live_compatibility(appId)` tries an empty `SpecifyCompatTool`, then
  `ClearProton` if needed, and verifies the selection is empty.
- Both report whether the change was verified and preserve warnings rather than
  claiming success after a partial write.

Verified live with a disposable Windows-PE shortcut: DeckLink set Proton
Experimental, read it back, reset to default, and read the empty selection. The
shortcut was removed afterwards and the live list returned to empty.

Not implemented:

- Installed-versus-registered comparison in the UI.
- Persistence of compatibility changes to disk without a clean Steam shutdown.
- Steam Deck hardware verification.
