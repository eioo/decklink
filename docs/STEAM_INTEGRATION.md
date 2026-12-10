# Steam integration

Steam's non-Steam shortcut files and artwork naming are implementation details, not a stable public write API. Verify all details with BoilR and real Steam-generated fixtures. Never run tests against live user data by default.

## Preferred path: live Steam

When Steam is running with CEF remote debugging enabled, DeckLink should use
Steam's own `SteamClient` APIs through the local CDP endpoint. This avoids the
"Steam overwrites the file on exit" problem and lets Steam own its in-memory
state. See [LIVE_STEAM_INTEGRATION.md](LIVE_STEAM_INTEGRATION.md) and
[STEAM_API_RESEARCH.md](STEAM_API_RESEARCH.md).

Direct VDF modification is the **offline fallback** and remains allowed only
while Steam is fully closed. It is not a fallback after an uncertain live
operation; reconcile the live state first.

DeckLink now implements validated live shortcut create, update and remove, plus
compatibility set/reset and artwork apply, with explicit confirmation and
read-back verification where Steam exposes it. These operations are verified on
a live Linux Steam client with CEF debugging for shortcut and compatibility
lifecycle; artwork application still needs a disposable live verification.

The offline fallback backend is implemented: preserving binary VDF serializer,
validated plan, duplicate policy, SHA-256 stale-plan checks, backup, transaction
journal, rollback and restore. It refuses to write while Steam is running.
Offline import review and Settings recovery UI are implemented. End-to-end
verification against disposable Steam data and Deck hardware remains. See
[LIVE_STEAM_INTEGRATION.md](LIVE_STEAM_INTEGRATION.md) and
[M2_SAFE_IMPORT_PLAN.md](M2_SAFE_IMPORT_PLAN.md).

## Locate targets

Probe common Linux native roots such as `~/.steam/steam`, `~/.local/share/Steam`, `~/.steam/root`, and Flatpak Steam's `~/.var/app/com.valvesoftware.Steam/.local/share/Steam`. These are candidates, not guarantees. Resolve symlink aliases; allow an explicitly chosen installation root if discovery fails. Read `config/loginusers.vdf` where available to label accounts and inspect `userdata/<account-id>/config`. Confirm selected account, even when only one exists. Account directory IDs are not necessarily full SteamID64 values; verify mapping before use.

## Files

- `userdata/<account-id>/config/shortcuts.vdf`: binary KeyValues (not text VDF).
- `userdata/<account-id>/config/grid/`: custom artwork.
- Backups and ownership metadata live in DeckLink data storage.

Implement or adopt a tested binary KeyValues parser/writer that preserves unknown fields, tags and unrelated entries. A missing file may be created only after validating the target. An unreadable or corrupt file must never be treated as empty.

## Shortcut model

Preserve existing fields. New entries need a display name, executable, start directory, launch options and correctly represented shortcut AppID; consult reference for exact fields/casing and required defaults. Common AppID calculation is CRC32 over the serialized executable string concatenated with app name, OR `0x80000000`; confirm quoting, encoding and signed/unsigned representation using actual fixtures. Steam's extended game ID is distinct from the 32-bit shortcut ID. Do not use SteamGridDB IDs for filenames. Preserve existing stored IDs when updating existing shortcuts unless migration is explicitly designed and tested. Treat CRC collisions as conflicts.

Steam handles launching. Test paths containing spaces, quotes, Unicode and shell metacharacters against the exact serialization rules. Do not interpolate user paths into shell commands. Launch arguments are user-provided Steam options; never execute them in DeckLink. For Windows games, DeckLink may list installed Proton/custom compatibility tools and save the user's choice with the candidate, but the current build must not modify Steam compatibility-tool settings. Live mapping and a write guard remain later milestones.

## Artwork naming (verify on target Steam build)

Using the unsigned decimal shortcut AppID `ID`, common conventions are `IDp` (portrait), `ID` (landscape), `ID_hero`, `ID_logo` and `ID_icon`. Actual extension must match validated image format. Icons are linked through the shortcut `icon` field to the generated `ID_icon` file. Detect alternative existing extensions and replace only the same slot. When a logo is written, create `ID.json` with the default logo position only if it does not already exist. Do not change unrelated artwork or logo placement metadata.

The closed-Steam writer downloads and validates the saved selection first, then writes each slot atomically into the selected account's `config/grid` folder and the icon path into the new shortcut. Artwork failures are reported per slot and do not remove the shortcut.

## Preview / apply / recover

1. Read current files, compute fingerprints, identify duplicates and collisions, and produce a plan showing all file changes.
2. Stage and validate selected artwork before modifying Steam. If unavailable, allow a newly confirmed shortcut-only plan.
3. For the direct VDF path, require Steam to be fully exited; detect processes where feasible and fail conservatively if sandbox visibility prevents reliable verification. Tell users to exit Steam explicitly. When Steam is running and live APIs are unavailable, the import review may offer an explicit close → offline import → reopen flow: close with a graceful SIGTERM request, never a forced kill, and reopen only Steam that DeckLink stopped. When live APIs are available, use them instead of modifying `shortcuts.vdf`.
4. Lock DeckLink writes for the target; re-read and compare fingerprints. Reject stale plans. Recheck Steam state and target paths, including symlinks and path confinement.
5. Back up original files (record absent files), verify backup integrity, stage replacements in the destination filesystem, and persist a recovery journal before commit.
6. Write via temp files + atomic rename per file, preserving permissions; flush data and parent directories where supported. Multi-file changes are not globally atomic. Journal each step and recover interrupted transactions.
7. On failure, restore only files still matching the transaction's expected state. Never overwrite newer external changes; report manual recovery when needed.
8. Record successful ownership metadata and report imported/skipped/failed items. Reopen Steam only when DeckLink closed it for the import; otherwise leave a closed client closed.

Backup restore also requires a closed Steam client and conflict checks. Keep a documented retention policy; do not silently purge unresolved recovery data. Repeated import should be a no-op unless edits or new art were explicitly requested. Do not delete shortcuts in MVP.
