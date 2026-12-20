# Architecture

DeckLink manages local games as non-Steam shortcuts. Steam Deck Desktop Mode is
the primary target; Linux desktop is the other supported workflow. Steam owns
launching and compatibility. Launcher integrations, installers, automatic Proton
setup and background synchronization are outside the current scope.

DeckLink is one native Rust process built with Rune. There is no webview,
JavaScript runtime or IPC bridge.

## Code map

| Path | Owns |
| --- | --- |
| [`crates/decklink/src/app/`](../crates/decklink/src/app/) | App state, background requests, scenes, filters, selection, settings and the inspector |
| [`crates/decklink/src/ui/`](../crates/decklink/src/ui/) | Rune views, shared controls, theme tokens and responsive layout |
| [`crates/decklink/src/services/`](../crates/decklink/src/services/) | Validated operations shared by the UI and background workers |
| [`crates/decklink/src/discovery/`](../crates/decklink/src/discovery/) and [`catalog/`](../crates/decklink/src/catalog/) | Scanning, grouping, library state and title matching |
| [`crates/decklink/src/steam/`](../crates/decklink/src/steam/) and [`artwork/`](../crates/decklink/src/artwork/) | Steam targets, live/offline writes, artwork providers and credentials |
| [`crates/decklink/src/storage/`](../crates/decklink/src/storage/) | Local preferences, snapshots and user overrides |

## Boundaries

- Rune and Rust own presentation, workflow state, filesystem access, networking,
  validation, credentials and Steam writes. UI code calls narrow typed service
  methods directly; it never receives shell, generic filesystem or debugger
  operations.
- Treat UI data as untrusted. Rust resolves Steam paths from the selected
  installation and account, and revalidates input before writing. Steam account
  IDs stay strings.
- Keep installation identity, launch-target identity, Steam shortcut ID, official
  Steam AppID and provider artwork IDs separate. A match for one is not proof of
  another.
- Persist approved roots, edits, preferences and confirmed matches separately
  from the latest scan. Use versioned JSON and atomic writes for local state.
  Caches are disposable; backups are not. Credentials stay out of settings,
  responses and logs.
- Remote artwork is fetched only from validated saved URLs, without redirects,
  with request timeouts, byte limits and a bounded decoded-image cache.

For behavior and safeguards, see [game discovery](DISCOVERY.md) and
[Steam integration](STEAM_INTEGRATION.md). Use the code and tests for current
field names rather than duplicating wire shapes here.

## State and shared UI ownership

- `app/load.rs` owns the simple latest-value async state (`Load<T>`).
  `app/stream_job.rs` owns the progress/results cursor used by bulk artwork,
  batch import and single import. Feature states do not hand-roll those fields.
- `app/overlays.rs` owns overlay precedence, Escape closing and the shared
  `can_open`/`can_close` gates. `app/menu.rs` owns the popup request and which
  feature menu is open.
- `app/cover_store.rs`, `artwork/cover_cache.rs` and `app/group_index.rs` own
  cover demand/LRU state, the disposable disk cache and grouping/status
  availability.
- `app/app_view.rs` composes the shell and overlays; `app/scan.rs` owns scan
  polling and `app/selection.rs` owns selection mode. Inspector saves, menus and
  completion polling live in `app/inspector/actions.rs`.
- `app/settings/` owns one panel state and poll function each for Steam, scan
  roots, manual executables, artwork, catalog and backups. The top-level
  settings poll only delegates.
- `ui/cover.rs`, `ui/game_status.rs` and `ui/library/item.rs` own cover fallback
  policy, candidate status (including `Needs sync` beside `In Steam`) and the
  grid/list selection projection. Inspector identity inputs use the shared
  controls in `ui/components.rs`; there is no separate discovery report.
- `services/artwork/` separates credential commands, client reuse, matching,
  saved selections, live Steam application and path resolution.
