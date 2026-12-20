# Synthetic metadata fixtures

`versioned.exe` is a 2.5 KiB PE32+ fixture built from `versioned.s` and
`versioned.rc` with `llvm-mc`, `llvm-rc` and `lld-link`. It contains no game
code, only an entry point that returns zero and a `VERSIONINFO` resource.

Rebuild on Linux:

```sh
llvm-mc -triple=x86_64-pc-windows-msvc -filetype=obj versioned.s -o versioned.obj
llvm-rc /fo versioned.res versioned.rc
lld-link /entry:main /subsystem:console /nodefaultlib \
  /out:versioned.exe versioned.obj versioned.res
```

The test in `crates/decklink/src/discovery/metadata.rs` reads bounded metadata from this file
and checks the product and description strings. It is not a game binary and is
not used by the scanner outside the test.
