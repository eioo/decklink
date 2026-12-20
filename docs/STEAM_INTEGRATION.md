# Steam integration

DeckLink detects native and Flatpak Steam installations, uses `loginusers.vdf` for labels when available, and requires an explicit account target. Offline shortcut data lives in `userdata/<account>/config/shortcuts.vdf` and the adjacent `grid/` directory. Forced compatibility mappings live in the installation's shared `config/config.vdf` under `InstallConfigStore/Software/Valve/Steam/CompatToolMapping`. Resolve those paths in Rust, never from an arbitrary UI-supplied path.

## Live client

With [CEF debugging enabled](../README.md#import-without-restarting-steam), DeckLink probes Steam on loopback and checks which shortcut, artwork and compatibility operations the client supports. Before a write, confirm the active account and the requested change. Live operations go through Steam and verify results by reading them back where possible. Do not retry an uncertain create blindly after connection loss; re-read the library first.

CEF APIs are not a stable public contract. Steam updates can change capabilities; fall back to the closed-client workflow instead of editing Steam files while it runs. The Rust service layer owns the debugger connection and doesn't expose arbitrary evaluation to the UI. See [`steam/live/`](../crates/decklink/src/steam/live/).

## Offline import and recovery

If Steam is still running, users can exit it themselves or explicitly approve a graceful close → import or update → reopen. DeckLink does not force-kill Steam and only reopens it when it was running before.

1. Validate the selected target and draft paths; plan creates, updates, skips, conflicts and compatibility mappings. A missing shortcut file can be created for a valid account; an unreadable or corrupt one is an error. When a saved compatibility tool is applied, plan also reads and validates the installation's `config.vdf`.
2. Require approval and a stopped Steam client. Check the source fingerprints to reject stale plans. Verify every backup and record a recovery journal before replacing either file.
3. Preserve unrelated entries, field order, duplicate keys and unknown fields. Atomically replace `shortcuts.vdf` and, when compatibility mappings change, `config.vdf`; verify both results. Compatibility edits rewrite only the selected app entry so comments, formatting and unrelated config entries stay byte-for-byte intact. Roll back each file only if it still matches the expected transaction state.
4. Report artwork results separately. Restore via **Settings → Offline import backups** with Steam closed. Restore checks and replaces every file in the transaction and refuses if any file changed since import or a backup is missing or damaged. The backup is not a full backup of Steam or the artwork grid.

See [`steam/offline_import/`](../crates/decklink/src/steam/offline_import/) and the [synthetic Steam fixtures](../crates/decklink/tests/fixtures/steam/README.md). Offline shortcut IDs derive from CRC-32 of the stored executable string (quotes included) followed by the name, with the high bit set. Use Steam's returned ID for live operations. Don't use an official AppID to address a non-Steam shortcut.

## Artwork and compatibility

- Steam provides keyless official artwork for matched titles. SteamGridDB is optional and requires a user-provided key, stored in the system keyring where available with a disclosed owner-only file fallback. Shortcut-only import does not require either provider.
- Users can stage portrait, landscape, hero, logo and icon art before import. Validate remote hosts, image format and size before applying. Preserve existing art unless its replacement is approved; artwork failure does not undo a successful shortcut import.
- DeckLink can save a choice of installed Proton or custom compatibility tool and apply it through a supported live client or a closed-Steam offline import. Use Steam's internal tool ID, not its display label. Live reset means restoring Steam's default choice, not selecting another tool; an empty saved tool during an offline update leaves an existing mapping unchanged. New offline mappings set `name`, `config ""` and `priority "250"`; existing app entries update `name` in place or add it when missing. Offline compatibility changes require a fresh plan, verified backups and a recovery journal covering `config.vdf` as well as `shortcuts.vdf`.

See [`artwork/`](../crates/decklink/src/artwork/), [`offline_artwork.rs`](../crates/decklink/src/steam/offline_artwork.rs), [`compatibility.rs`](../crates/decklink/src/steam/compatibility.rs) and [`compat_config.rs`](../crates/decklink/src/steam/compat_config.rs).
