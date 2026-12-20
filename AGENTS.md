# Agent instructions for DeckLink

Start at [`docs/README.md`](docs/README.md). Read the relevant technical guide
before changing a subsystem. [`DESIGN.md`](DESIGN.md) is the UI contract.

## Scope and implementation

- DeckLink manages local games as non-Steam shortcuts on Linux, with Steam Deck
  Desktop Mode first. Keep Rust, Rune and the native single-process
  architecture. Don't add launcher integrations, stores, emulator discovery,
  background services or automatic Proton setup without an explicit decision.
- Keep privileged operations in Rust and UI/service boundaries narrow and typed.
  Revalidate paths, URLs and Steam targets at the service boundary. Never expose
  arbitrary shell, filesystem, network or debugger calls; never execute
  discovered binaries.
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
- Use mocked services, synthetic fixtures and temporary directories for default
  tests. Never run write tests against real Steam without explicit approval and a
  disposable profile. Run relevant checks from
  [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md) and report what wasn't run.

## UI design contract

- Every UI change must follow `DESIGN.md`. It documents the implemented design;
  preserve it. Do not redesign, restyle or reinterpret it without an explicit
  user brief.
- Reuse the design tokens in `crates/decklink/src/ui/theme.rs` (`Theme`, `type_`
  and the shared geometry constants). Use the named colour tokens, the system
  font stack and the established radius and spacing scales. Do not add literal
  hex colours, one-off font stacks or new radii when an existing token fits.
- Reuse the shared controls in `crates/decklink/src/ui/components.rs` (`button`,
  `button_with_label`, `button_compact`, `icon_button`, `nav_button`,
  `select_trigger`, `labeled_input`, `status_dot`, `status_badge`,
  `status_line`) and the feature views under `crates/decklink/src/ui/`. Add a
  prop or variant to an existing component instead of forking a lookalike.
- Keep the established geometry: 40px buttons and inputs, 40×40px selection and
  edit targets, 36px compact controls, a 44px status rail, 6px default radius,
  8px for cards, the inspector hero, the empty-state icon well and dialogs, 12px
  for the window, 1px hairlines, 144/196/220px compact/normal/large minimum card
  widths, and a 56px navigation rail.
- Preserve every interaction state: hover, focus, selected, pressed, disabled,
  unavailable, loading, empty, error and reduced motion. Status must remain a
  dot or icon plus text. No hover-only actions and no colour-only state.
- Use Steam blue only for primary actions, selection, focus and the brand mark.
  Use green, amber and red only for status and errors.
- Layout targets are 1280×800 (primary) and 960×600 (window minimum). Verify
  both when a change affects layout, and keep the Library at five and four covers
  respectively.
- If a genuinely new pattern is needed, add a token or shared component and
  document it in `DESIGN.md` first. Do not solve it with a one-off style cluster
  or inline style.
- Do not introduce gradients outside the documented fallback cover, glass,
  blur, glows, pill geometry, tracked uppercase labels, nested cards, fake window
  controls, fake scan percentages, or new font and icon dependencies.
- UI work is not complete without the relevant checks from
  [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md) (`cargo fmt --all -- --check`,
  `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`,
  `cargo build --locked`) and a visual check at the two target sizes.
