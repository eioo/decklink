# Agent instructions for DeckLink

Read `docs/AGENTS.md`, `docs/README.md`, `docs/PRODUCT.md`, `docs/ARCHITECTURE.md`
and `docs/ROADMAP.md` before implementation. The visual contract is `DESIGN.md`.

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
- Do not introduce gradients, glass, blur, glows, pill geometry, tracked
  uppercase labels, nested cards, fake window controls, fake scan percentages,
  or new font and icon dependencies.
- Frontend work is not complete without the relevant checks from `package.json`
  (`bun run typecheck`, `bun run lint`, `bun run test`, `bun run build`) and a
  visual check at the two target sizes.
