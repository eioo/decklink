# Game discovery

DeckLink scans user-approved folders and removable media without running any files. Manual executable selection remains available when scanning misses a game or recommends the wrong target.

## From folder to Library card

1. Validate and canonicalize roots. Walk off the UI thread, skip symlinks, deduplicate overlapping paths, and return partial results with warnings on cancellation or limits. Keep original paths for display; reject non-UTF-8 paths rather than silently changing them.
2. Inspect Windows `.exe` headers for PE and executable Linux files for ELF. Bound directory traversal and metadata reads. Don't scan the whole disk or follow Wine prefixes by default.
3. Group targets by installation using layout, wrapper and engine evidence. Match Unity executable stems to `_Data` directories, for example, and retain Unreal bootstraps alongside shipping binaries when both are plausible. Treat crash reporters, installers and runtimes as auxiliary; don't globally exclude common folders such as `bin`.
4. Rank a suggested target and keep alternatives. The Library shows one card per installation. User-confirmed selections and edits survive rescans; unavailable media does not remove Steam shortcuts.
5. The inspector's **Detection details** disclosure shows engine, role, confidence labels, evidence, reasons, PICS validation and an identity editor for local App ID, SteamGridDB game ID and SteamGridDB name. Identity edits are saved in DeckLink only; **Validate with PICS** checks the drafted App ID and reports status without applying PICS launch arguments.

The scan and grouping implementation lives in [`crates/decklink/src/discovery/`](../crates/decklink/src/discovery/). Check its rules and tests before changing heuristics. A high score is a recommendation, not proof the game launches.

## Display title ownership

- The installation title is the display name for the card, inspector and import.
  Candidate titles mirror it so identity and offline import see the same name.
- Editing “Display name” is an installation rename, even when the inspector was
  opened from a non-preferred target. DeckLink writes the installation decision
  and the candidate override together.
- An explicit installation title wins over candidate titles during merge.
- Legacy candidate-only renames are promoted only when the recommended target’s
  candidate title differs from the scan title. Saving launch options alone must
  not rename an installation.
- Manual executables use the reserved `manual` installation id; don’t compare it
  as a literal at call sites.

## Identity and duplicates

- Local identity can come from manifests, `steam_appid.txt`, GOG metadata, desktop entries or bounded executable metadata. Keep it separate from installed Steam shortcut matching.
- The Steam catalog suggests an official AppID. Where available, Steam Product Info (PICS) `config.launch` can corroborate a relative executable path. Don't copy its launch arguments automatically or infer Steam ownership from an AppID.
- Match existing non-Steam shortcuts against the confirmed account. A path match can identify an existing shortcut; a name match alone is a conflict for review, not permission to overwrite. A matched shortcut whose saved DeckLink title, executable, working directory, launch arguments or compatibility tool differs from Steam reports `Needs sync` beside `In Steam` and is filterable in the toolbar.

## Regression fixtures

Use the [synthetic metadata fixtures](../crates/decklink/tests/fixtures/discovery/metadata/README.md) for parsing and the [synthetic layout fixtures](../crates/decklink/tests/fixtures/discovery/synthetic/README.md) for grouping and ranking. Build fixtures from invented titles and layouts, never from a personal games directory.
