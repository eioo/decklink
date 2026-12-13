# Agent instructions for DeckLink

Start at [`docs/README.md`](docs/README.md). Read the relevant technical guide
before changing a subsystem. [`DESIGN.md`](DESIGN.md) is the frontend contract.

## Scope and implementation

- DeckLink manages local games as non-Steam shortcuts on Linux, with Steam Deck
  Desktop Mode first. Keep Tauri 2, Rust, React, TypeScript, Tailwind and Bun.
  Don't add launcher integrations, stores, emulator discovery, background
  services or automatic Proton setup without an explicit decision.
- Keep privileged operations in Rust and IPC narrow and typed. Revalidate paths,
  URLs and Steam targets at the backend boundary. Never expose arbitrary shell,
  filesystem, network or debugger calls; never execute discovered binaries.
- Work in small, testable slices. Keep docs in sync with implemented behavior;
  distinguish automated, mock and hardware verification from proposed work.
- Preserve unrelated user changes. Treat the optional `boilr-reference/` clone as
  read-only. Verify upstream revision, source and license before considering reuse.

## Steam data and tests

- Require preview and explicit approval for Steam changes. Prefer the verified
  live client; never edit Steam files directly while Steam is running or its
  process state is uncertain. Offline writes require a fresh plan, verified
  backup and recovery journal. Never force-kill Steam.
- Preserve unrelated shortcut fields and artwork. Don't silently overwrite or
  remove entries. Never log credentials, commit API keys, or share real userdata.
- Use mock IPC, synthetic fixtures and temporary directories for default tests.
  Never run write tests against real Steam without explicit approval and a
  disposable profile. Run relevant checks from
  [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md) and report what wasn't run.

## Frontend design contract

- Every frontend change must follow `DESIGN.md`. It documents the implemented
  design; preserve it. Do not redesign, restyle or reinterpret it without an
  explicit user brief.
- Reuse the design tokens in the Tailwind `@theme` block in `src/styles.css`.
  Use the named colour tokens, the system font stack and the established radius
  and spacing scales. Do not add literal hex colours, one-off font stacks or new
  radii when an existing token fits.
- Reuse shared components from `src/components/` (`Button`, `GameCover`, `Icon`,
  `StatusBadge`, `SearchField`, `EmptyState`, `ErrorBanner`, `NavRail`) and the
  feature components in `src/features/`. Add a prop or variant to an existing
  component instead of forking a lookalike.
- Keep the established geometry: 40px buttons and inputs, 40×40px selection and
  edit targets, 36px compact controls, a 44px status rail, 6px default radius,
  8px only for the dialog and empty-state icon well, 1px hairlines, a 160px
  minimum card width, and a 200px sidebar from 768px.
- Preserve every interaction state: hover, `:focus-visible`, selected, pressed,
  disabled, unavailable, loading, empty, error and reduced motion. Status must
  remain a dot or icon plus text. No hover-only actions and no colour-only state.
- Use Steam blue only for primary actions, selection, focus and the brand mark.
  Use green, amber and red only for status and errors.
- Layout targets are 1280×800 (primary) and 960×600 (window minimum). Verify
  both when a change affects layout, and keep the Library at five and four covers
  respectively.
- If a genuinely new pattern is needed, add a token or shared component and
  document it in `DESIGN.md` first. Do not solve it with a one-off utility
  cluster or inline style.
- Do not introduce gradients outside the documented fallback cover, glass,
  blur, glows, pill geometry, tracked
  uppercase labels, nested cards, fake window controls, fake scan percentages,
  or new font and icon dependencies.
- Frontend work is not complete without the relevant checks from `package.json`
  (`bun run typecheck`, `bun run lint`, `bun run format:check`, `bun run test`,
  `bun run build`) and a
  visual check at the two target sizes.
