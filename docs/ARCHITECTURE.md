# Architecture

DeckLink manages local games as non-Steam shortcuts. Steam Deck Desktop Mode is the primary target; Linux desktop is the other supported workflow. Steam owns launching and compatibility. Launcher integrations, installers, automatic Proton setup and background synchronization are outside the current scope.

## Code map

| Path                                                                                                                | Owns                                                                  |
| ------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------- |
| [`src/features/`](../src/features/)                                                                                 | Library, discovery, import review, artwork and settings workflows     |
| [`src/components/`](../src/components/)                                                                             | Shared UI; follow the [design system](../DESIGN.md)                   |
| [`src/lib/ipc/`](../src/lib/ipc/) and [`src/types/`](../src/types/)                                                 | Typed client, browser mock, wire shapes and contract tests            |
| [`src-tauri/src/commands/`](../src-tauri/src/commands/)                                                             | Tauri command boundary                                                |
| [`src-tauri/src/discovery/`](../src-tauri/src/discovery/) and [`src-tauri/src/catalog/`](../src-tauri/src/catalog/) | Scanning, grouping, library state and title matching                  |
| [`src-tauri/src/steam/`](../src-tauri/src/steam/) and [`src-tauri/src/artwork/`](../src-tauri/src/artwork/)         | Steam targets, live/offline writes, artwork providers and credentials |
| [`src-tauri/src/storage/`](../src-tauri/src/storage/)                                                               | Local preferences, snapshots and user overrides                       |

## Boundaries

- React and TypeScript own presentation and workflow state. Rust owns filesystem access, networking, validation, credentials and Steam writes. Tauri commands expose specific operations, not general shell, filesystem or debugger access.
- Treat frontend data as untrusted. Rust resolves Steam paths from the selected installation and account, and revalidates input before writing. Steam account IDs cross IPC as strings.
- Keep installation identity, launch-target identity, Steam shortcut ID, official Steam AppID and provider artwork IDs separate. A match for one is not proof of another.
- Persist approved roots, edits, preferences and confirmed matches separately from the latest scan. Use versioned JSON and atomic writes for local state. Caches are disposable; backups are not. Credentials stay out of settings, IPC responses and logs.

For behavior and safeguards, see [game discovery](DISCOVERY.md) and [Steam integration](STEAM_INTEGRATION.md). Use the code and contract tests for current field names rather than duplicating the wire schema here.
