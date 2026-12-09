# BoilR reference research

Upstream: <https://github.com/PhilipK/BoilR>. Read-only clone at
`boilr-reference/`, ignored by DeckLink Git.

Inspected revision: `ae7fb45e11637cbd390d56fd276cb477bf4af030`
(2026-11-30, `tauri-v2.0.0-beta.2-39-gae7fb45`). Findings below come from
reading that revision and the `steam_shortcuts_util` 1.1.9 crate it depends
on. They were not verified against a Deck or a real Steam-generated fixture.

## Licences

- The repository contains `LICENSE-MIT.txt` and `LICENSE-APACHE.txt` but no
  `license` field in its root `Cargo.toml` at this revision. Treat it as
  MIT OR Apache-2.0, subject to owner review before reuse.
- `steam_shortcuts_util` 1.1.9 declares `MIT OR Apache-2.0`. BoilR pins it via
  the workspace dependency.
- DeckLink does not copy BoilR source or use `steam_shortcuts_util`. The AppID
  and binary VDF behaviour was reimplemented independently against a synthetic
  fixture.

## Findings

| Topic | Commit/path/symbol | Verified behaviour | DeckLink decision |
| --- | --- | --- | --- |
| Steam paths | `crates/boilr-core/src/steam/utils.rs::get_default_location` | Uses `$HOME/.steam/steam` when it exists, otherwise `$HOME/.var/app/com.valvesoftware.Steam/.steam/steam`. Does not probe `~/.local/share/Steam` or `~/.steam/root` explicitly. | Probe all documented roots, resolve symlinks, and require an explicit target before writes. |
| Account mapping | `get_shortcuts_paths` in the same file | Enumerates `userdata/*` directories, skips folder `0`, treats the folder name as the account ID. Does not read `loginusers.vdf`; labels are unavailable. | Read `loginusers.vdf` for labels when possible, keep account IDs as strings, and ask the user to confirm even with one account. |
| Missing shortcut file | `get_shortcuts_for_user` | Creates `<userdata>/<id>/config` when the shortcut file is absent. A corrupt/unreadable file is an error. | Read-only discovery must never treat a missing or unreadable file as empty. Create only in an approved write transaction. |
| Binary VDF | `steam_shortcuts_util/src/shortcuts_parser.rs`, `shortcuts_writer.rs` | Tokens: `0x00` object begin, `0x01` string, `0x02` int32, `0x08` end. Top-level root is `shortcuts`; child keys are order indexes; fields use names such as `appid`, `AppName`, `Exe`, `StartDir`, `icon`, `LaunchOptions`; `tags` is nested. Files commonly end with extra `0x08` markers. | Own bounded read-only parser in `src-tauri/src/steam/binary_vdf.rs`. Preserve unknown keys, order and duplicate keys. |
| AppID | `steam_shortcuts_util/src/app_id_generator.rs::calculate_app_id` | `crc32(exe + app_name) \| 0x80000000`. No separator. BoilR passes the executable string as stored in the shortcut. | `src-tauri/src/steam/app_id.rs` implements the same formula; tests use independently calculated CRC-32 vectors. Confirm quoting against a real Steam fixture before M2. |
| Executable quoting | `src/platforms/standalone/game.rs::quoted_path`; Linux test fixtures | BoilR wraps standalone executables and start directories in double quotes. Steam-generated fixtures store `Exe` quoted, sometimes `StartDir` quoted and sometimes not. | Preserve the stored string. Do not normalise or re-quote during read. Store paths, never shell commands. |
| Unknown field preservation | `steam_shortcuts_util` parser/writer | Parser maps known fields into a struct; writer emits only that fixed field set. Unknown fields and duplicate keys are lost. The writer also encodes `AllowDesktopConfig`/`AllowOverlay` in a non-standard form compared with a Steam-generated fixture. | Do not use the crate for writes. Keep the full field tree for a future preserving serializer. |
| Artwork names | `crates/boilr-core/src/steamgriddb/image_type.rs::ImageType::file_name_no_extension` | `{id}p` portrait grid, `{id}` landscape grid, `{id}_hero`, `{id}_logo`, `{id}-icon`, legacy `{id}_bigpicture`. Artwork lives in `<userdata>/<id>/config/grid/`; extensions tried `png`, `jpg`, `ico`, `webp`. | Use the same unsigned decimal shortcut ID and verify the icon/extension conventions on the target Steam build. Preserve existing files unless replacement is approved. |
| Artwork installation | `crates/boilr-core/src/steamgriddb/downloader.rs` | Checks existing file stems, downloads missing categories, deletes files smaller than 2 bytes, and has no MIME/pixel validation or redirect-host checks. Icon field may be repaired from an existing grid icon. | Validate HTTPS hosts, content type, decoded dimensions and size. Cache separately; do not treat `-icon` as sufficient without verifying the shortcut icon field. |
| Steam process | `crates/boilr-core/src/steam/restarter.rs::ensure_steam_stopped` | Uses `sysinfo` to find processes named `steam`; runs `steam -shutdown`; waits up to 20 s; falls back to SIGQUIT/SIGKILL. | Detect and fail closed. Never force-kill Steam. Ask the user to exit and re-check paths/fingerprints before writing. |
| Flatpak Steam | `crates/boilr-core/src/steam/flatpak_steam.rs` | Detects a canonical path containing `.var/app/com.valvesoftware.Steam`. Rewrites `flatpak` shortcuts to `flatpak-spawn --host flatpak ...` and recalculates the AppID. | Handle deliberately in M2/M4. Do not silently rewrite arbitrary launch options. Verify process and path visibility inside the sandbox. |
| Sandbox permissions | `flatpak/io.github.philipk.boilr.yml`, `apps/boilr-tauri/flatpak/*.yml` | Requests read/write Steam roots, broad launcher folders, `/run/media:ro`, network, `org.freedesktop.Flatpak` talk access, X11/Wayland and input devices. | Start narrower: selected game roots read-only, selected Steam userdata write, network only for SGDB. Document every grant and test removable media. |
| Backups | `src/backups.rs::backup_shortcuts` | Copies `shortcuts.vdf` to a timestamped file in the BoilR config folder. No checksum verification, journal, atomic write or rollback. | Implement backup verification, staged writes, atomic rename, transaction journal and restore in M2. |
| Steam fields | `crates/boilr-core/src/sync/synchronization.rs::keep_steam_fields` | Preserves per-shortcut `openvr`, `LastPlayTime`, overlay, desktop-config and hidden flags from an existing entry with the same AppID. | Preserve unrelated fields and existing artwork. DeckLink ownership metadata must not depend on overwriting Steam fields. |
| Writing | `sync_shortcuts` / `save_shortcuts` | Reads every account, removes BoilR-tagged entries, appends new shortcuts, and writes with `File::create` plus `write_all`. Not atomic; does not re-read fingerprints before commit. | New implementation with preview, approval, stale-plan checks and recovery. |
| Installed games | `crates/boilr-core/src/steam/installed_games.rs` | Uses a substring parser for `libraryfolders.vdf` and `appmanifest_*.acf`. Fragile for escaped paths. | Not needed for MVP; parse with a real text VDF parser if detection later requires it. |
| Collections/Proton | `crates/boilr-core/src/steam/collections.rs`, `proton_vdf_util.rs` | BoilR writes collections and helps configure Proton. | Explicitly out of DeckLink MVP scope. |

## AppID details

At the pinned revision, BoilR's shortcut construction flows through
`Shortcut::new`, which calls `calculate_app_id(exe, app_name)`:

```text
id = (crc32_ieee(exe_bytes || app_name_bytes) | 0x80000000) as u32
```

The executable string is the one written to the `Exe` field. On Linux that
normally includes surrounding double quotes, so the quotes affect the hash.
BoilR's artwork lookup uses the resulting unsigned decimal ID. DeckLink records
the same assumption in `docs/STEAM_INTEGRATION.md` and tests it with known
vectors, but this still requires confirmation using a real Steam-generated
fixture before writes are enabled.

## Process detection and Flatpak constraints

- BoilR's process guard is more aggressive than DeckLink's intended policy:
  it can kill Steam after a shutdown request times out.
- Its Flatpak manifest does not restrict itself to selected game directories;
  that is unsuitable as a default for DeckLink.
- A Flatpak-packaged DeckLink may see a portal path that differs from the host
  path Steam needs. Shortcut paths must refer to paths visible to Steam.
- Steam running detection under Flatpak has not been verified at this revision.
  DeckLink should fail closed if it cannot establish Steam is stopped.

## Open questions from this review

1. Does the target Steam build hash the stored `Exe` including quotes for all
   shortcut forms, including manually edited entries?
2. Which icon file and shortcut `icon` field representation current Steam uses
   for non-Steam shortcuts in Desktop and Game Mode.
3. Whether `loginusers.vdf` reliably maps folder IDs to account labels across
   native and Flatpak Steam.
4. How Flatpak and SteamOS process visibility behave from DeckLink's eventual
   sandbox.
5. Exact unknown fields and tags current Steam writes that the synthetic
   fixture does not cover.

## Investigation commands

```sh
git -C boilr-reference rev-parse HEAD
git -C boilr-reference ls-files | rg -i 'steam|shortcut|grid|artwork|flatpak|license'
rg -n 'shortcuts\.vdf|loginusers|calculate_app_id|crc32|steamgriddb|_hero|_logo|flatpak-spawn' boilr-reference --glob '!Cargo.lock'
```

Additional references: <https://www.steamgriddb.com/api/v2>;
<https://v2.tauri.app/distribute/flatpak/>.

## Discovery reference research

Inspected for the evidence-based discovery design. These findings are from the
repositories at the revisions below; DeckLink does not copy source code or the
full rule corpus.

| Project | Revision | Licence | Relevant finding | DeckLink decision |
| --- | --- | --- | --- | --- |
| [SteamDatabase/FileDetectionRuleSets](https://github.com/SteamDatabase/FileDetectionRuleSets) | `243cf741921d2c8fd6b844f83831edf4692cf788` | MIT (SteamDB, 2021) | `rules.ini` matches filenames and directory paths. Engine rules are strong single-file signals; `Evidence` rules are combined in `tests/FileDetector.php::TryDeduceEngine`. Godot PCK detection pairs executable stems with PCK files and handles a single `data.pck`. | Implement a reviewed subset of engine signatures locally. Do not copy the full regex corpus. Use combined evidence where a single filename is weak. |
| [m4b/goblin](https://github.com/m4b/goblin) | `53f7fbbec00a1571492d51c6ec5a1dc244f53672` | MIT (m4b, 2016–2024) | Version `0.10.6`, MSRV 1.85. Parses PE resources including `RT_VERSION` / `StringFileInfo` (`ProductName`, `FileDescription`, `OriginalFilename`, etc.) and ELF `interpreter`, class and machine. | Preferred dependency for bounded PE version-resource and ELF metadata inspection. Disable unused Mach-O/archive features and cap file reads. |
| [CasualX/pelite](https://github.com/CasualX/pelite) | `0405493d08fd0ed5d637d61646545ae74811574b` | MIT | Version `0.10.0`, MSRV 1.93. `resources.version_info()` exposes fixed info, translations and string tables; the `pelite-cli version-info` command is the reference example. | Viable alternative for PE-only metadata. Do not add both goblin and pelite for the same job. |
| [xPaw/SteamAppInfo](https://github.com/xPaw/SteamAppInfo) | `7858626dc082a646cd6a5ffa7e3f132618845648` | MIT (SteamDB, 2020) | Documents and reads `appinfo.vdf` versions 39–42, including the v42 shard format, PICS token, SHA-1 fields and binary VDF data. | Useful reference for optional local `appinfo.vdf` identity evidence. Live PICS through `steamwire` remains the primary launch-configuration source. |
| [PhilipK/BoilR](https://github.com/PhilipK/BoilR) | `ae7fb45e11637cbd390d56fd276cb477bf4af030` | MIT OR Apache-2.0 (repository has both licence files) | Standalone scanner (`src/platforms/standalone/scanner.rs`) skips `steamapps`, hidden and `compatdata` directories, ignores 17 helper-name patterns, matches executables to an ancestor directory whose normalized name equals the executable stem, and keeps only the best executable per matched directory. It has no engine, PICS or wrapper model. | Do not copy the scanner. Its ancestor matching and helper list are useful negative evidence, but DeckLink must retain alternatives, handle nested `steamapps/common`, and not discard valid executables. |

### PICS and appinfo consequences

- `steamwire` already provides anonymous PICS product info and parses the
  `config.launch` tree into `KeyValue`. Use that path for launch evidence.
- Local `appinfo.vdf` parsing is optional identity evidence, not a requirement
  for launch-target detection. It must not be trusted as proof of ownership.
- Steam PICS launch paths are relative to the app's installation and may differ
  from a locally modified distribution. Match them as evidence, not truth.
- PICS launch arguments and executable commands are never executed or copied
  automatically into a shortcut.

### Engine rule consequences

- Unity: prefer the executable with a matching `<stem>_Data` directory and
  nearby `UnityPlayer.dll`; `UnityCrashHandler*.exe` is always helper evidence.
- Unreal: detect shipping executables and root bootstrap executables, retain
  both, and prefer the verified entry point from PICS/manifest/user evidence
  over file size.
- Godot: pair executable stems with PCK files; handle a single `data.pck`;
  investigate embedded PCK markers as bounded read-only evidence.
- GameMaker/RPG Maker/Ren'Py/Source/MonoGame: use combined layout evidence and
  retain runtime/editor/tool executables as auxiliary targets.
