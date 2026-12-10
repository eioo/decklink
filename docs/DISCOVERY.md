# Game discovery

DeckLink scans user-approved folders and removable media without running any files. Manual executable selection remains available when scanning misses a game or recommends the wrong target.

## From folder to Library card

1. Validate and canonicalize roots. Walk off the UI thread, skip symlinks, deduplicate overlapping paths, and return partial results with warnings on cancellation or limits. Keep original paths for display; reject non-UTF-8 paths rather than silently changing them.
2. Inspect Windows `.exe` headers for PE and executable Linux files for ELF. Bound directory traversal and metadata reads. Don't scan the whole disk or follow Wine prefixes by default.
3. Group targets by installation using layout, wrapper and engine evidence. Match Unity executable stems to `_Data` directories, for example, and retain Unreal bootstraps alongside shipping binaries when both are plausible. Treat crash reporters, installers and runtimes as auxiliary; don't globally exclude common folders such as `bin`.
4. Rank a suggested target and keep alternatives. The Library shows one card per installation. User-confirmed selections and edits survive rescans; unavailable media does not remove Steam shortcuts.

The scan and grouping implementation lives in [`src-tauri/src/discovery/`](../src-tauri/src/discovery/). Check its rules and tests before changing heuristics. A high score is a recommendation, not proof the game launches.

## Identity and duplicates

- Local identity can come from manifests, `steam_appid.txt`, GOG metadata, desktop entries or bounded executable metadata. Keep it separate from installed Steam shortcut matching.
- The Steam catalog suggests an official AppID. Where available, Steam Product Info (PICS) `config.launch` can corroborate a relative executable path. Don't copy its launch arguments automatically or infer Steam ownership from an AppID.
- Match existing non-Steam shortcuts against the confirmed account. A path match can identify an existing shortcut; a name match alone is a conflict for review, not permission to overwrite.

## Regression fixtures

Use the [synthetic metadata fixtures](../src-tauri/tests/fixtures/discovery/metadata/README.md) for parsing and the [collection manifest](../src-tauri/tests/fixtures/discovery/collection/README.md) for grouping and ranking. The collection labels are provisional and contain no game binaries; do not present benchmark results as real-world launch or identity accuracy.
