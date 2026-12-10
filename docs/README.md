# DeckLink — development documentation

DeckLink is a lightweight, unofficial Steam Deck-first desktop utility that discovers locally installed games, lets users select executable files, and adds them to Steam as non-Steam shortcuts with optional SteamGridDB artwork.

## Start here

| Document | Purpose |
| --- | --- |
| [PRODUCT.md](PRODUCT.md) | Product context, MVP scope and acceptance criteria |
| [../DESIGN.md](../DESIGN.md) | Implemented visual system, tokens, components and rules |
| [DESIGN_PROPOSAL.md](DESIGN_PROPOSAL.md) | Approved direction and redesign rationale; final system is DESIGN.md |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Stack, modules, data and IPC contracts |
| [LOCAL_DISCOVERY.md](LOCAL_DISCOVERY.md) | Executable discovery and selection |
| [DISCOVERY_DESIGN.md](DISCOVERY_DESIGN.md) | Installation, launch-target and evidence-based discovery plan |
| [DISCOVERY_RULES.md](DISCOVERY_RULES.md) | Engine, runtime, helper, identity and PICS matching rules |
| [DISCOVERY_BENCHMARKS.md](DISCOVERY_BENCHMARKS.md) | Measured discovery results against the structural fixture |
| [STEAM_INTEGRATION.md](STEAM_INTEGRATION.md) | Safe shortcut and artwork writes |
| [LIVE_STEAM_INTEGRATION.md](LIVE_STEAM_INTEGRATION.md) | Live CDP architecture, capabilities and setup |
| [STEAM_API_RESEARCH.md](STEAM_API_RESEARCH.md) | Existing implementations, verified findings and open questions |
| [COMPATIBILITY_TOOLS.md](COMPATIBILITY_TOOLS.md) | Proton/compatibility discovery and live selection |
| [STEAMGRIDDB.md](STEAMGRIDDB.md) | Artwork matching, API and caching |
| [UI_UX.md](UI_UX.md) | Screens and Deck interaction design |
| [DEVELOPMENT.md](DEVELOPMENT.md) | Bootstrap and coding conventions |
| [TESTING.md](TESTING.md) | Verification and release gates |
| [PACKAGING.md](PACKAGING.md) | SteamOS and Flatpak distribution |
| [ROADMAP.md](ROADMAP.md) | Ordered implementation tasks |
| [M1_STEAM_TARGET_DUPLICATES.md](M1_STEAM_TARGET_DUPLICATES.md) | Steam target confirmation, offline duplicate matching and grouped Library cards |
| [M2_SAFE_IMPORT_PLAN.md](M2_SAFE_IMPORT_PLAN.md) | Offline `shortcuts.vdf` serializer, planning, backup, journal, rollback and restore |
| [REFERENCE.md](REFERENCE.md) | How to investigate BoilR |
| [AGENTS.md](AGENTS.md) | Instructions for coding agents |

## Decisions and assumptions

Confirmed: DeckLink; Tauri, React, TypeScript, Tailwind CSS and Bun; Steam Deck priority; local games and SteamGridDB only; BoilR cloned at `boilr-reference/`.

Proposed defaults: Tauri 2, Vite, Rust backend, Linux x86_64 first, Desktop Mode first, user-selected scan roots, Windows PE and Linux ELF executables, explicit Steam account selection, user-supplied SteamGridDB API key, Flatpak release target. These are working decisions, not requirements supplied by the owner. Game Mode is a compatibility goal pending hardware verification. No license or app identifier has been chosen.

These documents are a specification, not fully implemented or hardware-tested functionality. Validate Steam's undocumented formats against real fixtures before expanding writes.

M0 implemented the app shell, mock IPC and a read-only Steam format spike. M1 added read-only Steam target detection plus user-approved folder scanning, persisted roots, bounded PE/ELF discovery, progress and cancellation. The Library now renders one card per installation, with a launch-target selector when an installation has multiple playable executables, and supports manual executable selection and persisted editing of display name, executable, working directory and launch arguments. A Steam account can be confirmed as the Library target; its `shortcuts.vdf` is matched offline for `In Steam` and name-conflict indicators, while the live client refreshes the same state. The live CDP integration discovers Steam's debugger, probes `SteamClient` capabilities, reads shortcuts and compatibility state, creates, updates or removes shortcuts with read-back verification, and applies saved artwork. The import review UI creates shortcuts sequentially, applies saved artwork with bounded concurrency, shows determinate batch progress and restores `In Steam` from the running client. When Steam is closed, the same review plans a validated offline import with SHA-256 fingerprint checks, a verified backup, transaction journal, rollback and restore, and writes saved artwork into the account's `config/grid` folder, including the shortcut icon and default logo position; Settings lists those backups for recovery. If Steam is running without CEF debugging, the review can explicitly close Steam gracefully, run the offline import with artwork, and reopen Steam only when it was running before. Shortcut and compatibility writes are verified on a live Linux Steam client with CEF debugging; offline artwork and the close/reopen flow still need disposable and hardware verification. It is not yet hardware-verified. Official Steam ownership is not inferred from local AppIDs. See [ROADMAP.md](ROADMAP.md) and [DEVELOPMENT.md](DEVELOPMENT.md) for verified scope and open decisions.
