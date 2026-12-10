# Synthetic discovery fixtures

`executables.tsv` lists relative paths, PE/ELF header types, fixture installation IDs and expected target roles. `installations.tsv` maps each installation to its recommended launch target. All names and layouts are invented; the test creates header-only files in a temporary directory and never executes them.

Run with `cargo test --manifest-path src-tauri/Cargo.toml --test discovery_fixtures`. No local collection, Steam data or network access is needed.
