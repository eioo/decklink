# Code quality review

Date: 2026-12-09
Scope: `master` at `54919a8` (`feat: review and recover offline imports`), including
the M1 grouping, identity-validation and M2 offline-import work in the preceding
commits. Read-only review; no production code was changed.

Method: full read of the changed surfaces, targeted reads of their consumers,
and verification of every finding against the current source. The two largest
subsystems (`steam/offline_import.rs` and `features/import/`) were reviewed
module-by-module, then the surrounding state, IPC and persistence paths.

## Baseline

These checks currently pass:

| Check | Result |
| --- | --- |
| `bun run typecheck` | pass |
| `bun run lint` | pass |
| `bun run test` | pass, 8 files / 63 tests |
| `cargo clippy --all-targets -- -D warnings` | pass |

That is a good baseline. The findings below are primarily structural: the
implementation works, but several core flows are harder to change safely than
they need to be.

**Verdict: do not keep adding features to the current import, state and
identity paths without decomposition.** The highest-risk issues are a real
write race on the cached library, divergent duplicate identity rules between
Rust and the webview, and per-candidate edits that can be silently overwritten.
None of them are caught by the current tests.

## Remediation result

The findings in this review have been addressed and merged on `master`:

| Check | Result after remediation |
| --- | --- |
| `bun run typecheck` | pass |
| `bun run lint` | pass |
| `bun run test` | pass, 28 files / 140 tests |
| `bun run build` | pass |
| `cargo test` | pass, 279 tests / 9 ignored |
| `cargo clippy --all-targets -- -D warnings` | pass |
| `cargo fmt --check` | pass |

The remaining notes under each finding record accepted limits or newly found
follow-ups; they are not open blockers for the listed findings.

## Earlier-audit claims re-checked

- [x] `useScanRoots` still runs twice: `useLibrary.ts:149` and
  `SettingsScreen.tsx:154`. Two independent copies of the same server state.
- [x] Catalog status is still owned twice: `App.tsx:19` and
  `SteamCatalogSettings.tsx:33-70`, with separate 350 ms / 400 ms pollers.
- [x] Navigation still unmounts the inactive screen (`App.tsx:54`), so Library
  search, filter, view mode, selection and scroll reset after visiting Settings.
  This is a product decision; if it is not intended, keep both screens mounted
  or lift the view state.
- [x] The IPC cache pattern is still repeated across five hooks (see Q8). It is
  the strongest argument for one shared async-resource helper. A server-cache
  library (TanStack Query) would fit the data, but adding it is a dependency
  decision; Jotai is the wrong shape because this is async server data, not
  client state.

## Priority summary

| ID | Priority | Finding |
| --- | --- | --- |
| Q1 | P0 | Cached library writes are unsynchronised and share one temp path |
| Q2 | P0 | Duplicate identity (path/name) is implemented with different rules in four places |
| Q3 | P0 | Installation title overwrites a saved per-candidate title |
| Q4 | P1 | `ImportReviewDialog.tsx` is 1,121 lines and mixes four responsibilities |
| Q5 | P1 | `offline_import.rs` is 942 lines with duplicated rollback paths |
| Q6 | P1 | Four hand-rolled modal shells and focus traps |
| Q7 | P1 | The IPC contract has three parallel implementations; mocks ship in release |
| Q8 | P1 | Shared server state is fetched by independent hook copies |
| Q9 | P1 | Commands rebuild the whole library just to check one candidate id |
| Q10 | P1 | Target resolution re-parses every Steam account on every call |
| Q11 | P1 | Transaction statuses and skip reasons are stringly typed |
| Q12 | P2 | `filterCandidates` is dead production code; a test-only abstraction |
| Q13 | P2 | `ErrorBanner` exists but banners are re-implemented in at least eight files |
| Q14 | P2 | Four title/path normalisers with subtly different semantics |
| Q15 | P2 | The prepared catalog codec duplicates `Entry` field order by hand |
| Q16 | P2 | Artwork credentials use separate locks with a torn-read window |
| Q17 | P2 | Confidence is stored three overlapping ways per candidate |
| Q18 | P2 | Corrupt recovery journals are silently omitted from the backup list |
| Q19 | P2 | Scanner and finalise are long functions with boolean-limit soup |
| Q20 | P2 | Avoidable sequential I/O in artwork, CDP verification and catalog lookup |
| Q21 | P2 | Missing CI gate and missing tests around the risky write paths |
| Q22 | P0 | Saving a launch target drops persisted ignored-target decisions |
| Q23 | P1 | Selection is not pruned after a rescan or removal |
| Q24 | P1 | A failed target save leaves the optimistic choice/selection in place |
| Q25 | P1 | Protected writes default `confirm` to `true` in the bridge |
| Q26 | P2 | `libraryRef` mirrors state and can drop optimistic import statuses |
| Q27 | P2 | "Try again" actions do not retry the failed operation |
| Q28 | P2 | Presentation maps, status labels and batch summaries are duplicated |
| Q29 | P2 | Type contracts leave optional and duplicated states representable |
| Q30 | P2 | `ArtworkPicker` resets ten state fields by hand across effects |

## Progress tracker

Check an item only when the fix and its regression test are merged.

- [x] Q1 — synchronise cached-library writes; unique temp names
- [x] Q2 — one executable/title identity rule shared by Rust and preview
- [x] Q3 — define candidate vs installation title precedence
- [x] Q4 — decompose `ImportReviewDialog`
- [x] Q5 — decompose `offline_import`
- [x] Q6 — shared dialog shell and focus trap
- [x] Q7 — one IPC bridge/fake; lazy-load preview; remove release mocks
- [x] Q8 — one owner for scan roots and catalog status; shared async hook
- [x] Q9 — stop rebuilding the library for id checks
- [x] Q10 — cheap target-path resolution
- [x] Q11 — typed import statuses and skip reasons
- [x] Q12 — remove or wire `filterCandidates`
- [x] Q13 — reuse `ErrorBanner`
- [x] Q14 — consolidate title/path normalisers into named discovery folds
- [x] Q15 — schema-checked prepared catalog cache
- [x] Q16 — single credential-cache lock
- [x] Q17 — remove redundant confidence fields
- [x] Q18 — surface unreadable recovery journals
- [x] Q19 — split scanner and finalise
- [x] Q20 — parallelise/prefetch independent I/O
- [x] Q21 — CI gate, risky-write regression tests and oversized screen suites split
- [x] Q22 — preserve ignored targets when changing launch target
- [x] Q23 — prune selection and use the real count in the rail
- [x] Q24 — roll back optimistic target changes on failure
- [x] Q25 — require explicit confirmation for protected writes
- [x] Q26 — remove the `libraryRef` mirror
- [x] Q27 — wire real retry actions or label them Dismiss
- [x] Q28 — consolidate presentation maps and batch summaries
- [x] Q29 — tighten optional/duplicated wire types
- [x] Q30 — extract artwork-picker state

---

## P0 findings

### Q1. Cached library writes are unsynchronised and share one temp path

`commands/discovery/identity.rs:97-105` loads `library-snapshot.json`, mutates
the installations and saves it. The background scan worker writes the same file
at `commands/discovery/scan.rs:164-168`. Neither path takes a shared lock:
`DiscoveryState` has locks for roots and overrides, but not for the snapshot.

`storage/atomic.rs:19` builds the temp name from the process id only:

```rust
let temporary = path.with_file_name(format!(".{file_name}.{}.tmp", std::process::id()));
```

Two writes in the same process therefore target the same temp file. One rename
can fail, or an older document can be published over a newer one. The failure is
then swallowed by `let _ = save_cached_snapshot(...)` at `scan.rs:168`, so a
scan can succeed while its cached result disappears.

This is exactly the kind of problem the import code is careful about (stale
plans, fingerprints, journals), but the library cache has none of that care.

Remedy:

- Own the snapshot through one `Mutex`/`RwLock`-guarded store in
  `DiscoveryState`; read-modify-write under that lock.
- Make `write_atomic` use a unique temp name per call (atomic counter or random
  suffix), and return the error instead of discarding it at the call site.
- Add a regression test that runs two writes concurrently and asserts the
  latest durable document.

### Q2. Duplicate identity uses four different rules

The same question - "is this the same executable or display name?" - is answered
four ways:

| Location | Rule |
| --- | --- |
| `discovery/duplicates.rs:112` | `trim().to_lowercase()` (Unicode) |
| `discovery/duplicates.rs:116` | strip quotes, canonicalise, lower-case Windows paths |
| `steam/offline_import.rs:446-476` | `eq_ignore_ascii_case`, and a second `path_key` without quote stripping |
| `src/features/import/ImportReviewDialog.tsx:86-130` | regex quote strip + `toLocaleLowerCase` |
| `src/features/library/useLibrary.ts:41-42` | another regex quote strip |

The consequence is visible, not theoretical. A non-ASCII title such as
`Ünïcode Quest` folds differently in Rust (`to_lowercase`) and with
`eq_ignore_ascii_case` (offline import). A stored executable with quoted
`"..."` is normalised by duplicate matching but not by offline `path_key`. The
Library can therefore show "name conflict" while the offline planner accepts the
same title, or vice versa. The live and offline frontend paths can disagree for
the same reason. The existing tests assert each rule separately, so nothing
proves they agree.

Duplicate identity is domain policy and should live in one place in Rust. The
webview should display a decision, not recompute it.

Remedy:

- Add `steam/paths.rs` (or `discovery/identity_key.rs`) with one
  `executable_key(&str) -> String` and one `title_key(&str) -> String`.
- Use it in discovery matching, offline planning and live-shortcut checks.
- Have the live/offline commands return the duplicate decision or use the same
  Rust rule during planning; keep the frontend preview client only as a mirror.
- Add a table test with quoted paths, Windows separators, Unicode titles and
  surrounding whitespace, and assert every call site agrees.

### Q3. Installation title overwrites a saved candidate title

`commands/discovery/library.rs:145-183` validates and persists a per-candidate
title. `discovery/merge.rs:19` applies candidate overrides first, then
`merge.rs:34-41` overwrites every candidate in the installation with the
installation title whenever an `InstallationOverride.title` exists:

```rust
if let Some(title) = &decision.title {
    installations[installation_index].title = title.clone();
    for candidate in &mut candidates {
        if candidate.installation_id == decision.id {
            candidate.title = title.clone();
        }
    }
}
```

So editing a single game's title appears to save, then reverts on the next
merge as soon as the installation has a title. There is no test for this
precedence.

Remedy: make precedence explicit and encode it in one place. Either per-candidate
titles win over installation titles, or the candidate-level title is removed
from the edit surface. Add a merge test with both overrides present.

### Q22. Changing a launch target silently erases ignored-target decisions

`LibraryScreen.tsx:339-349` builds the save payload from `group.targets`:

```ts
ignoredTargetIds: group.targets
  .filter((candidate) => candidate.ignored)
  .map((candidate) => candidate.id),
```

But `buildLibraryGroups()` excludes ignored and auxiliary candidates at
`libraryGroups.ts:22-25` whenever "Show helpers" is off (the default). The
displayed group therefore contains no ignored candidate, so this filter always
produces `[]`, and `update_installation` persists that empty list over the
user's earlier decisions. The next render resurrects the helpers the user
explicitly hid.

`alternativeTargetIds` has the same visible-subset problem: hidden helpers are
neither alternatives nor ignored, so they fall back to defaults.

This is the most user-visible data-loss bug in the review: it silently reverses
a persisted choice during an unrelated action.

Remedy: build the save payload from every candidate for that installation
(`candidates.filter((candidate) => candidate.installationId === installation.id)`),
not from the filtered group; or carry the full candidate set on `LibraryGroup`
separately from the visible targets. Add a regression test with an ignored
target and helpers hidden.

---

## P1 findings

### Q4. `ImportReviewDialog.tsx` is 1,121 lines

`src/features/import/ImportReviewDialog.tsx` is the only file above the 1k
threshold and it crosses it because one component owns:

1. loading Steam status, live shortcuts and the offline plan (`399-432`);
2. duplicate and ready-set derivation (`90-347`);
3. live import with bounded artwork concurrency, progress and per-game
   outcomes (`527-701`);
4. offline plan/apply with path-to-candidate reconciliation (`434-525`);
5. artwork-only updates for existing shortcuts (`703-802`);
6. dialog focus management and presentation (`810-1121`).

The execution functions mutate shared counters (`added`, `warnings`, `failed`,
`artworkApplied`) from concurrent artwork tasks and update five different state
cells. It is manageable today, but every new import policy has to thread through
the same 1,100-line file.

Suggested split, preserving behavior:

| Module | Responsibility |
| --- | --- |
| `import/duplicates.ts` | path/name comparison, live and offline duplicate classification |
| `import/useImportReview.ts` | load status/shortcuts/plan, derive `items`, `readyIds`, warnings |
| `import/useImportRunner.ts` | live/offline/artwork execution, progress, outcomes, summary |
| `import/ImportState.tsx` | the per-game status label |
| `import/ImportReviewRow.tsx` | one review row |
| `ImportReviewDialog.tsx` | shell, header, footer and composition only |

This also gives the runner a natural seam for tests: the current component test
has to drive the whole dialog to exercise batch logic.

### Q5. `steam/offline_import.rs` is 942 lines with duplicated rollback paths

The module contains wire types, planning, validation, the transaction writer,
verification, rollback, backup creation, journal persistence, backup listing and
restore, plus 258 lines of tests. The apply function repeats the same
rollback/status/message block twice (`170-320`, especially `254-306`).

Suggested split:

- `offline_import/model.rs`: drafts, plans, outcomes, typed statuses.
- `offline_import/planner.rs`: validation, duplicate policy, plan construction.
- `offline_import/transaction.rs`: fingerprint, backup, atomic replace, verify,
  rollback; one `commit()` returning a typed outcome.
- `offline_import/journal.rs`: typed journal, list, restore, backup id
  validation.

The duplicated rollback block then collapses into one helper, and the recovery
paths become testable without building a full plan.

### Additional findings from Q5

- Fixed: a failed post-write verification read now takes the same rollback path
  as a failed verification instead of leaving the journal at `prepared`.
- Fixed: backup ids include a process-local sequence in addition to the
  millisecond and process id, so two commits in the same millisecond cannot
  reuse one backup directory. A regression test covers the id collision.

### Q6. Four modal shells and focus traps

`ImportReviewDialog.tsx:810-929`, `CandidateEditor.tsx:259-317`,
`ArtworkPicker.tsx:323-371` and `SteamMatchDialog.tsx:42-81` each implement:

- the overlay and click-outside close;
- `role="dialog"`, `aria-modal`, labelled-by and Escape handling;
- a tab-cycle focus trap;
- initial focus and focus restoration;
- the same raised surface, 8px radius and `0 18px 48px` shadow.

This is an accessibility-sensitive behavior duplicated four times; a fix to
one trap will not reach the others. `DESIGN.md` already describes a single
dialog pattern, and `AGENTS.md` explicitly asks for a shared component rather
than a forked lookalike.

Remedy: add `src/components/Dialog.tsx` (or a `Modal` with the existing look)
that owns the surface, overlay, focus trap, Escape and restoration. Keep the
header/body/footer as slots so the existing layouts stay unchanged. Migrate the
four call sites one at a time.

### Q7. Three implementations of the IPC surface

`src/lib/ipc/contract.ts` defines roughly 40 operations. They are implemented
three times:

- `src/lib/ipc/index.ts` (409 lines): `isTauri()` branch plus `invoke(...)`;
- `src/lib/ipc/mock.ts` (862 lines): in-memory browser preview;
- `src/test/api.ts`: a second in-memory fake for tests.

TypeScript catches a missing method, but not behavioral drift. Confirmed
divergences:

- `mock.ts:351-392` has no `app_id_collision` or `duplicate_in_plan` reason, and
  `applyOfflineImport` (`394-459`) silently drops duplicates instead of
  returning skipped entries with reasons.
- `mock.ts:538-541` records a confirmed Steam match, but `applyOfficialArtwork`
  (`813-829`) ignores it.
- `mock.ts:655-700` ignores `alternativeTargetIds` and never updates
  `installation.targets`.
- `src/test/api.ts:98-113` duplicates the `offlinePlan` fixture already in
  `ImportReviewDialog.test.tsx:45-63`.

Additionally, `index.ts` imports `createMockApi` statically and constructs it at
module load. The Tauri release therefore carries the whole preview layer and its
fixture data even though it can never call it.

Remedy:

- Keep `DeckLinkApi` as the single contract.
- Build one preview factory and let the test API start from it and override only
  the methods a test needs, instead of reimplementing every method.
- Load the preview module lazily in the `!isTauri()` branch so the release bundle
  does not include mock data.
- If the invoke wrapper stays repetitive, introduce one typed helper
  (`invokeOrPreview`) rather than 40 hand-written branch bodies. Keep the
  command names and argument shapes explicit.

### Q8. Shared server state is fetched by independent hook copies

Three related problems:

1. `useScanRoots` is instantiated twice: `useLibrary.ts:149` and
   `SettingsScreen.tsx:154`. They are independent copies of the same data.
2. Catalog status is owned twice: `App.tsx:19` through `useCatalogBootstrap`,
   and inside `SteamCatalogSettings.tsx:33-70` with its own fetch and 400 ms
   poll (the App poller uses 350 ms). "Refresh now" in Settings updates only the
   Settings copy; the Library status rail is fed by the App copy and will not
   reflect that action until its own next poll.
3. Five hooks repeat the same fetch/loading/error/reload pattern:
   `useScanRoots`, `useCandidateArtwork`, `useSteamOverview`,
   `useCatalogBootstrap` and `useLibrary`. `useSteamOverview.ts:26-39` also
   re-implements error extraction instead of using `errorMessage`.
4. The scan poller re-arms on every status object (`useLibrary.ts:260-299`,
   dependency `job`), so the intended 500 ms cadence restarts at 300 ms after
   each poll. `ArtworkSettings.tsx:56-99` and `SteamCatalogSettings.tsx:33-70`
   add two more independent loaders for settings data.

Remedy: introduce one small `useAsyncResource` helper for the fetch/loading/error
part, and one owner (App-level state/context or a provider) for scan roots and
catalog status. Pass the mutation functions down. This removes the duplicate
pollers without adding a state-management dependency.

Do not add Jotai for this: the state is async IPC results, not client state.
TanStack Query/SWR would solve it, but it is a new dependency and should be a
separate decision; the project docs currently prefer React-local state until
measurements justify more.

### Q9. Commands rebuild the whole library to check one id

`commands/artwork.rs:223-230` and `420-427` call `build_library` (merge of the
scan snapshot, candidate overrides, installation decisions and Steam shortcut
matching) solely to assert that a candidate id still exists. The same pattern
appears in the installation-edit command (`commands/discovery/library.rs:220-303`),
which performs about 80 lines of validation and decision merging in the command
layer.

This is both slow and architecturally inverted: commands should resolve paths,
call a domain service, and serialize the result.

Remedy: add a cheap `candidate_exists`/`find_candidate` query over the merged
snapshot (or a repository abstraction), and move installation-edit
validation/canonicalisation into a domain function. A single library read per
command then becomes a lookup.

### Q10. Target resolution re-parses every Steam account

`steam/targets.rs:150-174` resolves a selected account path by calling
`detect_overview(home)`, which reads and parses every account's `shortcuts.vdf`
to produce labels and counts, then discards all of it to build one path.
`read_shortcuts_for_target` calls that resolver and then parses the selected
file again. Callers include every library read, every official-artwork
application, offline planning, apply and restore.

Remedy: split the cheap path resolver (validate installation/account ids and
check the directory) from `detect_overview` (labels and counts for Settings).
Read/write paths should only touch the selected account file. This removes
multiple full Steam-tree walks from the common library and import flows.

### Q11. Stringly typed statuses and reasons

The transaction state machine is encoded in strings:

- `steam/offline_import.rs:59` `SkippedShortcut.reason: String` with
  `"already_in_steam"`, `"name_conflict"`, `"app_id_collision"`,
  `"duplicate_in_plan"` written at `446-466` and `146-147`.
- `offline_import.rs:88` `ImportBackupSummary.status: String` and the internal
  journal status with `"prepared"`, `"committed"`, `"failed"`,
  `"needs_recovery"`, `"restored"` written at `259-308`, `373`, `402`, `621`.
- The TypeScript mirror (`types/steam.ts:113-140`) also uses `string`, and
  `ImportReviewDialog.tsx:123-128` switches on raw reason strings.

A typo becomes a silent state-machine failure. Tests currently assert the
strings, which preserves the bad contract.

Remedy: `enum SkipReason` and `enum ImportStatus` with `serde(rename_all)`,
typed in Rust and mirrored as unions in TypeScript. Make `restore` match
exhaustively. This is a small change that removes a whole class of drift.

### Q23. Selection is not pruned when candidates disappear

`LibraryScreen.tsx:131` stores selected ids as a set and never removes ids that
no longer exist. `selectedCandidates` (`178-187`) filters against the current
library, but the rail receives `selected.size` (`819`) and the import button is
enabled from that raw count (`LibraryStatusBar.tsx:129-151`). After a rescan
that drops a game, or after removing a manual selection, the rail can read
"1 game selected" while `reviewImport()` sees zero candidates and does nothing.

Remedy: prune selection against current candidate ids, ideally in a small
`useLibrarySelection` hook, and pass `selectedCandidates.length` to the rail.
Add a test that removes a selected candidate and asserts the rail/button state.

### Q24. A failed target save leaves the optimistic choice in place

`changeTarget()` updates `targetChoices` and `selected` before awaiting
`saveInstallation()` (`LibraryScreen.tsx:306-359`). On rejection it only sets
`targetError`; the card and selection continue to show a choice that was not
persisted. The user sees an error banner and a UI that claims the opposite.

Remedy: snapshot the previous choice/selection and restore them on failure, or
await the save and apply the returned library snapshot. Add a rejection-path
test.

### Q25. Protected writes default confirmation to `true` in the bridge

The contract marks confirmation optional:

```ts
applyOfflineImport(plan: OfflineImportPlan, confirm?: boolean)
restoreImportBackup(backupId: string, confirm?: boolean)
```

and `src/lib/ipc/index.ts` defaults both to `true`. `createLiveShortcut` and
`applyLiveArtwork` do not expose a confirmation argument at all; the bridge
injects `confirm: true` before invoking Rust. Rust still enforces `confirm`, but
the webview type system no longer forces the caller to make an explicit
decision. Any future call site gets an authenticated write by omission.

The current callers do pass `true` explicitly, so this is a contract hardening
issue rather than an active bypass.

Remedy: make confirmation a required argument in `DeckLinkApi`, pass it through
for every protected command, and never default it to `true` in the bridge.
Add a contract test that omission fails to type-check (or is rejected at
runtime for the mock).

---

## P2 findings and cleanups

### Q12. `filterCandidates` is dead production code

`libraryFilters.ts:24-55` defines `filterCandidates`, but no production module
uses it. Its only consumer is `libraryFilters.test.ts:54-69`. The real Library
filtering is reimplemented in `libraryGroups.ts:86-130` (`filterGroups`) with
the same status predicates and text matching.

So the test verifies a function users never run, while the function they do run
is untested. Either have `filterGroups` use `filterCandidates` for each group's
targets, or delete `filterCandidates` and move those tests to `filterGroups`.

The same "test-only surface" pattern appears in `useCandidateArtwork.save` and
`clear` (never called), `useLibrary.removeRoot`/`reloadRoots` (exposed but
unused by the Library) and `libraryFilters.roleLabel` (duplicated locally in
`InstallationDecision`). Delete them or wire them; dead exports make the public
surface look larger than the real one.

### Q13. `ErrorBanner` is bypassed in at least eight files

`components/ErrorBanner.tsx` exists and is used by the Library screen, but the
same danger surface is hand-rolled in `SettingsScreen.tsx:212-221` and
`284-290`, `ImportBackups.tsx:128-137`, `SteamCatalogSettings.tsx:116-126`,
`ArtworkMatchSearch.tsx:49-58` and `122-130`, `ArtworkGallery.tsx:80-88`,
`CandidateArtworkPanel.tsx:88-94`, `CandidateEditor.tsx:489-495` and
`ArtworkPicker.tsx:427-433`. Several omit the icon or retry affordance, so the
error state is inconsistent.

Remedy: reuse `ErrorBanner` for banner-level errors and add only a compact
variant if the inline fields genuinely need one. This is also a `DESIGN.md`
contract issue: one error pattern, not one-off utility clusters.

### Q14. Four title/path normalisers

Beyond the duplicate-identity split in Q2, the discovery layer has four
normalisers: `discovery/roles.rs:286`, `discovery/identity.rs:390`,
`discovery/candidate.rs:174` and `discovery/duplicates.rs:112`. They differ in
whether they remove version decoration, punctuation or separators. That may be
intentional, but nothing documents or tests which comparison uses which rule.

Remedy: one `discovery/text.rs` exposing named folds (`fold_title`,
`fold_title_without_decorations`, `fold_path`), with tests per fold. Replace the
private copies. `steam/live/shortcuts.rs:230` and
`steam/shortcuts.rs:29-34` should share one `unquote_executable`.

### Q15. The prepared catalog codec duplicates `Entry` by hand

`catalog/matcher/prepared.rs:20-58` encodes `CatalogGame` and `Entry` field by
field, and `60-162` decodes them in the same order. Nothing derives or checks
that mapping against the Rust type. Adding an `Entry` field without bumping
`VERSION` leaves old caches passing the checksum and decoding misaligned.

Remedy: derive the codec from a dedicated serialized struct, or include a schema
hash of `Entry` in the header so a stale cache is rejected mechanically. Add a
test that adding a field changes the header/fingerprint.

### Q16. Artwork credential state has a torn-read window

`ArtworkState` (`commands/artwork.rs:47-54`) holds `key: RwLock`,
`storage: RwLock`, `credentials_lock: Mutex` and `credentials_loaded:
AtomicBool`. Writers update key and storage under separate locks
(`124-134`, `614-639`), while `status` (`643-658`) reads them without holding
`credentials_lock`. A concurrent reader can observe the new key with stale
storage (for example `configured = true, storage = session`).

Remedy: one `RwLock<CredentialCache { key, storage, loaded }>`; the lock then
guards the invariant, not just the fields.

### Q17. Confidence is stored three overlapping ways

`discovery/finalize.rs:146-159` computes `launch_confidence` and
`legacy_confidence` with identical expressions, and both mirror the
recommended-case `selection_confidence`. `candidate.rs:71-75` then serializes
five confidence fields that encode one decision.

Remedy: keep `selection_confidence` and `launch_confidence`, delete the
redundant fields, and derive any legacy shape at the serialization boundary if
old snapshots still need it.

### Q18. Corrupt recovery journals are silently omitted

`steam/offline_import.rs:332-334`:

```rust
let Ok(journal) = read_journal(&entry.path()) else {
    continue;
};
```

A user who needs recovery sees "no backups" if the only journal is damaged.
Everywhere else in the codebase parse errors are surfaced with a warning.

Remedy: return the readable summaries plus explicit unreadable entries (or a
warning list containing the directory name). Never let a recovery UI hide a
damaged recovery record.

### Q19. Scanner and finalise are long functions

`discovery/scanner.rs:117-310` interleaves cancellation, entry/limit accounting,
directory sorting, layout recording, symlink and type filtering, metadata reads,
canonicalisation, deduplication and draft creation in one nested loop with five
flags. `discovery/finalize.rs:16-273` does grouping, engine detection, identity,
role assignment, confidence, reasons, candidate construction and installation
construction.

These are correctness-sensitive and hard to test in isolation.

Remedy: extract `consider_entry(...) -> EntryDecision` and
`analyze_installation(...) -> (Vec<ScanCandidate>, Installation)`. This also
creates the seam for per-root parallelism later.

### Q20. Avoidable sequential I/O

- `steam/live/artwork.rs:114-177` downloads and prepares up to five artwork
  categories one after another. The downloads are independent; a bounded
  prefetch (`join_all`) followed by the existing serial Steam writes would cut
  apply latency without changing write behavior.
- `shortcut_write.rs:366-396` and `compatibility_write.rs:133-150` poll by
  opening a fresh CDP WebSocket per attempt (up to 15). `shortcuts.rs:162-179`
  already shows a JS-side wait pattern; reuse it, or keep one scoped connection
  for a verification sequence.
- `catalog/matcher.rs:122-124` `game()` linearly scans all games and is called
  per saved match; add an `app_id -> index` map.
- `commands/artwork.rs` constructs a fresh HTTP client per command (lines 173,
  189, 204, 248, 308, 322), discarding connection pools.

None of these are correctness bugs. They are the difference between "works on a
fixture" and "feels immediate on a Deck".

### Additional findings from Q20

- `commands/artwork.rs` `steamgriddb_official_artwork` still requests the five
  SteamGridDB categories one after another. The calls are independent, but they
  share one API key, so any future parallelism should use the same small bound
  and the shared client rather than the unbounded `join_all` first suggested.
  It was left serial here because the per-key request budget is not documented
  in the repo.
- `catalog/matcher/prepared.rs` constructs `CatalogIndex` field by field, so
  every index field must be added in two places. The new `app_ids` map is
  derived from `entries` on load to keep that duplication contained; a single
  `CatalogIndex::from_entries` constructor would remove it entirely.

### Q21. Test and CI gaps

The most important gaps are around the risky write paths:

- No rollback-failure (`needs_recovery`), journal-write-failure, backup-integrity
  or concurrent-apply test in `offline_import`.
- No merge-precedence test for candidate title versus installation title (Q3).
- No concurrent-write test for the cached library (Q1).
- No test that the four duplicate-identity rules agree (Q2).
- `shortcut_write.rs` has no test for `ensure_no_duplicate` or the verify loop.
- `steam/live/artwork.rs` only tests image preparation; the verification
  aggregation and refresh/retry branch are untested.
- The frontend test API (`src/test/api.ts`) duplicates all mock methods, so it
  drifts silently from both the mock and the real commands.
- The screen suites are oversized and fixture-brittle: `LibraryScreen.test.tsx`
  is 763 lines, `ImportReviewDialog.test.tsx` 527 and `SettingsScreen.test.tsx`
  373. Live-shortcut, artwork-result and installation literals are repeated
  across cases, and some assertions depend on mock counts ("9 games",
  "10 candidates"). Split by concern and add fixture factories
  (`liveShortcut()`, `steamOverview()`, `importPlan()`).

There is also no workflow that runs the frontend or Rust test suites. The two
existing workflows only publish the catalog and build the AppImage. Add a
`pull_request` workflow that runs `bun run typecheck`, `lint`, `test`, `build`,
`cargo fmt --check`, `clippy -D warnings` and `cargo test`. That is the cheapest
way to stop structural regressions from accumulating.

### Q26. `libraryRef` mirrors state and can drop optimistic import statuses

`useLibrary.ts:153` keeps `libraryRef`, updated by an effect at `179`.
`markImported()` updates state optimistically, but `applyLibrary()` and the
post-scan merge read `libraryRef.current` (`233`, `312`). If a mutation result
arrives before the mirror effect catches up, the merge is computed from the
pre-import library and can drop the `in-steam` statuses just set.

Remedy: remove the ref and perform merges inside functional `setState`
(`previous => mergeKnownInSteam(previous.library, next)`). One source of truth,
no render lag.

A related fallback is unsafe: `libraryFromSnapshot()` (`useLibrary.ts:26-39`)
fabricates a `"local"` target with `confirmed: false` and drops `shortcuts`/
`shortcutMatches` when `listLibrary()` fails after a scan. Merge the
`DiscoverySnapshot` into the previous `LibrarySnapshot` instead of constructing
a partial one.

### Q27. "Try again" actions do not retry the failed operation

In `LibraryScreen.tsx:683-696`, the target-save banner retries by clearing the
error, and the roots banner retries by opening the folder picker instead of
reloading roots. The recovery affordance is misleading.

Remedy: wire the actual retry callback, or label these actions "Dismiss" and
keep the retry only where it exists. Do this in the shared error-row component
proposed in Q13.

### Q28. Presentation maps, status labels and batch summaries are duplicated

- `InstallationDecision.tsx:16-52` redefines engine and role labels already in
  `libraryFilters.ts:107-136`, with different copy ("MonoGame/FNA" vs
  "MonoGame", "Dedicated server" vs "Server").
- `LibraryCard.tsx` and `LibraryRow.tsx` repeat the same metadata block,
  launch-target `Select` and edit action; `ArtworkMatchSearch.tsx:79-96` forks
  `SearchField`.
- `LibraryScreen.tsx:266-289`, `ImportReviewDialog.tsx:503-511`, `680-698` and
  `790-799` all hand-format "X of Y games", warnings and failures. Four batch
  flows repeat the `{completed,total}` state.
- `GameCover.tsx` and `StatusBadge.tsx` import label maps from
  `features/library/libraryFilters`, so shared components depend upward on a
  feature module.
- `InstallationDecision.tsx:273,306` formats IPC failures with `String(caught)`
  (which can produce `[object Object]`) and converts App ID/SGDB fields with
  `Number()` without checking the result before saving.

Remedy: one neutral presentation module for engine/role/kind/status labels,
`formatBatchSummary` plus `runBatch`/`useBatchProgress`, and small shared
presentational pieces (`LaunchTargetSelect`, `LibraryItemMeta`, `StatusLabel`).
A shared control set should not import a feature's filtering module.

### Q29. Type contracts leave optional and duplicated states representable

- `types/library.ts:154-162` marks `installations`, `shortcuts` and
  `shortcutMatches` optional even though Rust always sends them.
- `LiveShortcutDraft` and `OfflineShortcutDraft` are identical
  (`types/steam.ts:81-102`).
- `SteamTarget` (`types/library.ts:128-133`) and `SteamTargetSelection`
  (`types/steam.ts:17-21`) describe the same selection with different optionality.
- Installation membership lives in both `Installation.targets/recommendedTarget`
  and `Candidate.installationId/recommended`; the mock updates one and not the
  other (`mock.ts:655-700`).

Remedy: normalize required arrays at the IPC boundary, use one draft type and
one target type, and choose one source of truth for installation membership.

### Additional findings from Q29

- `types/discovery.ts:30` still marks `DiscoverySnapshot.installations`
  optional even though `discovery/scanner.rs:75-85` always serializes it.
  `useLibrary` therefore keeps the `snapshot.installations ?? previous?...
  ?? []` fallback. Tighten that wire type separately so scan snapshots get the
  same treatment as library snapshots.

### Q30. `ArtworkPicker` resets ten state fields by hand across effects

`ArtworkPicker.tsx:59-83` holds ten independent state cells. The category-load
effect depends on the whole `assets` and `categoryErrors` objects (`183-214`),
so it re-runs after every category update and relies on an early return to avoid
loops. `selectMatch` (`231-247`) and `clearMatch` (`249-259`) each reset most of
the state field by field, which is easy to get wrong when a new field is added.

Remedy: extract `useArtworkSearch` (debounced query/request state) and
`useArtworkCategoryCache(gameId, category)` with per-key requests; use a reducer
for match/category transitions. This is also what makes the picker testable
without rendering the whole dialog.

---

## Code-judo opportunities

These are the restructurings with the highest leverage. They remove concepts
rather than moving code around.

1. **One transactional shortcuts module with one error path.**
   Split `offline_import` into planner, transaction and journal. A single
   `commit(plan)` owns fingerprint check, backup, write, verify and rollback.
   The two duplicated rollback blocks and the stringly statuses disappear
   together, and recovery can be tested without constructing a full plan.

2. **One identity module for paths and titles.**
   `executable_key` and `title_key` in Rust, mirrored by the preview client.
   Discovery matching, offline planning, live duplicate checks and Library
   badges all consume the same decision. Kills Q2 and Q14 at the same time and
   makes "same executable" one auditable rule.

3. **One versioned JSON store abstraction.**
   Nine storage modules repeat read/parse/version/save with nearly identical
   `Message(String)` error enums (`scan_roots`, `candidate_overrides`,
   `installation_overrides`, `artwork_selections`, `library_snapshot`,
   `steam_pics`, `artwork_preferences`, `steam_target`, `steam_matches`).
   A generic `JsonStore<T: Versioned>` with unique temp names and one lock
   removes several hundred lines and fixes Q1 by construction.

4. **One dialog component.**
   Overlay, surface, focus trap, Escape and restoration in
   `components/Dialog.tsx`; four call sites keep their own headers and bodies.
   Removes roughly 300 lines of duplicated accessibility logic and makes a
   future focus bug fix apply everywhere.

5. **One server-state owner.**
   A single `useAsyncResource` plus App-level ownership of scan roots and
   catalog status removes the duplicate pollers, the drift between Settings and
   the Library rail, and most of the five-hook boilerplate. No new dependency.

6. **Lazy target resolution.**
   `resolve_target_path` (cheap) versus `detect_overview` (labels/counts).
   Every library read, plan, apply and restore stops walking the whole Steam
   tree two or three times.

7. **Library orchestration hooks.**
   `useLibrarySelection` (add/remove/prune plus target rollback),
   `useBulkOfficialArtwork` and `useBatchProgress` remove the optimistic-state
   bugs and take `LibraryScreen` below 500 lines. The screen becomes composition
   of header/toolbar/content, not the owner of four workflows.

## File-size map

Only the files that matter for decomposition:

```text
1,121  src/features/import/ImportReviewDialog.tsx   (over 1k; must split)
  942  src-tauri/src/steam/offline_import.rs         (five concerns; 258 test lines)
  862  src/lib/ipc/mock.ts                           (preview implementation)
  860  src/features/library/LibraryScreen.tsx        (header/toolbar/batch/report)
  763  src/features/library/LibraryScreen.test.tsx
  742  src-tauri/src/commands/artwork.rs             (credentials + providers + apply)
  603  src-tauri/src/artwork/model.rs
  555  src-tauri/src/catalog/matcher.rs
  551  src-tauri/src/steam/targets.rs
  549  src/features/library/CandidateEditor.tsx
  527  src/features/import/ImportReviewDialog.test.tsx
  526  src-tauri/src/steam/live/artwork.rs
  523  src/features/library/InstallationDecision.tsx
  489  src-tauri/src/discovery/identity.rs
```

`LibraryScreen.tsx` is close to the same problem as `ImportReviewDialog`: it
owns header actions, search/filter/view state, select-all, target changes,
official-artwork batching, error banners, empty/loading states, the report, the
import dialog and the editor. Extract `LibraryToolbar`, `LibraryContent` and a
`useOfficialArtworkBatch` hook before adding more Library behavior.

## Recommended sequence

- [x] 1. **Stop the data-loss class first.** Q1 (snapshot race), Q2 (identity
  rules), Q3 (title precedence), Q22 (ignored targets), Q11 (typed statuses).
  Each is small and testable.
- [x] 2. **Fix the cheap UI correctness bugs.** Q23 (prune selection), Q24
  (roll back failed target save), Q25 (required confirmation), Q27 (honest retry
  actions). Add regression tests with each.
- [x] 3. **Make the import path safe to extend.** Q4 + Q5 + Q6 in that order:
  split the dialog, split the Rust transaction, then share the modal shell.
- [x] 4. **Remove the duplicated state/IPC surfaces.** Q7 + Q8 + Q12 + Q13 +
  Q28 + Q29.
- [x] 5. **Then the performance work.** Q9 + Q10 + Q20, measured against the
  fixture.
- [x] 6. **Finally the structural polish.** Q14–Q19, Q26, Q30, with the CI gate
  from Q21 added early so these changes are protected.

## Out of scope / notes

- No new state-management library is recommended. Jotai does not fit this
  problem (the state is async server data), and TanStack Query would be a
  dependency decision rather than a cleanup. A small local helper plus one
  owner per shared resource is enough at this size.
- The App currently unmounts the inactive screen (`App.tsx:54`), so search,
  filter, view mode, selection and scroll in the Library are discarded when
  visiting Settings. If that is intended, document it; if not, keep both screens
  mounted or lift the Library view state. This is a product decision, not a
  correctness bug.
- `docs/CODE_QUALITY.md` is a snapshot. Re-run the baseline checks and re-check
  the file-size map before starting the next milestone.

### Additional findings from Q1

- **Residual (accepted) limitation:** the snapshot lock serialises writes and
  `write_atomic` now uses a per-call temp name, so two writers can no longer
  corrupt or blend `library-snapshot.json`. It does not merge documents. A scan
  snapshot is produced before the lock is taken; if identity validation writes
  while that scan is running, the scan's later save is still a whole-document
  last-writer-wins replacement and can drop the validation. Fixing that would
  need a merge or version check on save, which is deliberately out of scope for
  Q1.
- **Identity validation is shadowed by the in-memory snapshot.**
  `validate_steam_identities` writes the enriched snapshot only to
  `library-snapshot.json`, but `build_library`/`current_snapshot` prefer the
  in-memory job snapshot. The `listLibrary()` call after validation therefore
  returns the pre-validation identity for the rest of the session, even though
  the UI reports that PICS validated the App ID. The next scan also replaces the
  cached document without the validated identity. Either update the latest
  in-memory job snapshot under the same lock or make identity a first-class
  merge input instead of cache-only state.

### Additional findings from Q17

- **Installation identity confidence is still stored twice.**
  `Installation.identityConfidence` serializes the same value as
  `Installation.identity.confidence`; every producer assigns both together
  (`finalize.rs:49`, `merge.rs:56-57`, `steam_validation.rs:110,123`). This is
  outside the candidate-confidence scope of Q17 and the webview reads the
  flattened `identityConfidence`, so it was left unchanged. Consolidating it is
  a separate installation-contract change.

### Additional findings from Q7

- **The lazy preview is a separate shipped chunk, not absent from the release.**
  `index.ts` no longer statically imports `mock.ts`, and the entry bundle no
  longer contains preview strings, but Vite still emits
  `dist/assets/mock-*.js` for the dynamic import. Tauri packages that asset with
  the rest of `dist`, so the desktop app never loads preview data but still
  ships it. Fully excluding the fixtures needs a build-time preview flag rather
  than a runtime `isTauri()` branch.
- **The preview `updateInstallation` still differs from Rust when the preferred
  target is missing.** Rust synthesizes an unavailable candidate and leaves
  `recommended_target` unchanged when no preferred target is supplied; the
  preview neither creates the placeholder nor preserves the previous
  recommendation. The confirmed Q7 divergences are fixed, but this merge edge
  remains unmirrored.

### Additional findings from Q19

- **The layout pass and the entry decision read `file_type()` independently.**
  The scanner records directory contents from one `DirEntry::file_type()` call
  and then decides traversal from a second call in the same iteration
  (`scanner.rs`). A file that changes type between the two reads can make the
  recorded `LayoutIndex` disagree with what the walker actually visits. This is
  pre-existing and left unchanged; the extraction only makes the two reads
  explicit. Caching the first `FileType` per entry would remove the window.

### Additional findings from Q14

- **Installation identity still compares a raw name with a cleaned title.**
  `discovery/identity.rs` folds manifest, GOG and `Game.ini` names with the
  plain `fold_title`, while `installation_title` has already passed through
  `strip_title_decorations`. A store name that still carries a version suffix
  (for example `Aster v1.0`) therefore does not match the cleaned title
  `Aster`. The call sites were kept on `fold_title` to preserve behavior;
  switching them to `fold_title_without_decorations` is a behavior change and
  needs identity fixtures first.
- **Decoration stripping only recognises the markers it names.** A bare version
  such as `1.0.2` (no `v` prefix) is kept, and marker detection lower-cases ASCII
  only. This is intentional enough for the current store-name fixtures, but it
  is the limit of the policy and is now documented on
  `discovery::text::strip_title_decorations`.

### Additional findings from Q21

- **Risky-write regression coverage has landed.** `offline_import/transaction`
  now covers a rollback that cannot restore the original (`needs_recovery`),
  a journal write that fails after the original was restored, and concurrent
  reapplication of a stale plan (rejected without changing the target).
  `offline_import/journal` covers a missing and a changed backup file. Live
  `shortcut_write` covers duplicate identity for a new App ID versus a different
  shortcut or the same App ID, plus verify-loop success, retry and exhaustion.
  Live `artwork` covers partial categories, read-back failure, stale-metadata
  aggregation and a cached-image mock-CDP apply with no network access. The
  command-level Steam Store refresh condition is covered, but the network
  refresh/reapply itself is not exercised.
- **The oversized screen suites are now split.** Library tests cover browsing
  and selection, live status and scanning, and editing and artwork; import tests
  cover live/artwork and offline, with shared fixture support in each feature and
  every file under 500 lines.
- **The frontend test API no longer duplicates the IPC surface.** `createTestApi`
  spreads `createMockApi` and is typed as `DeckLinkApi`, so drift is a compile
  error rather than a silently missing method. No extra test was needed.

