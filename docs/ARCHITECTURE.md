# Architecture

## Stack

Tauri 2 + Rust stable; React + TypeScript strict mode + Vite; Tailwind CSS; Bun for dependency management and frontend commands. The packaged application does not require the Bun runtime. Prefer React local state and context initially; add state libraries or a database only when justified. Use serde, a bounded filesystem walker, an HTTP client such as reqwest, typed errors and structured logging as needed. Pin dependencies through lockfiles.

## Proposed tree

```text
DeckLink/
├── docs/
├── boilr-reference/       # separate upstream clone; ignored by parent Git
├── src/
│   ├── app/
│   ├── components/
│   ├── features/{library,discovery,artwork,import,settings}/
│   ├── lib/ipc.ts
│   └── types/
├── src-tauri/
│   ├── capabilities/
│   ├── src/
│   │   ├── lib.rs
│   │   ├── commands/
│   │   ├── domain/
│   │   ├── discovery/
│   │   ├── steam/
│   │   │   └── live/       # CDP discovery, capability probes and live reads
│   │   ├── artwork/
│   │   └── storage/
│   └── tests/fixtures/
└── packaging/flatpak/
```

Rust owns filesystem access, Steam serialization, credentials, networking, validation and writes. React owns presentation, selection, editing and workflow state. Do not expose general shell execution or arbitrary filesystem commands to the webview. Use mock IPC for frontend development. Keep domain logic independent of Tauri commands so tests can run against temporary directories.

## Data model (illustrative TypeScript wire contract)

```ts
type Candidate = {
  id: string; rootId: string; title: string; executable: string;
  workingDirectory: string; relativePath?: string;
  kind: 'windows-pe' | 'linux-elf' | 'appimage' | 'script';
  selectionConfidence?: 'high' | 'medium' | 'low' | 'unknown';
  launchConfidence?: 'high' | 'medium' | 'low' | 'unknown';
  reasons: string[];
  status: 'discovered' | 'in-steam' | 'conflict' | 'unavailable';
};
type ScanRoot = { id: string; path: string };
type ScanJob = {
  jobId: string; state: 'running' | 'completed' | 'cancelled' | 'failed';
  progress: { directoriesVisited: number; entriesVisited: number;
    filesInspected: number; candidatesFound: number; elapsedMs: number };
};
type GameDraft = {
  candidateId: string; title: string; executable: string;
  workingDirectory: string; launchArguments: string;
  compatibilityTool?: string;
  artworkProvider?: 'steamgriddb' | 'steam-store';
  steamGridDbGameId?: number; artwork: Partial<Record<ArtworkKind, number>>;
};
type ArtworkKind = 'portrait' | 'landscape' | 'hero' | 'logo' | 'icon';
type SteamTarget = { installationId: string; accountId: string; label: string };
type AppError = { code: string; message: string; retryable: boolean };
type SteamIntegrationMode =
  | 'live' | 'runningDisconnected' | 'offline' | 'incompatible';
type SteamCapabilities = {
  listShortcuts: boolean; addShortcut: boolean; updateShortcut: boolean;
  removeShortcut: boolean; listCompatibilityTools: boolean;
  readCompatibilitySettings: boolean; setCompatibilityTool: boolean;
  resetCompatibilityTool: boolean; setArtwork: boolean; removeArtwork: boolean;
};
type SteamLiveStatus = {
  mode: SteamIntegrationMode; steamRunning: boolean; debuggingEnabled: boolean;
  endpoint: string | null; targetTitle: string | null;
  capabilities: SteamCapabilities | null; warnings: string[]; message: string;
};
```

Represent Steam account identifiers as strings. Persist candidate identity based on canonical path plus root identity, separate from Steam shortcut identity and SGDB ID. Keep original display path. Never treat a changed executable as an automatic replacement. Reject non-representable paths with clear diagnostics rather than lossy conversion.

## IPC commands (proposed)

| Command | Responsibility |
| --- | --- |
| `list_steam_targets` | Detect installations and accounts |
| `list_scan_roots`, `add_scan_root`, `remove_scan_root` | Persist approved roots |
| `start_scan`, `get_scan_status`, `cancel_scan` | Job-based scanning with bounded progress polling |
| `list_library` | Latest completed scan or cached snapshot merged with persisted edits and manual selections |
| `add_manual_executable`, `update_candidate`, `remove_manual_candidate` | Validate and persist manual selections and editable fields |
| `search_artwork_games`, `list_artwork` | Typed SteamGridDB responses |
| `set_api_key`, `clear_api_key`, `get_api_key_status` | Credential operations; no key returned |
| `get_steam_live_status` | Detect live CDP connection and API capabilities |
| `close_steam`, `launch_steam` | Explicit graceful close before an offline import and reopen afterwards |
| `list_live_shortcuts` | Read non-Steam shortcuts from the running client |
| `get_live_compatibility` | Read forced/default compatibility state for one shortcut |
| `create_live_shortcut` | Create a validated shortcut with read-back verification |
| `update_live_shortcut` | Update a validated shortcut with read-back verification |
| `remove_live_shortcut` | Remove by AppID after name confirmation and verify absence |
| `set_live_compatibility` | Force a registered tool and verify the manager selection |
| `reset_live_compatibility` | Restore default compatibility and verify the selection |
| `apply_live_artwork` | Apply saved artwork and an icon to a live shortcut, with per-slot results |
| `plan_offline_import` | Read-only closed-Steam plan, duplicate policy and source fingerprint |
| `apply_offline_import` | Apply an approved, non-stale plan with backup, journal and saved grid artwork |
| `list_import_backups`, `restore_import_backup` | Recovery with conflict checks |
| `get_settings`, `update_settings` | Versioned non-secret settings |

Use scan/import job identifiers and bounded progress events; ignore stale events on the frontend. Errors include stable codes and actionable messages. Serialize writes per Steam account. Backend revalidates every request, including paths, target identifiers and plan freshness. Never trust a frontend-provided absolute Steam config path.

Implemented read-only Steam and discovery operations: `get_app_info`, `list_steam_targets`, `list_compatibility_tools`, `get_steam_live_status`, `list_live_shortcuts`, `get_live_compatibility`, `list_scan_roots`, `add_scan_root`, `remove_scan_root`, `start_scan`, `get_scan_status`, `cancel_scan`, `list_library`, `add_manual_executable`, `update_candidate`, `remove_manual_candidate`, `get_artwork_key_status`, `set_artwork_key`, `clear_artwork_key`, `test_artwork_key`, `search_artwork_games`, `list_artwork`, `apply_official_artwork`, `list_candidate_artwork`, `save_candidate_artwork` and `clear_candidate_artwork`. `set_steam_target` writes only DeckLink's local target selection; `list_library` revalidates it and reads that account's `shortcuts.vdf` for duplicate matching. Offline import commands: `plan_offline_import`, `apply_offline_import`, `list_import_backups` and `restore_import_backup`. Offline apply requires a closed Steam client, explicit confirmation, a matching SHA-256 plan fingerprint, a verified backup and a recovery journal. The artwork commands persist credentials through the system keyring with a disclosed owner-only file fallback, and persist selections locally for import. `apply_official_artwork` uses the keyless Steam Store provider for an exact title match. `list_compatibility_tools` reads installed Proton and custom compatibility tools; the chosen tool is stored locally with the candidate. The live commands use a loopback-only CDP client and expose no arbitrary evaluation.

Implemented live writes: `create_live_shortcut`, `update_live_shortcut`, `remove_live_shortcut`, `set_live_compatibility`, `reset_live_compatibility` and `apply_live_artwork`. Each requires `confirm: true`, validates the AppID and non-Steam shortcut, writes only that entry, and verifies by read-back where Steam exposes it. The frontend import review flow creates shortcuts sequentially, applies saved artwork with bounded concurrency and reports determinate batch progress; a failed artwork slot does not remove the shortcut. Library loads and rescans restore `In Steam` from the running client.

When Steam is running without a usable debugger, one explicit `Close Steam and import` action calls `close_steam` (graceful SIGTERM, 30-second wait, no force-kill), runs the offline plan automatically, applies saved artwork into the account's `config/grid` folder, and finally calls `launch_steam` only when Steam was running before. There is no second confirmation dialog. The offline import downloads and validates every selected image before writing, points the shortcut `icon` field at `ID_icon`, creates the default logo position file when needed, and reports per-slot artwork results in `OfflineImportOutcome.artwork`.

## Persistence

Use versioned JSON for approved roots, preferences, matching selections and import ownership metadata; atomic writes and migration tests. Use OS application data/cache paths, not hardcoded home directories. Artwork cache is disposable; backups are not. Store API key separately (see STEAMGRIDDB.md). No database for MVP unless measurements justify one.
