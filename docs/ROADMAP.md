# Ferrum roadmap

Ferrum is a pre-alpha chemistry-drawing application. Rust owns chemistry,
documents, rendering, admission, and public operation contracts. PyO3 transports
issued facts and the Qt client owns interaction and accessibility. The authoritative
parity scope remains in
[FULL_PARITY_RUST_FIRST.md](active_plans/active/FULL_PARITY_RUST_FIRST.md).
This roadmap records the current delivery order. [TODO.md](TODO.md) names the
next autonomous selection work.

## Current checkpoint

Ferrum has a shared Rust foundation for desktop and command-line workflows. The
implemented surface includes these capabilities.

- The `ferrum` CLI and `ferrum-qt` consume the same admitted document and render
  facts. Ferrum opens supported CDML, CML, CDXML, and SDF inputs and exports SVG,
  PDF, and PNG from complete admitted documents.
- `ferrum_api::reaction` and the `ferrum reaction` commands provide the completed
  `ferrum-reaction-v2` contract. They validate and inspect timelines and render
  stills and looping WebP from external CDML drawings or trusted inline SMILES.
  The completed implementation record is
  [ferrum_reaction_choreography_progress.md](active_plans/active/ferrum_reaction_choreography_progress.md).
- Rust preserves configured tetrahedral and E/Z chemistry through native SMILES,
  InChI, CDML, and V2000 routes. The layout path returns source-ordered
  coordinates and preserves configured stereochemistry.
- Rust exposes graph-derived Haworth, Fischer, and chair projections through the
  API and CLI. Editable projection CDML retains its projection and stereo facts.
  The completed chemistry and export checks are recorded in
  [ferrum_26_12_handoff.md](active_plans/audits/ferrum_26_12_handoff.md).
- The renderer uses one final-ink contract for static and reaction output. It
  clips bonds to actual label ink, keeps explicit hydrogen labels readable, and
  reports incomplete output when complete rendering is impossible.
- The implemented SMARTS query slice has automated acceptance evidence. Its
  active record keeps the remaining human, CI, and release evidence distinct from
  M4 or full-parity completion in
  [M4B_SMARTS_QUERY.md](active_plans/active/M4B_SMARTS_QUERY.md).

These completed slices do not claim feature parity or release readiness. Ferrum
remains a local macOS arm64 pre-alpha application. [README.md](../README.md)
states the supported user routes and limits.

## Delivery order

### Preserve delivered contracts

Maintain the Rust ownership boundary as the completed CLI, API, renderer, and
Qt routes evolve. Keep chemistry facts, document mutation, layout, and render
geometry in Rust. Keep PyO3 as typed transport and Qt as the interaction client.

Maintain the reaction V2, carbohydrate projection, stereo interchange, and
final-ink renderer contracts through their existing focused evidence. Do not reopen
their completed work as a substitute for selecting the next parity slice.

### Select the next M1 or M2 slice

Resume direct editing or interchange only through a corpus-backed Rust decision.
Each selected profile defines its accepted grammar, loss or refusal behavior, and
CLI, API, and Qt routes before implementation. CDX binary, broad CDXML grammar,
namespace variants, and end-directed wedges remain separate decisions.

### Continue M4 through M6 by bounded capability

Select one chemistry operation, catalog or reaction capability, or usability
workflow at a time. Each selection names its Rust semantics, durable mutation
behavior where needed, public client route, and accessibility evidence. A delivered
slice remains a prerequisite until the parity ledger marks its parent milestone
complete.

### Keep M7 separate

Start plugin or compound-service work only after a product and security decision
defines authority, isolation, permissions, provenance, failure containment, and
offline behavior.

## Evidence and limits

- [REACTION_API.md](REACTION_API.md) defines the public reaction V2 contract.
- [USAGE.md](USAGE.md) documents current CLI workflows, projection commands, and
  renderer options.
- [ferrum_26_12_handoff.md](active_plans/audits/ferrum_26_12_handoff.md) records
  the current chemistry, layout, projection, and renderer rechecks.
- [FULL_PARITY_RUST_FIRST.md](active_plans/active/FULL_PARITY_RUST_FIRST.md)
  owns milestone scope, dependencies, and acceptance criteria.

Native-window accessibility review, remote CI, packaging, and release evidence
remain maintainer work. They do not change the completed implementation status of
the Rust CLI, API, chemistry, projection, or renderer slices.
