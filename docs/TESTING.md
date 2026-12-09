# Testing and release criteria

## Automated tests

| Area | Required cases |
| --- | --- |
| Discovery | PE/ELF headers, invalid files, helpers, duplicate roots, symlinks, cancellation, limits, missing/denied roots |
| Steam parsing | Round-trip fixture, unknown fields, tags, signed AppID, malformed file, missing file |
| Shortcut planning | New, duplicate, conflict, collision, changed path/name, stale plan, multi-account isolation |
| Transactions | Failure at each write step, interrupted commit, backup integrity, external modification, restore |
| Artwork | Correct filename mapping, existing art preserved, invalid MIME, oversized content, redirect rejection, alpha |
| HTTP | Mock 401, 403, 429, 5xx, timeout, empty/malformed response, cancellation; token redaction |
| React | Selection, editing, search, empty/error/loading states, review, keyboard flow, stale events |
| Live CDP | Target selection, loopback validation, request/response correlation, event ignoring, timeout, socket close, JavaScript exception, message-size limits, argument serialization |
| Live Steam APIs | Capability probing, shortcut payload parsing, unsigned AppID handling, compatibility sentinels, non-shortcut rejection, read-back verification |
| Live safety | Steam process detection, debug-flag detection, no direct VDF write while Steam runs, connection loss and restart handling |

Use temporary filesystem roots and deterministic fixture builders. Never point tests at actual Steam userdata or require live API credentials. Real Steam-generated fixtures must be sanitized and checked for private paths/account IDs. Test that unknown fields survive serialization, not only that output parses. Use a local fake HTTP server or transport mocks; keep production host allowlists intact.

## Live integration tests

Mocked CDP WebSocket tests run automatically. They must never bind a public
interface or connect to an arbitrary host.

The current opt-in read-only tests live in `src-tauri/tests/live_steam.rs` and
are marked `#[ignore]`. Run them only with Steam running and CEF debugging
enabled:

```sh
cargo test --test live_steam -- --ignored --nocapture
```

They read status, capabilities, shortcuts and the compatibility catalog. They
do not create, modify or remove anything.

One manual disposable-shortcut check has been run with explicit confirmation:
create a uniquely named non-Steam shortcut, verify it in the library and through
DeckLink, read its compatibility state, then remove only that AppID and verify
the live list is empty. Do not turn that into an automated default test.

The opt-in write test in `src-tauri/tests/live_steam.rs` is also marked
`#[ignore]`. It runs a complete disposable lifecycle: create a Windows-PE
shortcut, rename it, change launch arguments, set Proton Experimental, reset to
default, remove it and verify absence. Run it only against a disposable client
and only after explicit confirmation:

```sh
cargo test --test live_steam writes_updates_and_removes_a_disposable_shortcut -- --ignored --nocapture
```

An opt-in write integration test against a real Steam client must:

- Require explicit environment opt-in.
- Use a disposable Steam account or fixture profile.
- Create a uniquely named test shortcut and remove only that shortcut.
- Verify shortcut fields, compatibility settings and artwork by reading them back.
- Leave unrelated shortcuts, artwork and game files untouched.
- Record whether a restart was needed for each operation.
- Be skipped automatically when CEF debugging is unavailable.

Never run destructive live tests as part of the default suite.

## Real hardware checklist

- [ ] Steam Deck Desktop Mode, native Steam, current SteamOS stable; record exact versions.
- [ ] Scan internal storage and microSD; remove/reinsert media.
- [ ] Import native executable and Windows executable with spaces/Unicode; launch from Steam (configure Proton manually).
- [x] Confirm portrait, landscape, hero, logo and icon in Steam (official PICS import, 2026-12-09).
- [ ] Repeat import, preserve manually created shortcuts and art; test backup restoration on disposable account/fixture.
- [ ] Steam running detection and stale plan rejection.
- [ ] Enable CEF remote debugging once; reconnect after Steam restart and after SharedJSContext reload.
- [ ] Live read shortcuts while Steam is running; compare with the Non-Steam library.
- [ ] Create, rename, update launch options and remove a disposable live shortcut; confirm game files remain.
- [ ] Read, force and reset compatibility on a disposable shortcut; verify Steam Properties.
- [ ] Apply, replace and remove live artwork; record which slots need a UI restart.
- [ ] Flatpak permissions for roots, userdata and artwork; test paths visible to Steam itself.
- [ ] 1280×800, scaling, touch, keyboard and readable dialog layouts.
- [ ] Game Mode smoke test (render, focus, touch, controller); document unsupported behavior rather than blocking Desktop Mode release unless scope changes.

## Performance targets (proposed, unmeasured)

Release build on real Deck: cold start under 2 seconds to interactive shell; idle process-tree memory under 150 MiB as a stretch target; near-zero idle CPU; smooth scrolling at display refresh with cached thumbnails; cancel scan within ~1 second under ordinary filesystem conditions. Measure process tree including WebKit helpers; report shared memory methodology, cold/warm runs and fixture size. Test 1,000 candidates and a 100,000-entry scan limit. Never trade data integrity for performance. No network activity while idle except explicitly initiated work.

## Release gate

All core automated tests pass, actual Deck import and restore validated, no known destructive bugs, secrets not logged, packaging smoke-tested, user-facing limitations documented. Game Mode and hardware targets remain unverified until tested.
