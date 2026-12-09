# M2 safe import plan

Status: in progress. This is the working checklist for M2 safe shortcut import.
The live client path is implemented. Offline `shortcuts.vdf` import now has
validation, planning, duplicate policy, backups, transaction journal, restore,
import review and Settings recovery UI. End-to-end verification remains.

## Scope

Offline import is allowed only while Steam is fully closed. It writes one
selected account's `userdata/<account>/config/shortcuts.vdf` after an explicit
confirmation and a fingerprint check.

Out of scope for this slice:

- deleting shortcuts;
- editing artwork files;
- applying compatibility tools offline;
- merging into a running Steam client;
- multi-file transactions.

## Safety rules

- Revalidate the selected Steam installation and account in Rust.
- Never accept an arbitrary Steam config path from the frontend.
- Refuse offline writes while Steam is running.
- Preserve every existing shortcut field, duplicate key and field order.
- A duplicate executable or display name is a no-op or conflict, never a
  second shortcut.
- Treat a missing `shortcuts.vdf` as empty only after the account directory is
  validated; treat an unreadable or corrupt file as an error.
- Compute a SHA-256 fingerprint before planning; reject a stale plan.
- Back up the original file before commit and verify the backup hash.
- Persist a recovery journal before replacing the target.
- Use a temporary file in the target directory plus atomic rename.
- Preserve original permissions when replacing an existing file.
- On failure, restore only if the target still matches the transaction's
  expected state. Never overwrite newer external changes.
- Restore also requires Steam to be closed and a matching backup.

## Phases

### Phase 1 — Serializer and shortcut document

- [x] Add a binary VDF serializer preserving order, duplicate keys and unknown
      fields.
- [x] Round-trip the sanitised fixture byte-for-byte.
- [x] Add a shortcut document builder with deterministic field order and AppID.
- [x] Test duplicate executable, duplicate name and AppID collision policy.

### Phase 2 — Planning and fingerprints

- [x] Add validated offline shortcut drafts.
- [x] Resolve the selected account's `shortcuts.vdf` path from detection.
- [x] Add SHA-256 fingerprints for present and absent files.
- [x] Build a typed plan with creates, skips and warnings.
- [x] Reject Steam-running and stale-plan states.

### Phase 3 — Backup and transaction

- [x] Add a versioned transaction journal under app data.
- [x] Back up the original file and verify its hash.
- [x] Stage, fsync and atomically replace the target.
- [x] Verify the written file parses and contains the planned entries.
- [x] Roll back on failure and record the result.
- [x] Add recovery listing and restore with conflict checks.

### Phase 4 — Commands and UI

- [x] Add `plan_offline_import`.
- [x] Add `apply_offline_import` with `confirm: true`.
- [x] Add `list_import_backups` and `restore_import_backup`.
- [x] Show offline availability when Steam is closed and disable it when live.
- [x] Add offline import review copy and per-game results.
- [x] Add recovery UI in Settings.
- [x] Verify at 1280x800 and 960x600.

### Phase 5 — End-to-end

- [ ] Run against disposable Steam data.
- [ ] Repeat import is a no-op.
- [ ] Interrupt commit and recover.
- [ ] Restore a backup and verify unrelated shortcuts survive.
- [ ] Repeat on real Deck hardware.

## Verification

- [x] `cargo fmt --all -- --check`
- [x] `cargo clippy --all-targets -- -D warnings`
- [x] `cargo test`
- [x] `bun run typecheck`
- [x] `bun run lint`
- [x] `bun run test`
- [x] `bun run build`
- [x] Visual check at 1280x800 and 960x600

## Open decisions

- Backup retention policy and whether old successful backups are pruned
  automatically.
- Whether offline import should create the `shortcuts.vdf` file when absent or
  require the user to launch Steam once.
- Exact ownership metadata shape for later repeated-import decisions.
