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

The [CLI](../packages/ferrum-rust/crates/api/src/cli/verbs/reaction.rs) handles
paths, streams and output files. Rust callers can supply an in-memory resolver.
Both use the [reaction API](REACTION_API.md) to turn a `ReactionDocument` into
a `PreparedReaction` and sample an owned `ReactionFrame` at any playback time.

| Task | Where to work |
| --- | --- |
| Resolve a structure and match atoms across drawings | [sources.rs](../packages/ferrum-rust/crates/api/src/reaction/sources.rs) and [mapping.rs](../packages/ferrum-rust/crates/api/src/reaction/mapping.rs) |
| Validate a chemical change | [engine/graph.rs](../packages/ferrum-rust/crates/api/src/reaction/engine/graph.rs) applies simultaneous edits. [engine/chemistry.rs](../packages/ferrum-rust/crates/api/src/reaction/engine/chemistry.rs) checks the resulting graph. |
| Identify changed bonds and charges | [changes.rs](../packages/ferrum-rust/crates/api/src/reaction/changes.rs) compares the two endpoints once per step. Routing, stereochemistry, playback and [inspection](../packages/ferrum-rust/crates/api/src/reaction/inspect.rs) use the same differences. |
| Change when a bond breaks or forms | [choreography.rs](../packages/ferrum-rust/crates/api/src/reaction/choreography.rs) sets timing. [frames.rs](../packages/ferrum-rust/crates/api/src/reaction/frames.rs) selects the committed graph and visible highlights. |
| Move an atom or group by explicit instructions | [motion.rs](../packages/ferrum-rust/crates/api/src/reaction/motion.rs) applies authored paths, translations and rotations, including attached marks. |
| Interpolate between structures | [trajectory.rs](../packages/ferrum-rust/crates/api/src/reaction/trajectory.rs) interpolates poses and applies waypoints. [effects.rs](../packages/ferrum-rust/crates/api/src/reaction/effects.rs) prepares compression, release and follow-through poses for conserved fragments. |
| Convert a frame to renderer inputs | [scene.rs](../packages/ferrum-rust/crates/api/src/reaction/scene.rs) maps atoms, bonds, highlights and arrows into a native scene. Validation and export use the same render plan. |
| Draw wedges, labels and partial strokes | [stereo.rs](../packages/ferrum-rust/crates/api/src/reaction/stereo.rs) projects configured centers using the same [geometry](../packages/ferrum-rust/crates/document/src/chemistry/stereo_placement.rs) as static drawings. [reaction_scene/molecule.rs](../packages/ferrum-rust/crates/render/src/reaction_scene/molecule.rs) clips bonds to glyphs before splitting them at the center. |
| Encode a still or animation | [export.rs](../packages/ferrum-rust/crates/api/src/reaction/export.rs) produces SVG, PNG, RGBA pixels and looping WebP. |

Preparation resolves automatic motion before checking the final sample count.
Hydrogen placement, validation and WebP export use the same timestamps so
even a brief compression contributes to the choice of a stable H position.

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
