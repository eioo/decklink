# Development setup

## Bootstrap

Use a Linux development environment with Rust stable, Bun and Tauri 2 Linux prerequisites (including WebKitGTK 4.1 development libraries). Follow the distro-specific official guide rather than altering the immutable SteamOS host: https://v2.tauri.app/start/prerequisites/ .

If the repo already contains `docs/` and `boilr-reference/`, scaffold in a temporary sibling directory to avoid overwriting them:

```sh
bun create tauri-app
# Choose DeckLink, TypeScript/JavaScript, Bun, React, TypeScript.
# Merge generated project files into the intended repo; inspect conflicts first.
bun install
bun add tailwindcss @tailwindcss/vite
bun tauri dev
```

Use Tailwind v4's Vite plugin in `vite.config.ts` alongside the existing React plugin, and `@import "tailwindcss";` in the main stylesheet. Check current setup at https://tailwindcss.com/docs/installation/using-vite . Preserve Tauri's dev server settings. Choose a stable reverse-DNS bundle identifier owned by the maintainer before packaging.

Add `boilr-reference/` to parent `.gitignore` and clone if absent:

```sh
git clone https://github.com/PhilipK/BoilR.git boilr-reference
git -C boilr-reference rev-parse HEAD
```

Do not copy the upstream repository into the application bundle. See REFERENCE.md.

## Scripts and checks

Configure frontend scripts `dev`, `build`, `typecheck`, `lint`, `test` (Vitest or equivalent; pick one). Commit Bun and Cargo lockfiles. Suggested CI after scripts exist:

```sh
bun install --frozen-lockfile
bun run typecheck
bun run lint
bun run test
bun run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```

Use `bun tauri build` for release builds. Never claim these commands have passed until run in the actual repo.

## Engineering conventions

Strict TypeScript; no unvalidated IPC casts. Prefer small feature modules, typed Rust errors, dependency injection for filesystem/network tests, and explicit error states. No `unwrap()` on user-controlled production data. Keep business logic in Rust, rendering in React. Use narrow Tauri capabilities, restrictive CSP, no remote webview navigation, no shell plugin unless justified. Use synthetic fixtures and mocked API responses; no secrets or real account data in Git.

Keep dependencies minimal, evaluate license and maintenance before adding. Update docs when behavior changes. Separate unrelated refactors from feature commits. Record decisions and upstream revision in REFERENCE.md or a future ADR directory.

Official links: https://v2.tauri.app/start/create-project/ ; https://v2.tauri.app/develop/ ; https://v2.tauri.app/security/ ; https://bun.sh/docs .

## M0 implementation notes

- The webview contract lives in `src/lib/ipc/contract.ts`. Browser development
  uses `src/lib/ipc/mock.ts` for preview data; the Tauri shell invokes the real
  read-only commands. `get_app_info` and Steam detection were the first real
  commands.
- The shell is local React state: navigation in `src/app/`, library view and
  filter/selection logic in `src/features/library/`, discovery hooks in
  `src/features/discovery/`, settings in `src/features/settings/`, and shared
  presentational components in `src/components/`.
- Tailwind v4 is configured through `@tailwindcss/vite`; design tokens live in
  `src/styles.css`. There is no separate Tailwind config file.
- Rust M0 code is read-only: `src-tauri/src/steam/app_id.rs` implements the
  shortcut AppID convention, `binary_vdf.rs` parses binary KeyValues while
  preserving unknown fields, and `shortcuts.rs` exposes the shortcut view.
- Synthetic fixtures live in `src-tauri/tests/fixtures/steam/`. They are not
  real Steam output and must not be treated as proof of a specific Steam
  version's format.
- M0 introduced no writer, process control or network client. Steam path access
  is read-only and limited to account labels and shortcut counts. The discovery
  scanner is read-only and never executes a found file. M3 adds the narrow
  SteamGridDB client described below; Steam writes only go through the live
  Steam client after explicit confirmation.

## M1 read-only library notes

- `src-tauri/src/steam/text_vdf.rs` parses text KeyValues for
  `config/loginusers.vdf`; `login_users.rs` maps SteamID64 values to the low
  32-bit userdata account ID and picks a display label.
- `src-tauri/src/steam/targets.rs` probes common native and Flatpak roots,
  canonicalises and deduplicates aliases, enumerates numeric `userdata`
  accounts (excluding `0`), and reads each `config/shortcuts.vdf` through the
  existing parser. A corrupt or oversized shortcut file is reported per
  account instead of hiding the account.
- Inputs are bounded: login users 1 MiB, shortcuts 16 MiB. Detection
  canonicalises roots only to deduplicate aliases; reads target known paths
  under each detected root.
- `list_steam_targets` exposes installations, account labels, existing shortcut
  counts and warnings. The Settings screen now shows this inventory and can
  refresh it.
- The Library grid renders real scan results in the Tauri shell. The browser
  preview keeps the mock library for frontend-only development.

## M1 discovery notes

- `src-tauri/src/storage/scan_roots.rs` owns versioned approved-root JSON,
  validation, atomic save and overlap merging. The document lives under the
  Tauri app config directory, not in the repository or Steam userdata.
- `src-tauri/src/discovery/executable.rs` reads bounded headers only. Windows
  files need an `.exe` suffix plus valid `MZ`/`PE\0\0`; Linux files need the
  executable bit, ELF magic and an `ET_EXEC`/`ET_DYN` type. Shared-library names
  are skipped.
- `src-tauri/src/discovery/scanner.rs` walks with depth 12, 100,000 entries and
  2,000 candidates per job, skips symlinks, deduplicates canonical executable
  paths and reports partial results plus warnings. The walker is cancellable and
  runs on a worker thread.
- `src-tauri/src/discovery/candidate.rs` retains helper executables with low
  confidence, keeps alternatives in the same folder and derives suggested titles
  from the nearest meaningful folder or file stem.
- `src-tauri/src/commands/discovery/` owns the split command surface:
  `roots.rs`, `scan.rs` and `library.rs` around shared state and settings paths
  in `mod.rs`. Commands are `list_scan_roots`, `add_scan_root`,
  `remove_scan_root`, `start_scan`, `get_scan_status`, `cancel_scan`,
  `list_library`, `add_manual_executable`, `update_candidate` and
  `remove_manual_candidate`. Only one scan runs at a time; progress is polled by
  the UI at roughly two updates per second.
- `src-tauri/src/storage/candidate_overrides.rs` persists edits, the optional
  Proton compatibility choice for Windows candidates, and manual selections in
  versioned `candidate-overrides.json`. The shared `storage/atomic.rs` helper
  writes and syncs a temporary document before rename; scan roots use it too.
- `src-tauri/src/storage/library_snapshot.rs` caches the latest completed scan in
  versioned `library-snapshot.json`. `list_library` reads it before any new scan
  finishes, so the Library is visible immediately on launch. The cache is
  ignored when its recorded roots no longer match the approved roots; automatic
  startup scanning replaces it in the background.
- `src-tauri/src/discovery/manual.rs` validates manually selected executables,
  working directories, titles and single-line launch arguments. Selected files
  use the same bounded PE/ELF inspection as scanning.
- `src-tauri/src/discovery/library.rs` merges the latest scan with persisted
  edits and manual selections. Manual selections remain visible outside scan
  roots; missing executables or working directories become `unavailable` with a
  reason.
- The folder and executable pickers use `tauri-plugin-dialog` with the narrow
  `dialog:allow-open` capability. The plugin returns a user-chosen path; Rust
  still validates and canonicalises it before persisting.
- `src/features/discovery/useScanRoots.ts` and
  `src/features/library/useLibrary.ts` own roots, scan-job and edit state.
  `GameInspector.tsx` provides the keyboard-operable details inspector with
  focus restoration. Add executable, edit, remove manual selection, scan,
  progress, cancellation and notices appear in the Library. On startup the Library
  auto-scans once after the cached library and roots load. Catalog opening and
  downloading continue in the background with status in the status rail; no
  modal blocks the library.
- The frontend import review flow creates shortcuts sequentially and applies
  saved artwork with bounded concurrency. The review shows a determinate batch
  progress bar and per-game results. Library loads and rescans restore `In Steam`
  from the running client's shortcut list; when Steam is unavailable the status
  falls back to the persisted library. Offline import is available only while
  Steam is closed; it backs up `shortcuts.vdf`, rejects stale plans and offers
  recovery in Settings.

## M3 read-only artwork notes

- `src-tauri/src/artwork/` owns the SteamGridDB transport and validated wire
  types. `credentials.rs` saves the key through the system keyring when
  available, with a disclosed owner-only (`0600`) `artwork-credentials.json`
  fallback under the app config directory. `ArtworkState` caches the key in
  process memory; status IPC returns only configured state and a `keyring`,
  `file` or `session` storage label. The key is never stored in
  `artwork-selections.json` or returned to the webview. SteamOS/Flatpak/Game
  Mode credential-store validation remains open.
- Search and category requests run through a reqwest/rustls client with a
  connect timeout, overall timeout, bounded response body and no redirects.
  Returned image URLs are restricted to HTTPS SteamGridDB hosts before reaching
  the webview; legacy S3 paths are accepted. Originals are downloaded only when
  the import applies a saved selection, with byte, format and decoded-dimension
  checks.
- `src-tauri/src/artwork/steam_store.rs` adds a keyless provider for the editor's
  `Use official artwork` action. It accepts only an exact normalized title match
  from Steam Store `app` results, validates the numeric App ID, then performs one
  anonymous PICS product-info lookup for `common.icon`, header, capsule, hero,
  logo and library-header assets, including `image2x` variants. Complete resolved
  paths are cached under the app cache directory and the PICS connection is
  reused; English is preferred with first-locale fallback. If PICS has no usable
  metadata, the client falls back to the public
  `IStoreBrowseService/GetItems` endpoint, then to the legacy fixed filenames.
  Newer apps use hashed asset directories and are read from the returned paths
  rather than guessed. The provider is recorded on each saved selection so Steam
  App IDs cannot be confused with SteamGridDB IDs. The CSP allows
  `shared.fastly.steamstatic.com`; community-icon validation also accepts the
  legacy `cdn.cloudflare.steamstatic.com` path. Artwork URLs that return 404
  invalidate the cached PICS metadata and are retried once.
- Anonymous PICS access uses `steamwire` 0.3 (`LGPL-2.1-only`, rustls
  feature). It runs natively in the Rust backend and needs no Steam
  installation, running client, account, API key or external executable.
  License obligations for distributing a statically linked LGPL dependency must
  be resolved before DeckLink picks a distribution license.
- Downloaded artwork originals are validated and cached by URL under the app
  cache directory so reapplying the same selection does not fetch them again.
- `src-tauri/src/steam/compatibility.rs` reads installed standard Proton builds
  from `steamapps/common` and custom tools from `compatibilitytools.d`. The
  editor saves the chosen tool with a Windows candidate; no Steam compatibility
  mapping is written.
- `src-tauri/src/storage/artwork_selections.rs` persists versioned
  `artwork-selections.json` atomically under the app config directory. It stores
  only the provider, match and selected asset metadata. No Steam file is touched.
- Artwork commands are `get_artwork_key_status`, `set_artwork_key`,
  `clear_artwork_key`, `test_artwork_key`, `search_artwork_games`, `list_artwork`,
  `apply_official_artwork`, `list_candidate_artwork`, `save_candidate_artwork`
  and `clear_candidate_artwork`. Compatibility reads use
  `list_compatibility_tools`.
- `src/features/artwork/ArtworkPicker.tsx` provides explicit match confirmation,
  five category tabs, debounced search, loading/empty/error states and selected
  state. The game inspector opens it without allowing Escape to close both the
  picker and the inspector. The artwork section has a portrait preview,
  `Choose artwork`, `Use official artwork` and `Delete artwork`. Selected
  portrait artwork renders in `GameCover`; the deterministic neutral fallback
  remains when no image is chosen or loading fails.
- Settings has a persistent key workflow (`Save`, `Test`, `Replace`, `Clear`)
  and never shows the stored key again. The status badge and copy distinguish
  the system keyring, owner-only file fallback and session-only state.
- The browser mock uses local SVG data URLs so the frontend can be exercised
  without a key or network. It is preview data, not real artwork.

## Unresolved decisions and limitations

- The bundle identifier `com.eioo.decklink` is the scaffold default. The owner
  must confirm a stable reverse-DNS identifier before packaging.
- The application licence is not chosen.
- Branding uses the Orbit Refined asset set under `assets/`, including the
  horizontal lockup and generated Tauri icons. Trademark clearance has not been
  performed.
- The AppID convention is verified against BoilR's implementation and
  independent CRC-32 vectors, but not against a sanitised real Steam-generated
  `shortcuts.vdf`. Quoting of the stored executable still needs confirmation
  before writes.
- Official Steam PICS artwork, including the community icon, was verified on a
  live Linux Steam client. SteamGridDB icon conventions and Game Mode remain
  unverified.
- The Deck WebKit/Game Mode smoke test could not be run in this environment.
  Linux x86_64 release build and Chromium UI smoke testing are the only
  verification so far.
- Steam target detection is covered by synthetic temporary homes only. It has
  not been validated against a live native or Flatpak Steam installation on a
  Deck, and account labels depend on the local `loginusers.vdf` format.
- Steam process detection, Flatpak path visibility and sandbox permissions are
  research findings only. No Flatpak manifest exists yet.
- SteamGridDB search, match and local selection are implemented, but no
  original artwork is downloaded or written to Steam. The key persists through
  the system keyring or the disclosed owner-only file fallback; the fallback is
  not encrypted at rest. Live API validation, SteamOS/Flatpak/Game Mode keyring
  behavior, redirect/image-byte validation, caching and all five categories in
  Steam remain open. The Steam Store provider is implemented for an exact title
  match and supplies portrait, wide, hero and logo only; it has not been tested
  against a broad sample of Store titles or in the native Tauri webview.
- The compatibility dropdown lists tools discovered on the host. Selecting a
  tool only saves the identifier with the candidate; import does not write a
  Steam compatibility mapping yet, and Flatpak/Game Mode tool visibility remains
  unverified.
- The browser mock library is fixed preview data. It is not a discovery
  implementation and does not represent real Steam libraries or accounts. The
  Tauri shell uses the real local scanner.
- Discovery has only been exercised against synthetic temporary folders. It has
  not been profiled on a Deck or validated against large real game libraries,
  removable microSD removal, permission failures or non-UTF-8 paths on device.
- The scanner is single-threaded and polls progress rather than streaming
  events. Performance targets remain unmeasured.
- Candidate editing and manual selection are covered by Rust unit tests and the
  browser mock. The Tauri file dialog and real file validation were not exercised
  through an automated desktop GUI test.
- Candidate overrides are anchored to the original canonical executable path.
  If a scan no longer finds that identity, a non-manual edit is not shown until
  the identity returns; manual selections remain visible.

## Verification (M0 + M1 + live import/artwork, 2026-12-09)

Run in this repository on Linux x86_64:

| Command | Result |
| --- | --- |
| `bun run typecheck` | Passed |
| `bun run lint` | Passed, no findings |
| `bun run test` | Passed, 54 tests in 8 files |
| `bun run build` | Passed; production bundle built |
| `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | Passed |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | Passed, no issues |
| `cargo test --manifest-path src-tauri/Cargo.toml` | Passed, 164 tests; 8 ignored live checks |
| `cargo test --manifest-path src-tauri/Cargo.toml --test steam_pics -- --ignored` | Passed; anonymous PICS and every CDN image verified |
| `bun run tauri build --no-bundle` | Passed; Linux release binary built |
| Ubuntu 24.04 AppImage build | Passed; 78.82 MiB, launched on SteamOS via SSH |

The browser preview was checked at 1280×800 and 960×600, including the revised
two-column editor, the larger artwork preview, the compatibility dropdown, the
artwork picker, match confirmation, category tabs, selection state and selected
cover. The immediate cached library, startup background scan, compact catalog
status, bulk `Apply official artwork` action and editor `Delete artwork` action
were also checked at both sizes. The import review was rechecked at 1280×800 and
960×600 with five official artwork images; the new batch progress bar was
checked while two games were importing. A live import using
official PICS artwork confirmed portrait, wide, hero, logo and the real icon in
Steam on 2026-12-09. In the mock, saving a key enabled search, choosing a
match loaded portrait artwork, and `Use official artwork` replaced the selection
with the preview fixture set. An earlier release-binary smoke launch did not
crash. The Ubuntu 24.04 AppImage was also launched on the Steam Deck in Desktop
Mode over SSH; its window rendered and the process stayed alive. The native
artwork flow, Tauri file dialog and Deck Game Mode were not exercised
interactively.

Live SteamGridDB calls were not run because no API key was provided. The
transport is covered by mocked HTTP tests, but live HTTPS, redirect behavior and
real image URLs remain unverified. Anonymous PICS artwork and all five CDN
images were verified for a legacy unhashed game (`WORLD OF HORROR`, App ID
913740) and a hashed newer game (`Dirt Town`, App ID 5275590). The native
provider flow was not rerun against a broad set of titles. A temporary
system-keyring set/get/delete probe passed on the Linux host; no real API key or
persistent test secret was left behind. Real import remains blocked by M2.
