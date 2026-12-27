# Code architecture

## Overview

Ferrum is a chemical-document workspace. Rust owns CDML document state,
chemistry admission, layout, rendering, and artifact generation. The local
`ferrum` CLI and the PySide6 editor use Rust-issued facts, so they do not keep
separate chemistry or molecule-layout implementations.

The project has a Rust library and CLI under
[../packages/ferrum-rust/](../packages/ferrum-rust/) and a separate AGPL PySide6
application under
[../packages/ferrum-chem-qt.app/](../packages/ferrum-chem-qt.app/). The
workspace manifest fixes Rust 1.101.0, edition 2024, and shared lint settings.

## Major components

- [../packages/ferrum-rust/crates/core/](../packages/ferrum-rust/crates/core/),
  [../packages/ferrum-rust/crates/domain/](../packages/ferrum-rust/crates/domain/),
  [../packages/ferrum-rust/crates/geometry/](../packages/ferrum-rust/crates/geometry/),
  and [../packages/ferrum-rust/crates/chemistry/](../packages/ferrum-rust/crates/chemistry/)
  provide shared types, chemistry-domain behavior, geometry, and native
  chemistry integration.
- [../packages/ferrum-rust/crates/document/](../packages/ferrum-rust/crates/document/)
  owns typed CDML, document sessions, revision-bound mutations, history, and
  document-facing chemistry operations. It produces immutable observations for
  consumers.
- [../packages/ferrum-rust/crates/document-model/](../packages/ferrum-rust/crates/document-model/),
  [../packages/ferrum-rust/crates/document-projection/](../packages/ferrum-rust/crates/document-projection/),
  and [../packages/ferrum-rust/crates/document-render/](../packages/ferrum-rust/crates/document-render/)
  hold durable records, read-only projections, and document render and
  interaction preparation.
- [../packages/ferrum-rust/crates/graph-lowering/](../packages/ferrum-rust/crates/graph-lowering/)
  lowers document projections to chemistry graph facts without depending on
  sessions, public APIs, PyO3, or Qt.
- [../packages/ferrum-rust/crates/render/](../packages/ferrum-rust/crates/render/)
  owns molecule and document render plans, glyph metrics, label placement,
  bond geometry, reaction-scene lowering, and SVG, PDF, PNG, and RGBA output.
  A target yields a completed batch or a typed render issue.
- [../packages/ferrum-rust/crates/render-contract/](../packages/ferrum-rust/crates/render-contract/)
  holds immutable contracts for complete-document admission and molecule-label
  eligibility that are shared by the document and renderer layers.
- [../packages/ferrum-rust/crates/api/](../packages/ferrum-rust/crates/api/)
  owns the `ferrum` binary, the versioned operation protocol, public API
  composition, CLI verbs, and the PyO3 binding implementation. The
  [../packages/ferrum-rust/crates/api-python/](../packages/ferrum-rust/crates/api-python/)
  crate packages the `ferrum_chem` extension.
- [../packages/ferrum-rust/crates/template-catalog/](../packages/ferrum-rust/crates/template-catalog/)
  and [../packages/ferrum-rust/crates/catalog-placement/](../packages/ferrum-rust/crates/catalog-placement/)
  own catalog data and catalog-recipe placement.
- [../packages/ferrum-chem-qt.app/ferrum_qt/](../packages/ferrum-chem-qt.app/ferrum_qt/)
  owns desktop windows, actions, dialogs, resources, and the graphics-scene
  projection. It consumes the installed PyO3 extension and Rust render plans.

## Document and render flow

```text
CDML input or editor intent
  -> Rust document session and chemistry admission
  -> immutable document projection
  -> Rust layout and render plan
  -> SVG, PDF, PNG, RGBA, CLI, or PyO3 DTO
  -> Qt graphics scene when the desktop editor displays the plan
```

Rust resolves the selected molecule-label font, glyph bounds, bond clipping,
and final render acceptance before a plan reaches Qt. Qt validates and replays
the issued plan. It does not reopen a document session or infer chemistry,
font metrics, or molecular layout.

The chemistry engine uses RDKit to generate base two-dimensional coordinates.
[molecule_coordinate_generation_v1.rs](../packages/ferrum-rust/crates/document/src/chemistry/molecule_coordinate_generation_v1.rs)
then repairs, orients, places, and fits those coordinates in the Rust document
layer while retaining admitted stereo facts. Ferrum rendering owns glyph
geometry, label and bond clearance, crossing treatment, and the final paint
plan. It does not delegate those depiction decisions to RDKit.

Editor observations may retain typed render issues so an author can repair the
document. Whole-document SVG, PDF, and PNG export requires a complete plan and
refuses an artifact that would omit a root or molecule member.

## Reaction flow

[../packages/ferrum-rust/crates/api/src/reaction/](../packages/ferrum-rust/crates/api/src/reaction/)
resolves CDML and SMILES, maps persistent atom IDs, validates chemical
changes and prepares motion. Each [sampled frame](REACTION_API.md#stereochemistry)
carries the configured centers and double bonds. The API uses the same
[stereo geometry](../packages/ferrum-rust/crates/document/src/chemistry/stereo_placement.rs)
as static drawings to choose wedges and check alkene configurations.

[The reaction renderer](../packages/ferrum-rust/crates/render/src/reaction_scene.rs)
keeps one attached H position per atom across playback. It clips complete
bonds to the glyphs before splitting or growing their strokes at the center.
The CLI and Rust callers use the same API to produce SVG or PNG stills and
looping WebP animations.

## Testing and verification

- Rust crate tests stay with the crate that owns the behavior.
- [../tests/](../tests/) contains repository policy checks and shared Python
  checks.
- [../tests/e2e/](../tests/e2e/) contains artifact-dependent CLI, PyO3, Qt,
  rendering, reaction, and interchange workflows.
- [../check_rust.sh](../check_rust.sh), [../build.sh](../build.sh), and
  [../all_test.sh](../all_test.sh) provide repository aggregate routes.
- [../measure_stack/](../measure_stack/) is a developer measurement library
  for independent raster checks. It is not a product API.

## Extension points

- Put durable chemistry, document, layout, or rendering behavior in the
  smallest responsible Rust crate.
- Add a public CLI, protocol, or PyO3 route in `ferrum-api` after Rust owns the
  underlying validated behavior.
- Add desktop-only behavior in the relevant `ferrum_qt` feature, canvas,
  action, dialog, or resource package.
- Add built-artifact workflows to [../tests/e2e/](../tests/e2e/) and keep
  focused behavior tests beside their Rust or Qt owner.

## Known gaps

- Verify native-window visual and accessibility acceptance before making a
  release-ready desktop claim.
- Consult [ROADMAP.md](ROADMAP.md) before treating the current implemented
  scope as historical-feature parity.
