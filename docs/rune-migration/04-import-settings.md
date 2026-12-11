# Phase 4 — import review and settings

Scope: live/offline import, backup restore, settings, catalog settings,
credentials and the discovery report.

## Import review state

Implemented slice: the inspector now reviews, imports or updates **one** game at
a time through live Steam or the closed-Steam offline path. Batch selection
import, close-and-reopen orchestration and backup restore remain below.

- [x] Single-game status check: live/offline mode, capabilities, live duplicate
      list or offline plan, executable update and name-conflict rules, plan
      warnings and a ready calculation.
- [x] Single-game runner: create or update one shortcut, apply saved artwork,
      collect verified warnings, refresh the library and never close while the
      write is in flight.
- [x] Offline apply uses the existing plan/apply path with an explicit
      confirmation and the freshly reviewed plan; the backend revalidates the
      target fingerprint before writing.
- [ ] Port batch `useImportReview`: derive the selected item set, calculate
      per-item duplicates and readiness in stable order, and keep one shared
      status/plan check for the batch.
- [ ] Port batch `useImportRunner`: sequential shortcut create/update, artwork
      concurrency 3, per-item outcome state machine, batch counters for
      added/updated/warnings/failed/artwork applied, summary text and
      determinate/indeterminate progress, retry failed, and `markImported` only
      after verified results.
- [x] Keep the import state as a small enum instead of `rune::machine`: the
      single-game phases do not yet justify a phase machine.
- [x] Keep all async work off-thread; completed work wakes the UI.

## Review dialog

- [x] Port the single-game 640px dialog: raised ground, 8px radius, 1px border, dialog shadow,
      scrolling body and fixed footer.
- [x] Port readiness copy:
      - `Live Steam`;
      - `Offline import` / `Offline update` with
        `Steam is closed · shortcuts are backed up and verified`;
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
- [ ] Port footer:
      - `Cancel` / `Close` left;
      - `Update N games in Steam` or `Update artwork for N games`;
      - `Retry failed`;
      - primary `Add N games to Steam` / `Done`;
      - disabled while checking, importing or nothing ready;
      - progress bar above the footer, indeterminate before the first completion;
      - `Close Steam and import/update` runs the write, reopens Steam, and replaces
        Cancel with Done/Close.
- [x] Port `Escape`/close protection while a write is in progress. Never leave a
      misleading enabled Cancel.

## Offline import and backups

- [x] Keep the existing plan/apply/backup/restore backend untouched except for
      the Tauri boundary.
- [ ] Port batch `runOfflineImport` orchestration: plan refresh, outcomes,
      progress, summary, `onImported`, Steam restart. The single-game path calls
      plan/apply directly and does not need a restart because it only runs while
      Steam is already closed.
- [ ] Port Settings → import backups:
      - divided surface, one row per backup;
      - local creation time, target `shortcuts.vdf`, status dot + text
        (`Committed`, `Restored`, `Failed and rolled back`,
        `Needs manual recovery`, `Interrupted`);
      - 36px `Restore` with inline confirmation;
      - restored backups disabled;
      - refuse when Steam is running or the target changed.
- [ ] Keep the explicit-confirmation requirement and no force-kill rule.

## Settings

- [x] Port Settings layout: centered `max-width: 768px`, 24px section rhythm,
      1px dividers, no nested cards.
- [x] Port Steam targets:
      - Native/Flatpak installation surface, path and `Read only`;
      - account rows with 36px `Use this account`, selected target as success
        dot + text, account ID and shortcut count/error;
      - selecting an account is an explicit confirmation.
- [x] Port scan roots:
      - divided surface, one row per root, destructive `Remove`;
      - folder picker through `Tx::open_folder`;
      - add/remove errors inline.
- [x] Port manual executable setup through `Tx::open_file`; keep validation and
      save through `add_manual_executable`.
- [x] Port Steam catalog section:
      - cached count and last-check time;
      - `Refresh now`;
      - real progress track and byte counts while refreshing;
      - never present an unverified count as ready.
- [x] Port official artwork source select (`Steam Store (default)` /
      `SteamGridDB`) and helper copy.
- [x] Port SteamGridDB credentials:
      - status row with shield badge (`System keyring`, `Local file`,
        `Session only`);
      - password-style key field, `Save`, `Test`, `Replace`, `Clear`;
      - saved key never echoed;
      - file fallback warning and unencrypted-at-rest copy.
- [ ] Port diagnostics definition grid; single column below 640px.
- [ ] Port the one bottom notice for live/offline import limits and the enabled
      Steam-writes value.
- [ ] Port app info version.

## Discovery report

- [ ] Port `InstallationReport` as a flat full-width section above the grid,
      not a dialog.
- [ ] Port one row per installation:
      title, root path, engine, root/identity/launch confidence as dot + text,
      recommended target, alternatives, auxiliary/ignored targets, identity
      source, PICS launch evidence and a disclosure with debug JSON.
- [ ] Port controls: 40px title/local App ID/SGDB identity inputs, preferred
      target radio, `Alternative`/`Ignore` checkboxes, `Save decisions`,
      `Validate with PICS`.
- [ ] Port two-column layout at ≥1024px with a 300px decision column; one column
      below. Inputs full width and shrinkable.
- [ ] Port `scannedAt` formatting, warnings and save/validate notices.
- [ ] Keep PICS arguments non-applied and evidence as text, never decoration.

## Acceptance

- [ ] Live import adds shortcuts one at a time and applies saved artwork.
- [ ] Offline import writes one backed-up transaction and can restore it.
- [ ] Duplicate detection and update-only flows never create a second entry.
- [ ] Steam closed/reopen flow completes and the dialog ends in Done/Close.
- [ ] Settings can select a target, add/remove roots, add a manual executable,
      refresh catalog, change artwork source and manage the SteamGridDB key.
- [ ] Discovery report saves decisions and validates with PICS.
- [ ] Headless scenes cover: live ready, offline ready, unavailable, duplicates,
      running progress, partial failure, retry, backup restore, settings sections,
      report open/closed.
