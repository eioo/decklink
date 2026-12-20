# Phase 4 — import review and settings

Status: completed for implementation and automated coverage. Live Steam writes
and PICS validation still need a disposable profile and Steam Deck hardware
verification.

Scope covered live/offline import, backup restore, settings, catalog settings
and credentials. The earlier discovery report was removed in favour of the
inspector identity editor documented in
[`03-inspector-artwork.md`](03-inspector-artwork.md) and `DESIGN.md`.

## Import review state

Implemented slice: the inspector reviews, imports or updates **one** game at a
time, and the Library header reviews a selected or visible batch. Both use live
Steam or the closed-Steam offline path. Settings lists and restores
offline-import backups. Both reviews offer graceful close-and-reopen when Steam
is running but live writes are unavailable.

- [x] Single-game status check: live/offline mode, capabilities, live duplicate
      list or offline plan, executable update and name-conflict rules, plan
      warnings and a ready calculation.
- [x] Single-game runner: create or update one shortcut, apply saved artwork,
      collect verified warnings, refresh the library and never close while the
      write is in flight.
- [x] Offline apply uses the existing plan/apply path with an explicit
      confirmation and the freshly reviewed plan; the backend revalidates the
      target fingerprint before writing.
- [x] Port batch review: selected games in selection mode, eligible shown games
      in browse mode, one shared status/plan check, stable order, live duplicate
      and name checks, in-batch executable/title collisions, and offline skip
      reasons.
- [x] Port batch runner: sequential live create/update, artwork after each
      verified shortcut, one offline backed-up transaction, per-item outcomes,
      added/updated/skipped/failed counters, a live progress bar, `Check again`
      after a blocked or failed run, and `markImported` only after verified
      results. Saved artwork is applied one game at a time; the old JS runner's
      artwork concurrency of three is not preserved.
- [x] Keep the import state as small owned state instead of `rune::machine`: the
      single-game phases do not yet justify a phase machine.
- [x] Keep all async work off-thread; completed work wakes the UI.

## Review dialog

- [x] Port the single-game and batch 640px dialogs: surface ground, 8px radius,
      1px border, dialog shadow, scrolling body and fixed footer.
- [x] Port readiness copy:
      - `Live Steam`;
      - `Offline import` / `Offline update` with
        `Steam is closed · Steam files are backed up and verified`;
      - exact unavailable reason and `Check again`.
- [x] Port per-item duplicate states:
      `Ready to update`, `Already in Steam`, `Name already in Steam`,
      `Shortcut conflict`.
- [x] Port rows: cover thumbnail, title, platform, per-item state
      (`Ready`, `Adding…`, `Added`, `Added with warnings`, `Updating…`,
      `Updated`, `Updated with warnings`, `Not added`, `Not updated`, duplicate),
      red Steam error on failure.
- [x] Port artwork warnings as one deduplicated block below the rows; a failed
      slot warns but never removes the shortcut.
- [x] Port footer: batch summary, `Cancel` / `Done`, `Import to Steam` /
      `Update in Steam` / `Import offline` / `Update offline` primary actions,
      disabled while checking, importing or nothing ready, and a progress bar
      above the footer. `Check again` replaces retry-failed.
- [x] Use review titles `Review Steam import` / `Review Steam update` for single
      games and `Review import` / `Review update` for batches, with
      `Import complete` / `Update complete` and warning/problem variants after
      a run.
- [x] Port `Close Steam and import/update`: the primary action closes Steam
      gracefully, plans and applies the offline transaction automatically, and
      reopens Steam only when DeckLink closed it. There is no inline
      confirmation. Closing and reopening are visible states; nothing is
      force-killed.
- [x] Port `Escape`/close protection while a write is in progress. Never leave a
      misleading enabled Cancel.

## Offline import and backups

- [x] Keep the existing plan/apply/backup/restore backend with the Tauri
      boundary removed.
- [x] Port batch offline orchestration: one plan/apply transaction for every
      target, outcomes, summary, `onImported` and library refresh.
- [x] Add the Steam closed/reopen path around offline batch import. Automatic
      reopen also runs when planning or writing fails after DeckLink closed
      Steam, so a failed import does not leave Steam shut down.
- [x] Port Settings → import backups:
      - divided surface, one row per backup, `Refresh` action;
      - local creation time, target `shortcuts.vdf`, status dot + text
        (`Committed`, `Restored`, `Failed and rolled back`,
        `Needs manual recovery`, `Interrupted`);
      - `includes config.vdf` marker and confirmation copy that mentions
        compatibility mappings when applicable;
      - damaged or unreadable backup entries shown as error banners;
      - 36px `Restore` with inline `Restore` / `Cancel` confirmation;
      - restored backups disabled;
      - refuse when Steam is running or the target changed. The refusal comes
        from the existing backend restore path; live restore remains a hardware
        check.
- [x] Keep the explicit-confirmation requirement and no force-kill rule.

## Settings

- [x] Port Settings layout: centered `max-width: 768px`, 24px section rhythm,
      1px dividers, no nested cards.
- [x] Port Steam targets:
      - Native/Flatpak installation card with path and `Read only`;
      - account rows with 36px `Use this account`, selected target as success
        dot + `Selected target`, account ID and shortcut count/error;
      - selecting an account is an explicit confirmation.
- [x] Port scan roots:
      - divided surface, one row per root, destructive `Remove`;
      - folder picker through `Tx::open_folder`;
      - add/remove errors inline;
      - manual executable setup through `Tx::open_file` with `Add executable`.
- [x] Port Steam catalog section:
      - cached count and last-check date;
      - `Refresh now`;
      - real progress track and byte counts while refreshing;
      - never present an unverified count as ready.
- [x] Port official artwork source select (`Steam Store (default)` /
      `SteamGridDB`) and helper copy.
- [x] Port SteamGridDB credentials:
      - status row with shield icon or success dot and storage label
        (`System keyring`, `Local file`, `Session only`);
      - secure password-style key field with `Save key`, then `Test key`,
        `Replace key` and `Clear key` when configured;
      - saved key never echoed;
      - file fallback warning and unencrypted-at-rest copy.
- [x] Port diagnostics definition grid with a two-column layout at wide widths
      and single-column rows below 640px.
- [x] Port the one bottom `Live and offline import` notice; the enabled
      Steam-writes value is data in diagnostics, not a repeated banner.
- [x] Port app info name and version.

## Historical note: discovery report

The early migration plan reserved a full-width discovery report above the shelf.
The implemented design removed that report: installation and target decisions
live in the inspector's `Detection details` identity editor, where the user can
edit local App ID, SteamGridDB identity and preferred/alternative/ignored
targets and validate the drafted App ID with PICS. See
[`03-inspector-artwork.md`](03-inspector-artwork.md).

## Acceptance

- [ ] Live import adds shortcuts one at a time and applies saved artwork.
      Implemented and covered by state tests; hardware verification is pending.
- [x] Offline import writes one backed-up transaction and Settings can restore it
      through the confirmed backend path.
- [ ] Duplicate detection and update-only flows never create a second entry.
      Implemented and covered by state tests; live hardware verification is pending.
- [x] Steam closed/reopen flow completes and the dialog ends in Done/Close.
      Automated coverage is state-level; live process control still needs
      hardware verification.
- [x] Settings can select a target, add/remove roots, add a manual executable,
      refresh catalog, change artwork source, manage the SteamGridDB key and
      restore import backups.
- [x] Inspector identity editing saves decisions and validates with PICS; live
      PICS verification remains a hardware check.
- [x] Headless scenes cover single and batch import states, close/reopen,
      running progress, results, backup confirmation and settings, with state
      tests for unavailable and failed paths.
