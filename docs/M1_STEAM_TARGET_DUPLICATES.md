# M1 slice: Steam target confirmation and duplicate indicators

Status: complete. This file is the working checklist for the M1 item "Steam
target/account confirmation and duplicate/in-Steam indicators" and the
follow-up requirement to group Library cards by installation. Implemented in
commit `8ffe036`.

Implemented:

- `steam-target.json` persists the confirmed installation/account.
- `list_steam_targets` returns the selected target and `set_steam_target`
  revalidates it against current detection.
- `list_library` reads the selected account's `shortcuts.vdf`, marks path
  matches `in-steam`, and marks display-name-only matches `conflict`.
- The live client may add or refresh statuses; the confirmed account file is
  the stable source after restart.
- Settings confirms an account explicitly.
- The Library renders one card or row per installation with a compact launch
  target selector when multiple playable targets exist.
- The Discovery report shows per-target duplicate state, matched shortcut and a
  per-installation match count.
- All Rust and frontend checks pass; visual checks passed at 1280x800 and
  960x600.

## Current gap

Flat library candidates already have a live-only `In Steam` overlay. The
Discovery report has no duplicate state, target selection is not persisted, and
offline shortcut matching is not wired into discovery.

### Existing pieces

- `CandidateStatus` has `discovered`, `in-steam`, `conflict` and `unavailable`.
- Rust discovery only emits `discovered` and `unavailable`.
- `useLibrary.ts` overlays `in-steam` from the running Steam client by exact
  executable path.
- `LibraryCard`, `LibraryRow`, `StatusBadge` and the `In Steam` filter render
  that live-only status.
- `ImportReviewDialog` detects exact executable and display-name duplicates
  against the live client.
- `shortcuts.vdf` has a bounded read-only parser and fixtures.
- Settings lists detected Steam installations and accounts read-only.
- `LibrarySnapshot.target` is hardcoded to local folders.

### Missing

- Persisted Steam installation/account selection.
- Account-scoped shortcut inventory in the library snapshot.
- Offline duplicate matching from `shortcuts.vdf`.
- Backend-set `in-steam` and `conflict` statuses.
- Discovery-report duplicate badges, matched shortcut identity and summary.
- Name-conflict handling outside the import dialog.
- Tests for account scope, offline matching and report rendering.
- Documentation of the implemented target and duplicate behaviour.

## Decisions

- Duplicate indicators mean an existing non-Steam shortcut in the selected
  account. Official Steam ownership remains a separate identity question.
- The selected account is the source for offline matching. The live client may
  add or refresh statuses, but the selected account's shortcut file remains the
  stable source after restart.
- Matching is account-scoped and path-first:
  - compare canonical paths when possible;
  - strip Steam's outer executable quotes;
  - normalise Windows separators and case;
  - keep Linux paths case-sensitive;
  - fall back to an exact, case-insensitive display-name conflict.
- A path match sets `in-steam`. A name-only match sets `conflict`.
- Missing or unreadable shortcuts are warnings, never a failed library load.
- No Steam files are written in this slice.

## Implementation checklist

### Backend

- [x] Add versioned `steam-target.json` persistence with load/save tests.
- [x] Extend `SteamOverview` with the selected target.
- [x] Add `set_steam_target` command with backend validation against detected
      installations and accounts.
- [x] Add bounded account shortcut reading with tests.
- [x] Add duplicate matching with canonical path and name-conflict tests.
- [x] Extend `LibrarySnapshot` with selected target, shortcut inventory and
      shortcut matches.
- [x] Mark candidates `in-steam` or `conflict` during library construction.
- [x] Add shortcut read warnings without blocking the library.
- [x] Keep cached snapshot compatibility via serde defaults.

### Frontend

- [x] Extend wire types for selected target, shortcut inventory and matches.
- [x] Add IPC contract and mock support for target selection.
- [x] Add account selection and confirmation in Settings.
- [x] Show the selected target and duplicate counts in the Library header.
- [x] Show duplicate status and matched shortcut in Discovery report target rows.
- [x] Show per-installation duplicate summary.
- [x] Keep import selection disabled for `in-steam` and `conflict`.
- [x] Add Settings, Library and Discovery report tests.
- [x] Preserve 40px controls, status dot plus text and both target sizes.

### Grouped installation cards

The Library must show one card per installation, not one card per executable.
The card selects the launch target used for import. Helpers remain hidden unless
`Show helpers` is enabled, and multiple playable editions remain selectable.

- [x] Add an installation-grouping module with a stable representative target.
- [x] Render one card per installation in grid view and one row per installation
      in list view.
- [x] Add a compact target selector when an installation has more than one
      playable target.
- [x] Make card/row selection follow the chosen target, not a stale executable.
- [x] Make search, `New`, `In Steam` and `Needs attention` operate on the
      installation group while using the chosen target for status.
- [x] Keep manual selections as single-target groups when no installation exists.
- [x] Preserve the chosen target while the library is open and persist it through
      the existing installation decision path.
- [x] Add tests for grouping, target switching, selection and duplicate badges.
- [x] Document the grouped card and selector in `DESIGN.md` before styling it.

### Documentation

- [x] Update `DESIGN.md` with target selection and duplicate states.
- [x] Update `docs/ROADMAP.md` when the M1 item is complete.
- [x] Update `docs/README.md`, `docs/LOCAL_DISCOVERY.md` and
      `docs/DISCOVERY_DESIGN.md` with the implemented source of truth.
- [x] Record the remaining official-ownership limitation.

## Verification

- [x] `cargo fmt --all -- --check`
- [x] `cargo clippy --all-targets -- -D warnings`
- [x] `cargo test`
- [x] `bun run typecheck`
- [x] `bun run lint`
- [x] `bun run test`
- [x] `bun run build`
- [x] Visual check at 1280x800 and 960x600

## Open follow-ups

- Official Steam library ownership is not inferred from local AppIDs.
- Live Steam writes still target the active client account; DeckLink should
  warn if the selected account cannot be matched to the live client.
- Offline shortcut matching is read-only and does not write `shortcuts.vdf`.
