# Steam integration

DeckLink detects native and Flatpak Steam installations, uses `loginusers.vdf` for labels when available, and requires an explicit account target. Offline data lives in `userdata/<account>/config/shortcuts.vdf` and the adjacent `grid/` directory. Resolve those paths in Rust, never from an arbitrary frontend path.

## Live client

With [CEF debugging enabled](../README.md#import-without-restarting-steam), DeckLink probes Steam on loopback and checks which shortcut, artwork and compatibility operations the client supports. Before a write, confirm the active account and the requested change. Live operations go through Steam and verify results by reading them back where possible. Do not retry an uncertain create blindly after connection loss; re-read the library first.

CEF APIs are not a stable public contract. Steam updates can change capabilities; fall back to the closed-client workflow instead of editing Steam files while it runs. The backend owns the debugger connection and doesn't expose arbitrary evaluation to the UI. See [`steam/live/`](../crates/decklink/src/steam/live/).

## Offline import and recovery

If Steam is still running, users can exit it themselves or explicitly approve a graceful close → import or update → reopen. DeckLink does not force-kill Steam and only reopens it when it was running before.

1. Validate the selected target and draft paths; plan creates, updates, skips and conflicts. A missing shortcut file can be created for a valid account; an unreadable or corrupt one is an error.
2. Require approval and a stopped Steam client. Check the source fingerprint to reject stale plans. Verify the backup and record a recovery journal before replacing the file.
3. Preserve unrelated entries, field order, duplicate keys and unknown fields. Atomically replace `shortcuts.vdf` and verify the result. Roll back the shortcut file only if it still matches the expected transaction state.
4. Report artwork results separately. Restore via **Settings → Backups and recovery** with Steam closed. The shortcut backup is not a full backup of Steam or the artwork grid; restore refuses to overwrite a shortcut file changed since import.

See [`steam/offline_import/`](../crates/decklink/src/steam/offline_import/) and the [synthetic Steam fixtures](../crates/decklink/tests/fixtures/steam/README.md). Offline shortcut IDs derive from CRC-32 of the stored executable string (quotes included) followed by the name, with the high bit set. Use Steam's returned ID for live operations. Don't use an official AppID to address a non-Steam shortcut.

## Artwork and compatibility

- Steam provides keyless official artwork for matched titles. SteamGridDB is optional and requires a user-provided key, stored in the system keyring where available with a disclosed owner-only file fallback. Shortcut-only import does not require either provider.
- Users can stage portrait, landscape, hero, logo and icon art before import. Validate remote hosts, image format and size before applying. Preserve existing art unless its replacement is approved; artwork failure does not undo a successful shortcut import.
- DeckLink can save a choice of installed Proton or custom compatibility tool and apply it through a supported live client. Use Steam's internal tool ID, not its display label. Reset means restoring Steam's default choice, not selecting another tool. Offline imports do not edit compatibility mappings.

See [`artwork/`](../crates/decklink/src/artwork/), [`offline_artwork.rs`](../crates/decklink/src/steam/offline_artwork.rs) and [`compatibility.rs`](../crates/decklink/src/steam/compatibility.rs).
