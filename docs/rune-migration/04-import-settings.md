# Phase 4 — import review and settings

Scope: live/offline import, backup restore, settings, catalog settings,
credentials and the discovery report.

## Import review state

- [ ] Port `useImportReview`:
      - initial Steam status and capability check;
      - live mode only with `addShortcut` + `updateShortcut`;
      - offline mode only when Steam is closed;
      - artwork/update capability gates;
      - live shortcut list or offline plan;
      - duplicate rules (`duplicateFor`, `offlineDuplicateFor`);
      - ready-item calculation;
      - plan warnings deduplicated in order.
- [ ] Port `useImportRunner`:
      - sequential shortcut create/update;
      - artwork concurrency 3;
      - per-item outcome state machine;
      - batch counters for added/updated/warnings/failed/artwork applied;
      - summary text and determinate/indeterminate progress;
      - retry failed;
      - `markImported` only after verified results.
- [ ] Use `rune::machine` for the import phase machine if the boolean/outcome
      clusters exceed a small set: `Checking`, `Ready`, `Running`, `StoppingSteam`,
      `RestartingSteam`, `Done`, `Failed`.
- [ ] Keep all async work off-thread; progress updates wake the UI.

## Review dialog

- [ ] Port 640px dialog: raised ground, 8px radius, 1px border, dialog shadow,
      scrolling body and fixed footer.
- [ ] Port readiness copy:
      - `Live Steam`;
      - `Offline import` / `Offline update` with
        `Steam is closed · shortcuts are backed up and verified`;
      - exact unavailable reason and `Check again`.
- [ ] Port per-item duplicate states:
      `Ready to update`, `Already in Steam`, `Name already in Steam`,
      `Shortcut conflict`.
- [ ] Port rows: 8px cover thumbnail, title, platform, per-item state
      (`Ready`, `Adding…`, `Added`, `Added with warnings`, `Updating…`,
      `Updated`, `Updated with warnings`, `Not added`, `Not updated`, duplicate),
      red Steam error on failure.
- [ ] Port artwork warnings: one deduplicated block below the list, not repeated
      under rows; a failed slot warns but never removes the shortcut.
- [ ] Port footer:
      - `Cancel` / `Close` left;
      - `Update N games in Steam` or `Update artwork for N games`;
      - `Retry failed`;
      - primary `Add N games to Steam` / `Done`;
      - disabled while checking, importing or nothing ready;
      - progress bar above the footer, indeterminate before the first completion;
      - `Close Steam and import/update` runs the write, reopens Steam, and replaces
        Cancel with Done/Close.
- [ ] Port `Escape`/close protection while a write is in progress. Never leave a
      misleading enabled Cancel.

## Offline import and backups

- [ ] Keep the existing plan/apply/backup/restore backend untouched except for
      the Tauri boundary.
- [ ] Port `runOfflineImport` orchestration: plan refresh, outcomes, progress,
      summary, `onImported`, Steam restart.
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

- [ ] Port Settings layout: centered `max-width: 768px`, 24px section rhythm,
      1px dividers, no nested cards.
- [ ] Port Steam targets:
      - Native/Flatpak installation surface, path and `Read only`;
      - account rows with 36px `Use this account`, selected target as success
        dot + text, account ID and shortcut count/error;
      - selecting an account is an explicit confirmation.
- [ ] Port scan roots:
      - divided surface, one row per root, destructive `Remove`;
      - folder picker through `Tx::open_folder`;
      - add/remove errors inline.
- [ ] Port manual executable setup through `Tx::open_file`; keep validation and
      save through `add_manual_executable`.
- [ ] Port Steam catalog section:
      - cached count and last-check time;
      - `Refresh now`;
      - real progress track and byte counts while refreshing;
      - never present an unverified count as ready.
- [ ] Port official artwork source select (`Steam Store (default)` /
      `SteamGridDB`) and helper copy.
- [ ] Port SteamGridDB credentials:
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
