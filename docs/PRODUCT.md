# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Steam Deck owners using Desktop Mode, and Linux desktop players, who have games
installed outside Steam — including Windows builds they intend to run through
compatibility configured in Steam — and want those games to appear in their
Steam library. Their job: get local games into Steam without learning Steam
configuration files. *(Inferred from the Deck-first README, the Goal below and
the 1280×800 requirement in UI_UX.md; not yet confirmed by user research.)*

## Product Purpose

Turn a directory of locally installed games into a curated Steam library
without requiring users to understand Steam configuration files. DeckLink is a
manager, not a game launcher, storefront, installer or compatibility layer.

Success means the acceptance criteria below hold on real Steam data: repeat
imports are duplicate-free, unrelated Steam data survives, and failure is
visible and recoverable.

## Positioning

DeckLink treats the user's existing Steam library data as the source of truth
and acts only on an explicitly approved import plan: it reads existing non-Steam
shortcuts, preserves unrelated entries and existing artwork, avoids duplicates
on repeat import, and backs up before writing. Shortcut-only import works fully
offline; SteamGridDB artwork is optional. Steam keeps ownership of launch and
compatibility settings.

## Operating Context

- Linux with Steam installed natively or as Flatpak; whether Steam is running is
  a real workflow state that must be detected and communicated.
- Games live in user-selected directories, including removable SD cards; files
  may be missing or the card unavailable between scan and import.
- Windows PE games are expected to be launched after the user configures
  compatibility in Steam; DeckLink does not promise they run.
- SteamGridDB requires a user-supplied API key. Missing key or network failure
  must never block shortcut-only import.
- Primary validated layout is 1280×800 logical pixels (Steam Deck Desktop Mode)
  with mouse, touch and keyboard.
- Development is a Tauri 2 desktop shell with a browser-only mock-IPC mode; see
  `docs/ARCHITECTURE.md` for the stack.

## MVP journey

1. Detect Steam installations and available local accounts; let the user confirm the target.
2. Add one or more game folders, or select an executable manually.
3. Scan asynchronously and present plausible candidates, including alternative executables per folder.
4. Review the title, executable, working directory and optional launch arguments. Select the games to import.
5. Optionally connect SteamGridDB, search by title, confirm the matching game and select artwork.
6. Preview new shortcuts, conflicts, skipped items and artwork changes.
7. Apply through the running Steam client when live integration is available.
   Otherwise use the offline VDF and grid-artwork fallback: either Steam is
   already closed, or the review offers an explicit graceful close → import →
   reopen flow. Preview the plan, show per-item results and verify changes by
   reading Steam back.

## In scope

- User-selected directories, including accessible SD-card directories; recursive discovery with limits and cancellation.
- Windows `.exe` (PE) and native Linux ELF executables; manually selected executable files, with scripts as an explicitly reviewed optional extension.
- Edit display name, executable, working directory, launch arguments and, for Windows games, the Proton compatibility tool saved with the candidate; never infer arbitrary shell commands.
- Read existing non-Steam shortcuts, avoid duplicate imports, preserve unrelated entries and existing artwork.
- SteamGridDB search and portrait grid, landscape grid, hero, logo and icon selection, plus keyless Steam Store official artwork for an exact title match. Bulk official artwork applies safe matches to the current selection; the editor can delete saved artwork.
- Explicit import, explicit replacement of existing artwork, backup and recovery.
- Local settings, useful errors, offline discovery and import.

## Out of scope

Launcher integrations (Heroic, Epic, GOG, Lutris, Bottles), store APIs, automatic whole-disk crawling, installers, archives, emulators, ROMs, cloud accounts, automatic Proton selection or installation, downloading Proton versions, background sync, telemetry, scraping alternative artwork services, Windows/macOS support, automatic removal of shortcuts. Steam owns launch behaviour; DeckLink may select an existing compatibility tool but does not install or configure Proton itself.

## Acceptance criteria

- A user imports a local native game and a Windows game into the selected Steam account without duplicate entries on repeat import.
- A Windows shortcut can be launched after the user configures appropriate compatibility in Steam; DeckLink does not promise all games will run.
- Paths containing spaces and Unicode work; missing files and unavailable SD cards fail visibly without deleting entries.
- Incorrect artwork matches can be corrected; missing API keys or network errors never block shortcut-only import.
- Existing unrelated shortcuts and custom art remain unchanged. Failed or interrupted writes are recoverable.
- Main flow is usable at 1280×800 via mouse and touch; keyboard operation is supported. Gamepad support is validated separately.

## Capabilities and Constraints

Implementation status *(inferred from README and ROADMAP; M0 complete, M1 in
progress)*: read-only Steam detection, root persistence, bounded PE/ELF
discovery with cancellation, candidate review/editing and mock-IPC browser
development exist. A SteamGridDB slice supports persisted keys (system keyring,
owner-only file fallback), search, match confirmation, five artwork categories
and local selection persistence. A keyless Steam Store action supplies the
official default artwork for an exact title match. Selected portrait art renders
in the library. The editor also saves an installed Proton compatibility choice
for Windows candidates. Live Steam shortcut create, update and remove,
compatibility set/reset, and artwork apply are implemented behind explicit
confirmation and read-back verification. The import review dialog creates
shortcuts sequentially, applies saved artwork with bounded concurrency and
shows determinate batch progress. Offline import works only while Steam is
closed, backs up the selected shortcuts file and supports restore with conflict
checks. Direct Steam file writes while Steam is running remain forbidden.

Durable technical constraints:

- Rust owns filesystem, Steam serialization, credentials, networking,
  validation and writes; the webview gets no general shell or filesystem IPC.
- Steam account identifiers are represented as strings and Steam config paths
  are never trusted from the frontend.
- Candidate identity is based on canonical path plus root identity, separate
  from Steam shortcut identity and SteamGridDB ID; a changed executable is never
  treated as an automatic replacement.
- Persistence uses versioned JSON with atomic writes and migrations; artwork
  cache is disposable, backups are not. No database for the MVP without
  measurements.
- Undecided: script support stays opt-in only if it survives explicit review;
  controller-first navigation is a post-MVP enhancement.

## Brand Commitments

- Name: DeckLink. Never imply it is an official Valve application; state that it
  is not affiliated with Valve.
- Voice: plain and recovery-oriented. Use specific states and next steps (for
  example `Steam is still running` with instructions to exit) rather than generic
  failure copy.
- Copy commitments: `Add folder`, `Scan games`, `Add executable`,
  `Choose artwork`, `Review import`, `Add to Steam`; say clearly that no artwork
  key is required to import games.

## Evidence on Hand

- Product and integration specs under `docs/`: architecture, Steam integration,
  SteamGridDB, local discovery, UI/UX, testing, packaging, roadmap.
- Sanitised Steam fixtures used by parser and AppID tests; BoilR upstream clone
  kept read-only under `boilr-reference/` with findings recorded in
  `docs/REFERENCE.md`.
- Absent: user research, testimonials, benchmarks, real-library test results and
  a Deck WebKit smoke test. Future work must not fabricate any of these.

## Product Principles

1. Reliability before breadth: finish the local import path in verified vertical
   slices before adding integrations or platform support.
2. Local-first and offline-capable: shortcut-only import must work with no
   network or API key.
3. Preserve the user's data: read before write, keep unrelated shortcuts and
   artwork, require explicit replacement, back up and make recovery possible.
4. Explicit control over convenience: preview before applying, no silent
   defaults that overwrite data, no inferred shell commands, no automatic
   removal.
5. Deck-first accessibility: the 1280×800 touch, mouse and keyboard experience
   is the main target, not an adaptation added later.

## Accessibility & Inclusion

- Usable at 1280×800 logical pixels with mouse and touch; keyboard operation is
  required.
- Touch targets at least 44×44 CSS pixels where practical; no hover-only
  actions.
- Semantic headings and labels, logical tab order, visible focus, and accessible
  dialogs with focus restoration; native or headless controls over rebuilt
  widgets.
- Status uses text plus icon, never color alone; errors include recovery steps;
  empty states explain the next action.
- Support reduced motion and avoid expensive blur or continuous animation.
