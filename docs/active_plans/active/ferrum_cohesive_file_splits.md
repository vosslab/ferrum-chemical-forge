# Plan: Cohesive source file splits

## Completed implementation ledger

M01 through M11 are complete. This ledger records the historical advisory
baseline, the current working-tree measurements, and verified implementation
evidence. The completed ledger remains in place. The administrative archive
move requires human-owned Git staging under `REPO_STYLE.md`.

All counts below are direct `wc -l` measurements of current files. The
historical before counts come from the preserved split snapshot. Every target
and introduced source file is below 900 lines.

### Milestone status

| Milestone | Status | Measured implementation outcome |
| --- | --- | --- |
| M01 | complete | Seams were characterized before the responsibility moves. |
| M02 | complete | R03 and R05 now have dedicated data and glyph-metric modules. |
| M03 | complete | R01 and R02 retain public facades with lowering and raster helpers. |
| M04 | complete | R04 and R06 test families are registered from focused child modules. |
| M05 | complete | A01 through A03 separate protocol availability, materialization, sources, and summaries. |
| M06 | complete | A04 and A05 retain binding registration boundaries with private helpers. |
| M07 | complete | D01 through D03 separate session preparation and Haworth responsibilities. |
| M08 | complete | Q03 through Q05 retain one Qt controller and event-filter route. |
| M09 | complete | Q01, Q06, and Q07 separate capture, window, and report responsibilities. |
| M10 | complete | Q02 is a deterministic topic index with four authoritative topic documents. |
| M11 | complete | Full-frame evidence, completion checklist, and closeout receipts are recorded. |

### Measured split inventory

The target table records all 21 original advisory files. New files use short
filenames with their current counts. Test files appear with their owning split.

| ID | Target count | New files and current counts | Completion fact |
| --- | --- | --- | --- |
| Q01 | `capture_gui_screenshots.py` 971 -> 205 | `gui_capture_scenes.py` 598, `gui_capture_support.py` 368 | CLI retains orchestration and uses lazy biomolecule callbacks. Helpers check zoom against the actual rounded transform and fit. 99.726% is valid as 100%. |
| Q02 | `QT_CONTRACT.md` 924 -> 129 | `QT_DOCUMENT_AND_RENDER_CONTRACT.md` 193, `QT_INTERACTION_CONTRACT.md` 362, `QT_PRODUCT_CONTRACT.md` 117, `QT_RUNTIME_CONTRACT.md` 149, `test_qt_contract_topics.py` 68 | Deterministic topic-map test covers all four local contracts. |
| Q03 | `document_tab.py` 999 -> 726 | `document_tab_hit_testing.py` 166, `document_tab_mutation.py` 268 | Tab retains the controller and render projection. |
| Q04 | `line_tool_completion.py` 932 -> 206 | `line_tool_completion_presentation.py` 666, `line_tool_completion_text.py` 83 | Completion keeps direct-bond dispatch. |
| Q05 | `line_tool_pointer.py` 977 -> 603 | `line_tool_pointer_completion.py` 253, `line_tool_pointer_presentation.py` 173 | Event routing passes explicit validated intent and event to child helpers. |
| Q06 | `main_window.py` 984 -> 637 | `main_window_actions.py` 312, `main_window_document_open.py` 98 | Window retains action registration. |
| Q07 | `molecule_report.py` 900 -> 398 | `molecule_report_contract.py` 318, `molecule_report_dialog.py` 220, `test_molecule_report.py` 177 -> 245 | A valid response opens before closure. A stale response is ignored after closure. |
| A01 | `live_document_operation_v1.rs` 940 -> 679 | `live_document_compact_group_availability_v1.rs` 142, `live_document_compact_group_materialization_v1.rs` 172 | Executor remains the document-session mutation owner. |
| A02 | `molecule_report_core_v1.rs` 920 -> 358 | `molecule_report_sources_v1.rs` 282, `molecule_report_summary_v1.rs` 331 | Core retains the prepared graph and runtime borrow. |
| A03 | `molecule_report_core_v1_tests.rs` 991 -> 183 | `molecule_report_sources_v1_tests.rs` 167, `molecule_report_summary_v1_tests.rs` 648 | Shared test setup remains in the parent. |
| A04 | `chemistry_binding.rs` 965 -> 460 | `molecule_codecs.rs` 224, `runtime.rs` 193, `sdf_codecs.rs` 137 | Binding registration remains in the parent. |
| A05 | `document_session_binding.rs` 905 -> 700 | `document_mutations.rs` 349, `live_query.rs` 136, `prepared_authoring.rs` 146 | One `#[pymethods]` owner remains in the parent. |
| R01 | `draw_stream_v1.rs` 997 -> 286 | `draw_stream_document_v1.rs` 275, `draw_stream_text_v1.rs` 309, `draw_stream_vector_v1.rs` 171 | Facade retains lowering entry points and public identities. |
| R02 | `glyph_bond_raster.rs` 999 -> 432 | `glyph_bond_raster_manifest.rs` 295, `glyph_bond_raster_sink.rs` 312 | Facade retains final-ink profile and renderer-issued source mapping. |
| R03 | `render_batch.rs` 908 -> 418 | `render_batch_atom.rs` 280, `render_batch_bond.rs` 172, `render_batch_compact_group.rs` 99 | Facade remains closed-V4 admission and paint-order owner. |
| R04 | `atom_bond_layout.rs` 989 -> 555 | `carrier_marks.rs` 196, `haworth_front.rs` 75, `label_clipping.rs` 173 | Children use the parent private test helpers. |
| R05 | `verified_molecule_label_glyph_metrics.rs` 945 -> 171 | `verified_molecule_label_layout.rs` 254, `verified_molecule_label_metrics.rs` 324, `verified_presentation_text_layout.rs` 241 | Retained owner holds font selection and borrowed face. |
| R06 | `render_interaction_tests_v1.rs` 925 -> 18 | `mutation.rs` 244, `selection.rs` 305, `translation.rs` 369 | Parent retains fixture source, fence, and child registration. |
| D01 | `core.rs` 911 -> 351 | `changed_preparation.rs` 243, `operation_preparation.rs` 256, `outcome.rs` 114 | Core remains the terminal-consumption and history-mutation owner. |
| D02 | `authoring_receipt.rs` 931 -> 466 | `durable.rs` 280, `source.rs` 235 | Parent retains public receipt types and checked factory. |
| D03 | `tree.rs` 920 -> 497 | `assembly.rs` 202, `integrity.rs` 94, `validation.rs` 191 | Parent retains wire schema, serialization, and `layout_tree`. |

Q01 scene and support modules live in `ferrum_qt` beside the existing capture
modules. The original `native_mode_input.py` remains 146 lines.

### Verified implementation evidence

- The targeted source node passed 1,464 cases with no advisory and no override.
- `source source_me.sh && pytest tests/` passed 10,076 tests.
- `./check_rust.sh` passed 1,386 tests with the same test leaf names. Five
  ignored tests were exercised separately.
- `./build.sh` and `./all_test.sh` passed 34 E2E checks, 286 binding tests, and
  451 Qt tests. The Python API remains stable.
- API comparison sampled 397 registered PyO3 class signatures and 12 Python
  classes.
- Six Atkinson metrics remain unchanged.
- Direct native raster handoff and `measure_stack.batch --fail-on-violation`
  each passed 14 strict fixtures byte-for-byte.
- `e2e_measure_stack_qt.py --fail-on-violation` passed 14 strict fixtures
  byte-for-byte.
- An isolated `--backend qt --output-directory` capture passed all 14 scenes
  and preserved unchanged documentation screenshots.
- `measure_stack.reaction_animation_audit` measured 13 reaction studies, 1,075
  frames, and 9,152 bond endpoints with zero violations, including hydrogen
  checks.
- All 1,038 CDML frame bond, composition, and transition facts matched the
  previous measurement. All 37 SMILES-decoded frames were pixel-identical.
- The 12-study gallery, playback, and 1,512 playback timestamps were
  unchanged. Forty additional `measure_stack` tests passed.
- The six-root-script advisory is unchanged. No exclusions changed, no
  workspace temporary files or bytecode remain, and the manager cleaned the
  external temporary comparison files.
- The changelog note is complete.

## Historical baseline and implementation proposal

## Context

The source-file limit gate reported 21 advisory files totaling 19,933 lines.
The baseline was stable. The targeted node reported 1,409 cases passed and 21
advisory warnings. The two excluded upstream documents and rotated changelog
history were unchanged. The exact full Python suite succeeded while reporting
these advisories. The strict Rust workspace gate succeeded. This plan was a
responsibility refactor.

## Objectives

- Split every reported file into named, cohesive modules.
- Leave every affected existing and new authored source file at 899 physical
  lines or fewer.
- Preserve Rust, PyO3, Qt, CLI, protocol, fixture, final-ink, and public import contracts.
- Finish with zero advisory warnings and clean repository evidence.

## Design philosophy

Use durable design fixes and **Atomic task decomposition**. Each new module owns
one durable responsibility. Characterize a boundary, move one responsibility,
then compare the named behavior. A failed comparison restores the last small move
and narrows the boundary. It never suppresses an advisory or adds a compatibility shim.

## Scope

- Split all 21 paths in `report_source_file_line_limit_warnings.txt`.
- Add only private helper modules, focused test modules, and Qt contract topic documents.
- Retain current public paths, wire shapes, action IDs, fixtures, and checks.
- Keep Python lines at or below 120 characters.
- Track measured counts and evidence in this plan.

## Non-goals

- Redesign chemistry, document lifecycle, rendering algorithms, or Qt workflows.
- Change public Rust, Python, CLI, or protocol contracts for a split.
- Add a source-limit override, suppression, or unrelated cleanup.
- Require interactive review or a human approval gate.

## Current state summary

Observed facts

- The advisory report names 21 paths from 900 through 999 lines. Counts from 900
  through 999 are advisory. A count of 1,000 or more is a gate failure.
- `document_tab.py` and `glyph_bond_raster.rs` are 999 lines.
- Focused Qt and binding checks have passed, including 151 Qt and binding tests,
  286 binding tests, and all 34 E2E checks.
- The exact full Python suite and strict Rust workspace gate have passed with the
  advisory baseline.

Decision

- Use 899 lines as the post-split ceiling for every target and introduced source
  module. This is strictly below 900, creates real growth room, and clears the
  advisory band. A count of 1,000 lines remains a gate failure.

## Architecture boundaries and ownership

### Mapping (milestones -> components)

| Milestone | Component | Review boundary |
| --- | --- | --- |
| M01 | Characterization receipts | Existing public behavior |
| M02 | Render batches and metrics | Closed render data and font facts |
| M03 | Draw lowering and final ink | Source order and glyph-facing pixels |
| M04 | Render and document tests | Focused test family seams |
| M05 | Protocol core | Wire parsing, preparation, summaries |
| M06 | PyO3 bindings | Rust conversion and Python surface |
| M07 | Session and Haworth domain | Lifecycle proof and deterministic layout |
| M08 | Qt interaction | Event, hit-test, completion, mutation ownership |
| M09 | Qt presentation and capture | Window, report, scene, open ownership |
| M10 | Qt contract documentation | One authoritative topic map |
| M11 | Closeout | Warnings, counts, and whole-repository evidence |

### File scope

| File or directory | Intended change | Canonical source, for generated output |
| --- | --- | --- |
| `devel/capture_gui_screenshots.py` | Retain CLI orchestration and scene registry | Imported scene and support modules, Qt capture output |
| `docs/QT_CONTRACT.md` | Retain index and authority map | Four topical Qt contract documents |
| `packages/ferrum-chem-qt.app/ferrum_qt/ferrum/` | Separate tab, line input, window, and report ownership | Existing Qt tests and scene output |
| `packages/ferrum-rust/crates/api/src/protocol/` | Separate parsing, source selection, summaries, and tests | Checked schema and protocol tests |
| `packages/ferrum-rust/crates/api/src/python_binding/` | Separate private helpers | Built extension and binding tests |
| `packages/ferrum-rust/crates/document*/src/` | Separate lifecycle and interaction test families | Crate tests and document receipts |
| `packages/ferrum-rust/crates/domain/src/haworth/` | Separate receipt proof and tree responsibilities | Haworth serialization tests |
| `packages/ferrum-rust/crates/render/src/` | Separate lowering, raster, batches, metrics, and tests | Final-ink fixtures and render tests |
| `tests/_temp/` | Hold disposable characterization comparisons | Never a tracked delivery artifact |

### Dependency DAG

`M01 -> {M02, M05, M07, M08, M09, M10}`

`M02 -> M03 -> M04 -> M11`

`M05 -> M06 -> M11`

`{M07, M08, M09, M10} -> M11`

M11 has no manual approval dependency. The manager uses recorded command results
and independent review evidence to determine completion.

### Dispatch protocol

The manager assigns each of the 21 advisory IDs to a fresh, self-contained,
independent worker and a separate fresh reviewer. Every assignment uses the same
899-line maximum, the 900--999 advisory band, the 1,000-line failure threshold,
an atomic move, and automated before/after comparison. It has no human gate.
The manager alone integrates shared registries, generated output, and the
implementation ledger after the independent review passes.

Priority begins immediately from the stable baseline. Start Q03 alongside M02.
Run R02 and R01 in M03 after the M02 seams are settled. Run A03 after A02. Run
R04 after M03.

## Milestone plan

| M | Title | Summary | Goal |
| --- | --- | --- | --- |
| M01 | Characterize split seams | Capture behavior before moves | Reversible extractions |
| M02 | Split render data and metrics | Establish stable data and font seams | Safe lowering consumers |
| M03 | Split lowering and final ink | Separate lowering from capture | Exact alignment evidence |
| M04 | Split render and document tests | Group tests by behavior | Local failures stay local |
| M05 | Split protocol core | Separate protocol responsibilities | Stable wire contract |
| M06 | Split Python bindings | Retain one registration boundary | Stable Python API |
| M07 | Split session and Haworth domain | Separate proof, assembly, lifecycle work | Deterministic domain contracts |
| M08 | Split Qt interaction | Separate input responsibilities | One event and controller owner |
| M09 | Split Qt presentation and capture | Separate shell, report, scene, open work | Stable UI behavior |
| M10 | Split Qt contract documentation | Replace one large contract | Clear authority map |
| M11 | Verify and close out | Measure all files and run gates | Zero advisories |

### M01 Characterize split seams

- Depends on none
- Deliverables include untracked receipts for each family and before counts in the ledger
- Entry criteria include a passing owning focused check
- Exit criteria include a named comparison for every move and no durable test of file placement
- Parallel-plan ready yes. Current behavior is independent by family.

Before a move, record public imports, serialized output where applicable, fixture
identifiers, action IDs, and focused commands. Use `tests/_temp/` only for
disposable comparisons. A failed characterization stops that family, restores
the last move, and records the narrower seam.

### M02 Split render data and metrics

- Depends on M01
- Deliverables include R03 and R05 source modules at 899 lines or fewer
- Entry criteria include batch JSON and glyph ID, advance, baseline, bounds, and axis receipts
- Exit criteria include unchanged batch admission and verified Atkinson glyph facts
- Parallel-plan ready yes. R03 and R05 own distinct boundaries.

R03 `packages/ferrum-rust/crates/render/src/render_batch.rs` at 908 lines

- Keep the facade, `InkBoundsV1`, `BatchSpace`, `RenderDisplayLayerV1`,
  `RenderBatchContentV4`, `RenderBatchV4`, and shared validation.
- Move atom labels and decorations to `render_batch_atom.rs`.
- Move compact-group operations to `render_batch_compact_group.rs`.
- Move bond operations and attachment axes to `render_batch_bond.rs`.
- Keep the facade as the only closed-V4 admission, target, paint-order, and z-value owner.

R05 `packages/ferrum-rust/crates/render/src/verified_molecule_label_glyph_metrics.rs` at 945 lines

- Keep the public metric type, constructor, `GlyphMetrics` implementation, and admission error.
- Move glyph run and baseline extraction to `verified_molecule_label_metrics.rs`.
- Move atom-label shaping and attachment geometry to `verified_molecule_label_layout.rs`.
- Move presentation run admission and layout accumulation to `verified_presentation_text_layout.rs`.
- Keep font selection and the borrowed `Face` at the retained owner.

Run model-contract, document-plan, SVG backend, font-environment, isotope-label,
attachment-corridor, native final-ink, and Qt final-ink checks. Differing glyph
IDs, advances, bounds, baselines, or attachment axes block the move.

### M03 Split lowering and final-ink capture

- Depends on M02
- Deliverables include R01 and R02 private modules at 899 lines or fewer
- Entry criteria include source-order, SVG, PNG, PDF, composite, manifest, and layer receipts
- Exit criteria include exact final-ink fixture facts and unchanged profile fields
- Parallel-plan ready no. Both consume the settled M02 boundaries.

R01 `packages/ferrum-rust/crates/render/src/draw_stream_v1.rs` at 997 lines

- Keep `DrawSinkV1`, `DrawRootKindV1`, errors, and lowering entry points in the facade.
- Move root dispatch and direct Haworth replacement to `draw_stream_document_v1.rs`.
- Move text runs and outline construction to `draw_stream_text_v1.rs`.
- Move vector paths, paints, and numeric helpers to `draw_stream_vector_v1.rs`.
- Use `pub(super)` helpers and retain source order at the facade boundary.

R02 `packages/ferrum-rust/crates/render/src/glyph_bond_raster.rs` at 999 lines

- Keep public identities, layers, errors, profile ID, and `rasterize_glyph_bond_layers`.
- Move manifest DTOs, hashes, layer writing, and publication to `glyph_bond_raster_manifest.rs`.
- Move `RasterSink`, TinySkia painting, transforms, and PNG encoding to `glyph_bond_raster_sink.rs`.
- Keep the 8x 3200-square final-ink profile and renderer-issued source mapping at the facade.

Run draw-stream tests and compare SVG, PNG, PDF, and composite operation order. Run the
14-fixture raster handoff, decode every layer, and compare hashes, dimensions, profile,
atom maps, and bond maps. A differing pixel receipt restores the last extraction.

### M04 Split render and document test suites

- Depends on M03 for renderer fixture stability
- Deliverables include R04 and R06 test modules at 899 lines or fewer
- Entry criteria include current named tests and shared helper behavior
- Exit criteria include unchanged test inputs and assertions with focused registration
- Parallel-plan ready yes. R04 and R06 live in different crates.

R04 `packages/ferrum-rust/crates/render/src/tests/atom_bond_layout.rs` at 989 lines

- Keep common ID, geometry, font, paint, and render-plan helpers in the parent.
- Move carrier and stereobond tests to `tests/atom_bond_layout/carrier_marks.rs`.
- Move Haworth front-form tests to `tests/atom_bond_layout/haworth_front.rs`.
- Move label masks, multi-unit charge, clipping, and refusal tests to
  `tests/atom_bond_layout/label_clipping.rs`.
- Retain the existing parent registration in `tests.rs`; in
  `atom_bond_layout.rs`, register the descendants with `#[path =
  "atom_bond_layout/carrier_marks.rs"] mod carrier_marks;` and corresponding
  `haworth_front` and `label_clipping` declarations. Descendants use `super` for
  the parent's private helpers, preserving one test-module tree.

R06 `packages/ferrum-rust/crates/document-render/src/render_interaction_tests_v1.rs` at 925 lines

- Keep the fixture source, `fence`, and directed-wedge child registration.
- Move line-hit and root-selection tests to
  `render_interaction_tests_v1/selection.rs`.
- Move translation, stale-fence, and grid-snap tests to
  `render_interaction_tests_v1/translation.rs`.
- Move deletion, reaction-choice, plus-root, and foreign-handle tests to
  `render_interaction_tests_v1/mutation.rs`.
- Retain the existing parent registration and directed-wedge child in
  `render_interaction_tests_v1.rs`. Register the new descendants there with
  `#[path = "render_interaction_tests_v1/selection.rs"] mod selection;` and
  corresponding `translation` and `mutation` declarations, so they use `super`
  for private test helpers while preserving the product API scope.

A moved test that changes result signals a regression until proven otherwise and is moved back
before diagnosis.

### M05 Split protocol core

- Depends on M01
- Deliverables include A01 through A03 modules below 900 lines
- Entry criteria include protocol schema and refusal receipts
- Exit criteria include stable wire JSON, schema, fence behavior, order, and error categories
- Parallel-plan ready partly. A01 can run beside A02. A03 follows A02 because it partitions its tests.

A01 `packages/ferrum-rust/crates/api/src/protocol/live_document_operation_v1.rs` at 940 lines

- Keep public executor and receipt types in the existing module.
- Move availability parsing, facts, and refusal translation to
  `live_document_compact_group_availability_v1.rs`.
- Move target parsing, transition execution, and receipt assembly to
  `live_document_compact_group_materialization_v1.rs`.
- Keep the executor as the only `DocumentSession` mutation owner.

A02 `packages/ferrum-rust/crates/api/src/protocol/molecule_report_core_v1.rs` at 920 lines

- Keep report preparation, execution, parsed request, and private prepared record.
- Move authenticated source selection and copied identifiers to `molecule_report_sources_v1.rs`.
- Move capacity evaluation, error mapping, DTO, stereo, and composition summaries to
  `molecule_report_summary_v1.rs`.
- Keep the core as the only owner of the prepared graph and runtime borrow.

A03 `packages/ferrum-rust/crates/api/src/protocol/molecule_report_core_v1_tests.rs` at 991 lines

- Keep shared engine, runtime, builders, and schema assertion in the parent.
- Move source, order, fence, selector-limit, and authenticated-location tests to
  `molecule_report_sources_v1_tests.rs`.
- Move composition, capacity, diagnostics, omission, and detached-snapshot tests to
  `molecule_report_summary_v1_tests.rs`.

Run focused `ferrum-api` tests and checked-schema equality after each move. Test malformed
envelopes, stale fences, foreign targets, renderer refusal, materialization, replay refusal,
paint order, selector limits, aggregate omissions, and redacted runtime refusal. A schema
difference blocks completion unless planned separately as a public contract change.

### M06 Split Python bindings

- Depends on M05 for stable protocol consumers
- Deliverables include A04 and A05 child modules below 900 lines
- Entry criteria include installed extension import and exception-category receipts
- Exit criteria include unchanged Python names, registration order, results, and failures
- Parallel-plan ready yes. The two binding parents own different public classes.

A04 `packages/ferrum-rust/crates/api/src/python_binding/chemistry_binding.rs` at 965 lines

- Keep public molecules, enums, exceptions, and `initialize` in the registration boundary.
- Move native engine lookup and error mapping to `chemistry_binding/runtime.rs`.
- Move SMILES, molblock, InChI, and export adapters to `chemistry_binding/molecule_codecs.rs`.
- Move SDF construction, import, export, and conversion to `chemistry_binding/sdf_codecs.rs`.
- Register moved `#[pyfunction]` items from the unchanged initializer in the same order.
- Run `cargo test -p ferrum-api --locked --features python-binding --lib
  python_binding::chemistry_binding` and require nonzero matching tests before extension receipts.

A05 `packages/ferrum-rust/crates/api/src/python_binding/document_session_binding.rs` at 905 lines

- Keep `PyDocumentSession`, public enums, constructors, snapshots, history, fence checks, and
  digest parsing in the parent.
- Move SMARTS receipt and live publication helpers to `document_session_binding/live_query.rs`.
- Move transforms, repair, naming, fragments, clipboard, templates, and coordinates to
  `document_session_binding/document_mutations.rs`.
- Move Wavy and bracket preparation, commit, and transition resolution to
  `document_session_binding/prepared_authoring.rs`.
- Keep one `#[pymethods]` declaration. Children supply private helpers only.

Build the extension and exercise valid and invalid SMILES, molblock, InChI, SDF, stale revision,
repeated preparation, undo or redo, and opaque live-query behavior. A changed Python signature,
exception class, public name, or GIL route restores the move.

### M07 Split session and Haworth domain

- Depends on M01
- Deliverables include D01 through D03 modules below 900 lines
- Entry criteria include CDML, observation, history, receipt, wire, and refusal receipts
- Exit criteria include deterministic serialization and unchanged lifecycle atomics
- Parallel-plan ready partly. D01 is independent. D02 precedes D03 only to limit shared test load.

D01 `packages/ferrum-rust/crates/document/src/session/admitted_transition_v1/core.rs` at 911 lines

- Keep lifecycle accessors and public prepare, commit, cancel, and history entry points.
- Move request routing and authorization claims to `operation_preparation.rs`.
- Move changed-state admission, revision and digest checks, and append-slot reservation to
  `changed_preparation.rs`.
- Move staged-outcome conversion to `outcome.rs`.
- Keep `core.rs` as the only pending-transition terminal-consumption and history-mutation owner.

D02 `packages/ferrum-rust/crates/domain/src/haworth/authoring_receipt.rs` at 931 lines

- Keep public receipt and depiction types plus the checked factory.
- Move selected-source facts, element classification, profile validation, bounds, and receipt
  construction to `authoring_receipt/source.rs`.
- Move durable rebinding, coordinate translation, and canonical ordering to
  `authoring_receipt/durable.rs`.

D03 `packages/ferrum-rust/crates/domain/src/haworth/tree.rs` at 920 lines

- Keep request, fragment, wire schema, serialization, and `layout_tree` as the public boundary.
- Move indexing, attachment, and selected-graph proof to `tree/validation.rs`.
- Move traversal and fragment construction to `tree/assembly.rs`.
- Move bounds, finite checks, clearance, and fingerprints to `tree/integrity.rs`.

Exercise atomic changed transitions, stale and foreign refusal, generated IDs, reaction outcomes,
canonical order, deterministic one through three ring layouts, branching, links, and tampered
wires. A changed CDML, observation, revision, digest, history, or fingerprint restores the move.

### M08 Split Qt interaction

- Depends on M01
- Deliverables include Q03 through Q05 modules below 900 lines
- Entry criteria include focused selection, pointer, presentation, vector, text, and lifecycle tests
- Exit criteria include one event filter and one document controller owner
- Parallel-plan ready partly. Q04 and Q05 change adjacent dispatch seams and proceed in order. Q03 is independent.

Q03 `packages/ferrum-chem-qt.app/ferrum_qt/ferrum/document_tab.py` at 999 lines

- Keep `FerrumNativeDocumentTab`, construction, observation access, selection entry points,
  lifecycle guards, and public factories.
- Move picking, viewport and scene lookup, and `_ImplicitAtomPick` to
  `document_tab_hit_testing.py`.
- Move coordinates, insertion, mutation installation, undo, redo, and refresh helpers to
  `document_tab_mutation.py`.
- Keep the tab as the sole controller and render-projection owner.

Q04 `packages/ferrum-chem-qt.app/ferrum_qt/ferrum/line_tool_completion.py` at 932 lines

- Keep direct-bond completion and presentation dispatch.
- Move arrows, paths, vectors, pluses, guidance, and refusal methods to
  `line_tool_completion_presentation.py`.
- Move text placement and its refusal to `line_tool_completion_text.py`.

Q05 `packages/ferrum-chem-qt.app/ferrum_qt/ferrum/line_tool_pointer.py` at 977 lines

- Keep the Qt event filter, gesture start, event routing, focus handoff, and update dispatch.
- Move presentation click collection, cancellation, and preview targeting to
  `line_tool_pointer_presentation.py`.
- Move completion routing to `line_tool_pointer_completion.py`.
- Pass only a validated intent and event into child helpers.

Run direct-bond, presentation creation, vector, text placement, selection restoration,
disposed-tab, and focus-loss or tool-change checks. A second event filter, controller, or
dispatch route fails the milestone and requires consolidation.

### M09 Split Qt presentation and capture

- Depends on M01
- Deliverables include Q01, Q06, and Q07 modules below 900 lines
- Entry criteria include action, open-lifecycle, report, and capture-output receipts
- Exit criteria include stable action IDs, worker cancellation, scene names, and nonempty captures
- Parallel-plan ready yes. The three owners are independent.

Q01 `devel/capture_gui_screenshots.py` at 971 lines

- Keep CLI parsing, backend selection, output-root ownership, staging orchestration, `SCENES`,
  and `main` in the retained script.
- Move window lookup, canvas input, documentation framing, capture utilities, and publication
  helpers to `gui_capture_support.py`.
- Move the 14 scene builders, dialog acceptance, and scene-specific postconditions to
  `gui_capture_scenes.py`. Keep its scene model import from
  `ferrum_qt.documentation_capture_models`.
- Pass the explicit output path from the CLI into every helper. Test in an isolated staging root
  and prove it does not overwrite `docs/screenshots`.

Q06 `packages/ferrum-chem-qt.app/ferrum_qt/ferrum/main_window.py` at 984 lines

- Keep construction, mixin composition, dependencies, and action registration.
- Move atom and bond property and history handlers to `main_window_actions.py`.
- Move open entry points, pending-open state, cancellation, and installation presentation to
  `main_window_document_open.py`.
- Keep the action registry as the single command-identity owner.

Q07 `packages/ferrum-chem-qt.app/ferrum_qt/ferrum/molecule_report.py` at 900 lines

- Keep request construction, worker and relay types, mixin, intent ownership, stale-result
  rejection, rerun orchestration, and close cancellation.
- Move validation, response decoding, presentation projection, and immutable failure facts to
  `molecule_report_contract.py`.
- Move the dialog and presentation methods to `molecule_report_dialog.py`.
- Add one durable regression only if absent. It proves a stale worker cannot reopen a report
  after its source tab closes.

Run capture `--list`, ordinary and overlay scenes, isolated output checks, action keybindings,
shared seams, open controller and delivery, replacement, molecule report, identifier contract,
and native diagnostics. A changed action ID, stale dialog, cancelled-open failure, or output name
restores the responsibility move.

### M10 Split Qt contract documentation

- Depends on M01
- Deliverables include a short `QT_CONTRACT.md` index and four topic contracts
- Entry criteria include a local-link inventory and current ownership statements
- Exit criteria include valid links, moved-section coverage, and one topic owner per rule
- Parallel-plan ready yes. It does not change runtime sources.

Q02 `docs/QT_CONTRACT.md` at 924 lines

- Keep product scope, authority flow, and a deterministic topic map in `QT_CONTRACT.md`.
- Move session observations and render-plan painter material to
  `QT_DOCUMENT_AND_RENDER_CONTRACT.md`.
- Move selection and interaction plus bond presentation editing to
  `QT_INTERACTION_CONTRACT.md`.
- Move workers, UI thread, command discovery, reference, and native open lifecycle to
  `QT_RUNTIME_CONTRACT.md`.
- Move ribbon presentation, visible state, product boundary, and verification evidence to
  `QT_PRODUCT_CONTRACT.md`.

Add one deterministic documentation check that reads the index map, requires all four local
topic links, and verifies every named moved section appears in exactly one destination. Retain a
redirect heading only when an existing anchor has a real local consumer. Otherwise update local
links in the same change. `tests/test_markdown_links.py` is completion evidence.

### M11 Verify and close out

- Depends on M04, M06, M07, M08, M09, and M10
- Deliverables include the zero-warning report, count ledger, gate receipts, and changelog note
- Entry criteria were met by every milestone receipt with no tracked temporary validation file
- Exit criteria are met: required commands passed, every target and new file is below 900 lines,
  advisories are zero, and the manager assessed the final ledger
- Parallel-plan ready no. This combined all evidence after independent work ended.

The source-file gate passed as untracked validation output. Exact repository
validation completed:

```bash
source source_me.sh && pytest tests/
```

The targeted source node and direct workspace scan covered all authored files,
including new paths without a staging dependency. They applied the same 900-line
advisory and 120-character Python requirements as the gate, confirmed no warning
for every Q, A, R, and D target, and found no new warning elsewhere.

```bash
source source_me.sh && pytest tests/test_source_file_line_limit.py
```

Rust, Qt, and CLI product verification completed: `./check_rust.sh`, focused crate
checks, built-extension binding receipts, applicable Qt and native E2E entries,
the isolated GUI capture pass, final-ink handoffs, and
`devel/run_measure_stack_qt.sh --strict`. No warning was waived and no override
was added.

## Test and verification strategy

Permanent tests protect durable public behavior. Tests that only assert a temporary private file
layout do not remain. Characterization comparisons are disposable and outside tracked files under
`tests/_temp/` during implementation.

| Evidence | Covers | Blocking response |
| --- | --- | --- |
| Per-family focused tests | Public behavior before and after extraction | Revert the last move and narrow the seam |
| Rust formatting and strict Clippy | Rust integration | Correct ownership or imports |
| Built PyO3 extension receipts | Python names, results, exception classes | Restore the parent registration boundary |
| Qt focused and E2E checks | Event, action, dialog, open lifecycle ownership | Consolidate duplicate route or stale owner |
| Final-ink handoffs | Glyph, hydrogen, bond, source-map, layer alignment | Restore rendering boundary and investigate difference |
| Markdown-link and map check | Contract reachability and coverage | Repair map, anchor, or moved section |
| Source node and workspace scan | All count and Python-width rules | Further cohesive split without suppression |
| Exact full repository suite | Cross-boundary regressions | Return to the owning milestone |

The alignment evidence is non-negotiable. Rendering splits retain final-ink fixtures, source
mappings, glyph metrics, and measured glyph-facing bond terminals. A changed alignment fact is a
rendering change and needs a separate design investigation.

## Focused verification commands

Run the applicable focused lane after its extraction, then retain its command log with the
milestone receipt. The map below names the high-value checks for each ownership boundary.

| Milestone | Focused command or test filter |
| --- | --- |
| M02--M04 | `(cd packages/ferrum-rust && cargo test --locked -p ferrum-document --test atom_label_bond_alignment_corpus glyph_bond_raster_handoff_emits_every_renderable_alignment_case -- --ignored)` |
| M05 | `(cd packages/ferrum-rust && cargo test --locked -p ferrum-api --features python-binding molecule_report)` |
| M06 | `(cd packages/ferrum-rust && cargo test --locked -p ferrum-api --features python-binding python_binding::chemistry_binding)` |
| M07 | `(cd packages/ferrum-rust && cargo test --locked -p ferrum-document changed_transition_is_renderer_admitted_atomic_and_one_use)` and `(cd packages/ferrum-rust && cargo test --locked -p ferrum-domain one_two_and_three_ring_tree_layouts_are_finite_and_storage_deterministic)` |
| M08 | `source source_me.sh && pytest packages/ferrum-chem-qt.app/tests/test_direct_bond_pointer_authoring.py packages/ferrum-chem-qt.app/tests/test_text_placement_pointer_authoring.py` |
| M09 | `source source_me.sh && pytest packages/ferrum-chem-qt.app/tests/test_action_registry_keybindings.py packages/ferrum-chem-qt.app/tests/test_window_shared_seams.py packages/ferrum-chem-qt.app/tests/test_local_document_open_controller.py packages/ferrum-chem-qt.app/tests/test_local_document_open_delivery.py packages/ferrum-chem-qt.app/tests/test_local_document_open_terminal_replacement.py packages/ferrum-chem-qt.app/tests/test_molecule_report.py packages/ferrum-chem-qt.app/tests/test_molecule_report_identifier_contract.py` |
| M10 | `source source_me.sh && pytest tests/test_markdown_links.py` |

After `./build.sh`, run the installed binding receipts and the offscreen Qt suites:

```bash
source source_me.sh && python3 -m pytest packages/ferrum-rust/crates/api/python/tests/
source source_me.sh && QT_QPA_PLATFORM=offscreen python3 -m pytest packages/ferrum-chem-qt.app/tests/
devel/run_measure_stack_rust.sh
devel/run_measure_stack_qt.sh --strict
```

Follow the [measurement stack runbook](../../../measure_stack/README.md) and
[measurement guide](../../GLYPH_BOND_MEASUREMENT.md): record fresh native and Qt captures,
manifests, contact sheets, and gallery evidence before and after a render move. For animation,
rebuild a fresh capture and gallery, then run `measure_stack.reaction_animation_audit` and
`measure_stack.reaction_playback` with separate temporary output paths as documented in the
[runbook](../../../measure_stack/README.md). The audit must preserve strict glyph-facing terminal
alignment, explicit H visibility and timing, a center gap only for declared `split` states, and
connected topology for order changes; compare the before/after receipts and timestamps.

Run `source source_me.sh && python3 -m pytest tests/test_source_file_line_limit.py::test_source_file_line_limit`.
Its passing log must report
zero advisories and `report_source_file_line_limit_warnings.txt` must not be regenerated; the
fixture clears stale reports and writes that file only when warnings exist. Also directly scan
every touched or newly added `.py`, `.rs`, and Qt-contract Markdown path from the working tree,
including unstaged paths, with the [gate's selection rules](../../../tests/test_source_file_line_limit.py):
the 1,000-line failure, 900-line advisory, and 120-character Python rules. The path set includes
`devel/`, `packages/ferrum-chem-qt.app/`, `packages/ferrum-rust/crates/`, and touched
`docs/QT*_CONTRACT.md`; it excludes ignored historical-plan Markdown. Do not alter exclusion or
count policy to make this pass.

For closeout, run the relevant [E2E registry](../../../tests/e2e/checks.tsv), `./check_rust.sh`,
the source node above, and Q01's fresh isolated-output capture harness before comparing its
gallery evidence. Do not publish screenshots to documentation from this closeout lane. A failing
focused check restores or narrows its last responsibility move; a changed render receipt begins a
separate rendering investigation.

## Migration and compatibility policy

Ferrum is pre-production, but this plan retains current in-repository contracts to isolate
refactor risk. Private modules may receive durable names. Public Rust paths, PyO3 class and
function names, CLI behavior, checked schemas, JSON, Qt action IDs, fixture names, and documented
contracts stay stable. No legacy alias is introduced. A split that requires a public change stops
and becomes a separate contract-change plan.

## Risk register

| Risk | Impact | Trigger | Owner | Mitigation |
| --- | --- | --- | --- | --- |
| Arbitrary cuts | Hidden coupling and repeat growth | A child has mixed duties or parent stays large | Owning ID | Move one named responsibility with a receipt |
| Final-ink drift | Visible bond or glyph misalignment | A metric, layer, or pixel receipt differs | R01 and R02 | Restore the renderer-issued mapping boundary |
| PyO3 registration drift | Import or exception change | Built extension differs | A04 and A05 | Keep registration and one `#[pymethods]` owner in parent |
| Qt event duplication | Double commit or lost cancellation | More than one event filter or route | Q03 through Q05 | Retain one validated dispatcher |
| Protocol schema drift | Consumer incompatibility | Schema or wire JSON differs | A01 through A03 | Keep conversion at protocol core |
| Scope creep | Refactor becomes redesign | Proposed behavior change | Manager | Stop ID and write a separate plan |
| Plan drift | Unsupported completion claim | Missing count or receipt | M11 | Require one ledger row per ID |

## Rollout and release checklist

- [x] Record every target before and after count.
- [x] Record every new source module and confirm it is below 900 lines.
- [x] Confirm no override or warning suppression changed.
- [x] Confirm the warning report has zero advisories.
- [x] Confirm `source source_me.sh && pytest tests/` succeeds.
- [x] Confirm Rust, extension, Qt, CLI, E2E, and final-ink evidence succeeds.
- [x] Remove disposable validation artifacts outside tracked files.
- [x] Update this ledger and `docs/CHANGELOG.md` with completed facts.

## Documentation close-out requirements

- The ledger records every completed ID.
- `docs/CHANGELOG.md` has the concise factual maintenance bullet.
- The completed ledger remains in `docs/active_plans/active/`. The administrative
  archive move requires human-owned Git staging under `REPO_STYLE.md`.
- Disposable comparisons outside tracked files were removed.

## Completion decisions

- The manager applied this plan's ownership and evidence rules.
- Each extraction retained its named behavior, public contract, and count checks.
- The unchanged six-root-script advisory remains separate from this completed warning set.

## Progress status

The preceding historical proposal records the original scope and extraction
intent. The completed ledger at the top is the authority for current status,
counts, and verified evidence. M11 is complete and has no human gate. The
completed ledger remains in place pending the repository's human-owned archive
administration.
