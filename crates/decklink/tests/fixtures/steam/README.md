# Sanitised Steam fixtures

These files are synthetic. They contain no real account IDs, usernames, game
installations or copied Steam files.

## `loginusers.vdf`

Text KeyValues document used by the login-user mapping tests. The two SteamID64
values map to userdata account IDs `1` and `2`. Display names are synthetic.

## `config.vdf`

Text KeyValues document representing an installation-level Steam config. It has
a synthetic `CompatToolMapping` entry for AppID `0` plus an unknown `Steam`
field, proving targeted compatibility edits preserve unrelated entries,
comments and formatting.

## `shortcuts.vdf`

Binary KeyValues document used by the Rust parser, target and offline transaction tests.

Contents:

| Order | Name | Stored `Exe` | Notes |
| --- | --- | --- | --- |
| `0` | Synthetic Linux Game | `"/home/deck/Games/Synthetic Linux Game/game"` | Quoted executable and start directory, two tags, unknown field |
| `1` | Synthetic Windows Game | `"/home/deck/Games/Synthetic Windows Game/Game.exe"` | Unquoted start directory, launch options, custom tag |
| `2` | Synthetic Ünïcode Game | `"/home/deck/Games/Ünïcode Game/Spiel.exe"` | UTF-8 path, unquoted start directory |

The unknown field `DeckLinkFixtureUnknown` exists to prove the parser preserves
fields it does not understand.

AppIDs are CRC-32 of the stored executable string (including quotes) plus the
display name, with the high bit set. The file ends with the extra `0x08` end
markers observed in Steam-generated shortcuts files.

Do not use these fixtures as evidence of a specific Steam version's format.
They only exercise DeckLink's documented assumptions. Replace or extend them
with sanitised, real Steam-generated fixtures before enabling writes.
