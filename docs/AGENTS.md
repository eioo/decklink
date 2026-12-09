# Coding agent instructions for DeckLink

Read `docs/README.md`, `PRODUCT.md`, `ARCHITECTURE.md` and `ROADMAP.md` before implementation. Read the relevant integration spec before editing that module. These docs live under `docs/`; if your coding agent only auto-loads root `AGENTS.md`, explicitly direct it here or add a root pointer.

- Use Tauri 2, React, TypeScript, Tailwind CSS and Bun. Rust owns privileged operations. Do not switch frameworks or add services without an explicit decision.
- For any frontend change, follow `../DESIGN.md` and the root `AGENTS.md` design contract. Reuse the tokens in `src/styles.css` and the shared components; do not redesign or add one-off styling.
- MVP is local executables and optional SteamGridDB artwork only. No launcher integrations, emulator discovery, stores, background daemons or automatic Proton setup.
- Treat `boilr-reference/` as read-only. Verify actual code and license before using anything; document findings with revision and paths. Never blindly copy source or assume prior documentation is correct.
- Work on the next unchecked milestone. Prefer a working vertical slice, typed IPC and small tests over broad scaffolding.
- Never write to real Steam files while developing tests. Use temp fixtures. No destructive operation without preview, explicit confirmation, backup, process guard and stale-plan validation.
- Do not expose arbitrary shell/filesystem/network IPC. Validate paths and URLs in Rust. Never log credentials, commit API keys, or execute discovered binaries.
- Preserve user changes and unrelated shortcut fields/artwork. Do not silently add defaults that overwrite data.
- Keep the interface touch-friendly and responsive; include loading, empty, error and cancellation states. Use mock IPC when developing frontend without Tauri.
- Run relevant lint/typecheck/test/build commands when available. Report exactly what passed, what was not run and hardware limitations. Update roadmap only for completed, verified work.

## First implementation prompt

Read the docs and inspect the repository layout. Bootstrap the chosen stack if absent without overwriting existing docs or the reference clone. Inspect BoilR's Steam-related implementation and record concrete findings in `docs/REFERENCE.md`. Implement the M0 app shell with mock library data and basic tests. Do not implement live Steam writes yet. Summarize changed files, commands run, unresolved decisions and next milestone.
