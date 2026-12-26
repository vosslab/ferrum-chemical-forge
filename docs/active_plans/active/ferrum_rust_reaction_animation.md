# Plan: Ferrum Rust reaction animation

> Superseded by [ferrum_reaction_choreography.md](ferrum_reaction_choreography.md),
> which defines the implemented V2 external-CDML and optional-SMILES reaction
> animation contract. Its completion record is
> [ferrum_reaction_choreography_progress.md](ferrum_reaction_choreography_progress.md).

## Context

Ferrum already owns CDML documents, projection, font verification, and native static rendering.
Extend those boundaries so Rust callers and the `ferrum` CLI can render a sequence of explicitly
authored chemical changes with reproducible geometry, timing, and exports.

## Objectives

- Deliver the `ferrum-reaction-v1` JSON contract and a reusable `ferrum_api::reaction` API.
- Expose `ferrum reaction schema`, `validate`, `inspect`, `render`, and `animate`.
- Produce inspectable SVG, RGBA, PNG, and looping WebP with the existing Ferrum label and bond rules.
- Prove chemistry, geometry, and timing through progressive examples and independent consumers.

## Design philosophy

Apply **fix the design, not the symptom** and **use the scientific method** from
[REPO_STYLE.md](../../REPO_STYLE.md). CDML owns the starting graph, Rust owns each subsequent
validated graph, and the renderer owns placement and drawing. Use focused experiments and decoded
output to choose and verify implementation details. Store only the state and configuration needed
to express the sequence.

## Scope

- Establish a clean, current Rust, Cargo, PyO3, rustdoc, and local native build baseline.
- Reuse verified fonts, final-ink measurements, document projection, and the Rust drawing backend.
- Validate molecule-qualified atom targets and bond targets expressed as atom pairs. Support
  immutable states, transactional edits, explicit proton transfer, highlights, motion, rotation,
  and electron-pair arrows.
- Deliver the public adapters, examples, consumer and visual verification, and documentation.

## Non-goals

- Coordinate changes in another repository.
- Add interactive Qt authoring, a reaction prediction engine, or a chemistry implementation in Python.

## Current state summary

The reported M01 baseline is clean formatting, 1,269 passing Rust tests, five ignored Rust tests,
three `must_use` findings, 267 PyO3 checks, and 3,144 rustdoc missing-documentation warnings.
M01 records the commands and environment when available, M04 classifies compiler findings, and M08
establishes the current rustdoc diagnostics and evidence. Current execution evidence lives
in [ferrum_rust_reaction_animation_progress.md](ferrum_rust_reaction_animation_progress.md).

The existing Rust renderer shares a checked draw stream for document SVG and raster output.
Keep its plan-admission, paint-order, label-outline, and physical coordinate semantics. The
existing glyph measurements observe rendered ink from named fixtures and supply the starting
criterion for visual acceptance. See [m13_svg_plan_backend_v1.md](../reports/m13_svg_plan_backend_v1.md)
and [glyph_bond_visual_quality_goal.md](glyph_bond_visual_quality_goal.md).

## Architecture boundaries and ownership

### Mapping (milestones -> components)

| Milestones | Component | Review boundary |
| --- | --- | --- |
| M01-M09 | Workspace, native adapter, and build | Toolchain and lockfile, Rust policy, package and import |
| M10-M13 | Font, measurement, and render bridge | Font identity, final ink, stable draw operations |
| M14-M18 | Contract, document state, and engine | Qualified references, immutable states, transactional graph changes |
| M19-M23 | Frame evaluation and mechanism | Pose, timing, visual context, and chemically correct intermediate states |
| M24-M27 | Rust facade, CLI, and export | Public operations, error behavior, output formats |
| M28-M32 | Examples, consumers, acceptance, and docs | Reproducibility through the normal entry points |

### File scope

| Path | Responsibility and source |
| --- | --- |
| `packages/ferrum-rust/Cargo.toml`, `Cargo.lock`, member manifests, Rust and build scripts | Workspace policy, compiler baseline, and reproducible native artifacts |
| `packages/ferrum-rust/crates/api-python/` and existing PyO3 adapter | Build, import, and verify the shipped Python extension |
| `packages/ferrum-rust/crates/render/`, `crates/render-contract/`, `crates/document-render/`, `measure_stack/` | Existing render-plan and draw boundaries, bundled font catalog, glyph and geometry evidence, and native output |
| `packages/ferrum-rust/crates/document*/` and existing chemistry crates | Own CDML ingress, source identity, and reusable graph and projection operations |
| `packages/ferrum-rust/crates/api/` and reaction modules | Own the shared versioned schema, public Rust entry point, and thin CLI commands |
| `packages/ferrum-rust/crates/api/examples/`, Ferrum fixtures, and `tests/_temp/` | Authored JSON/CDML examples and disposable generated images, probe projects, and acceptance receipts |
| `docs/` | Public usage and API contracts, decision records, progress, and changelog |

Paths beginning `crates/` in this table are relative to `packages/ferrum-rust/`. The manager
assigns shared files such as manifests, module roots, adapter registration, and the changelog to
one editor at a time. Identify the source of an example or generated artifact in its receipt.

### User-facing contract

`ferrum-reaction-v1` is a versioned JSON document carrying CDML, canvas, timing, steps, and
highlights. The contract owner defines the exact field and event types, timing units and boundaries,
reference and error semantics, and schema export from one authoritative Rust definition. Each step
resolves atom references in its applicable state using `molecule_id/atom_id`. A bond reference
is the unordered pair of its two qualified atom references, including for bonds connecting atoms
from different starting molecules. Invalid steps fail before publishing any
of that step's durable changes. Frame evaluation reads admitted states and derives transient draw
operations without changing those states. APIs and commands use the same parsed model and
validation path. `inspect` reports issued state and frame facts so consumers can verify what was
rendered.

## Milestone plan

The table gives each delivery unit and its outcome. The entry and exit table below supplies its
dispatch dependencies and verification.

| M | Title | Summary | Goal |
| --- | --- | --- | --- |
| M01 | Baseline | Capture workspace, PyO3, and rustdoc observations | Comparable starting evidence |
| M02 | Toolchain | Align workspace Rust requirements and verification | Supported repeatable compiler |
| M03 | Cargo dependencies | Refresh manifests and review the locked graph | Reproducible compatible dependencies |
| M04 | Compiler | Repair actionable compiler and Clippy findings | Warnings-denied Rust check |
| M05 | PyO3 | Refresh and verify the native Python boundary | Installed extension retains expected behavior |
| M06 | Module ownership | Clarify implementation and public entry points | Coherent dependency direction |
| M07 | Safety | Verify safety and error boundaries | Invalid input receives controlled errors |
| M08 | Rustdoc | Repair Rust documentation and coverage gaps | Buildable public API documentation |
| M09 | Native delivery | Build and run normal packaged entry points | Current native artifacts load and run |
| M10 | Glyph alignment | Measure serving axis, gap, and collision | Correct bond attachment from actual ink |
| M11 | Verified fonts | Verify Next labels and fixed Mono faces | Reproducible font identity and metrics |
| M12 | Hydrogen measures | Measure hydrogen and label decorations | Reliable explicit and displayed H geometry |
| M13 | SVG geometry | Bridge frame geometry to native rendering | Shared clipping, outlines, and paint order |
| M14 | Qualified references | Resolve qualified atom IDs and unordered bond endpoint pairs | No cross-molecule identity ambiguity |
| M15 | Highlights | Resolve and render step-scoped highlights | Stable target and layer semantics |
| M16 | Immutable states | Load CDML and snapshot reaction states | Source and prior states stay intact |
| M17 | Transactional edits | Apply bond, order, and charge edits | All changes commit together or fail together |
| M18 | Proton transfer | Move an explicit proton between atoms | Conserved atom identity and valid charge edits |
| M19 | Motion and rotation | Interpolate authored poses | Predictable translation and rotation |
| M20 | Transient frames | Evaluate frames across timed steps | Reproducible intermediates and endpoints |
| M21 | Stable geometry | Fix canvas and scene geometry over the timeline | No unintended recentering or scale jumps |
| M22 | Electron-pair arrows | Render typed curved mechanism arrows | Legible, chemically meaningful endpoints |
| M23 | Carbonyl hydration | Exercise a multistep mechanism | Verified intermediates and final state |
| M24 | Rust API | Export operations via `ferrum_api::reaction` | Independently callable library |
| M25 | CLI | Route all five `ferrum reaction` commands | Shell-accessible workflow |
| M26 | SVG, RGBA, and PNG | Export one admitted frame in each format | Consistent dimensions, paint, and alpha |
| M27 | Looping WebP | Encode the evaluated timeline | Decodable ordered frames, durations, and loop |
| M28 | Progressive examples | Add small, hydration, hemiacetal, and enolase net examples | Runnable teaching and validation fixtures |
| M29 | Independent consumers | Exercise Rust dependency and Python subprocess | Public contract works outside workspace internals |
| M30 | Decoded visual chemistry | Check images against authored graph and geometry expectations | Verification independent of drawing metadata |
| M31 | Documentation | Document authoring, commands, API, and output | Users can reproduce the examples |
| M32 | Integration | Verify repository, evidence, and handoff | All milestones accounted for and accepted |

An entry requires accepted dependencies or the named handoff from the current owner. Initial
contract agreement covers field names and semantics for parallel work. Parallel preparation uses
frozen inputs and disjoint files. Integration waits for accepted shared dependencies.

| M | Entry dependency and reason | Deliverable and exit check |
| --- | --- | --- |
| M01 | Current checkout and baseline brief | Record commands, current status, counts, and known gaps for fmt, Rust tests, compiler, PyO3, and rustdoc. Classify discrepancies by owning lane. |
| M02 | M01 establishes the comparison | Confirm selected compiler, edition, workspace minimum, Cargo, fmt, and Clippy agree with repo policy. Verify invocation from the workspace. |
| M03 | M02 sets toolchain compatibility | Review direct dependencies, release/API changes, features, and lockfile. The intended locked graph checks and tests. |
| M04 | M03 fixes the graph under test | Resolve the three reported `must_use` findings or record their current disposition. Locked workspace check and strict Clippy pass. |
| M05 | M03 selects compatible PyO3 packages | Real extension builds and loads in Python 3.12. Existing adapter checks pass with the baseline count accounted for. |
| M06 | M02 and contract boundary establish crate and module roles | Review dependencies and public exports. Behavior tests pass after ownership changes, with domain logic independent of Python. |
| M07 | M03 and M06 establish dependency and code ownership | Confirm workspace safety policy, explicit input/resource errors, and dependency provenance where changed. Exercise invalid inputs and failed operations. |
| M08 | M04 gives a compiling workspace | Reproduce and classify missing-docs warnings. Resolve actionable diagnostics and build current workspace rustdoc and doctests. |
| M09 | M04 and M05 give compiling native targets | Run the normal local build, invoke the staged CLI, and import and exercise the staged extension by its shipped name. Record platform and artifact provenance. |
| M10 | M01 and the existing measurement corpus provide reference inputs | Run current ink measurements for serving axis, gap, and collision. Record the fixture, profile, and any classified failure. |
| M11 | M01 and the repository font catalog provide fixed inputs | Verify catalog identity and the selected proportional Atkinson Hyperlegible Next Regular label face. Verify bundled Atkinson Hyperlegible Mono fixed-width behavior from the admitted face. |
| M12 | M10 supplies thresholds and M11 supplies verified faces | Measure explicit H and displayed hydrogen/decorations from rendered output. Cover their effects on gap and collision using named fixtures. |
| M13 | M11 supplies the verified face and M12 supplies baseline ink evidence | Render a representative frame through the native geometry path. Check SVG structure, finite geometry, clipping, label outlines, and paint order. |
| M14 | Agreed reference semantics from the shared contract | Resolve same-local-ID atoms in different molecules correctly and accept bond endpoints in either order. Unknown or ambiguous references fail with step and target context. |
| M15 | M14 resolves targets and M13 provides draw operations | Highlight atoms and bonds at the authored frames with deterministic layer order. Reject invalid references and verify overlay alignment. |
| M16 | M14 supplies identity and agreed CDML ingress semantics | Parse starting CDML, expose inspectable states with identity intact, and prove an evaluation cannot change the source or a prior state. |
| M17 | M16 supplies immutable input and output states | Validate bond creation/removal/order and charge edits together. An invalid edit leaves all starting facts intact and publishes no partial next state. |
| M18 | M17 supplies one transactional step | Transfer explicit H with continuous identity, correct donor/acceptor connectivity and expected formal charges. Reject incompatible references or resulting state. |
| M19 | M16 provides stable atom and molecule identities | Evaluate authored translation and rotation against known landmarks and endpoints. Assert finite poses. |
| M20 | M17 and M19 give step endpoints and pose evaluation | Verify authored timestamps, boundaries, and intermediate presentation. Discrete graph changes occur at defined boundaries while frame evaluation preserves durable states. |
| M21 | M13 and M20 supply render and timeline geometry | Compare decoded or inspected landmarks across the timeline at the same canvas scale and placement. Motion moves only intended content and supported frames fit. |
| M22 | M14, M20, and M21 supply identities, poses, and stable coordinates | Verify electron-pair arrow source, destination, curve, arrowhead direction, and visibility during the authored step. |
| M23 | M18, M20, and M22 support the full mechanism | Run the multistep hydration example and verify connectivity, charge and H observations, authored arrows, and the final product. |
| M24 | M15, M23, M26, and M27 provide the operations | Compile a Rust caller of `ferrum_api::reaction`. It obtains schema, validates, inspects, renders, and animates through the public facade and receives actionable errors. |
| M25 | M24 exposes the calls and M09 supplies the CLI build path | Exercise all five commands and help through the executable. Invalid input exits unsuccessfully with diagnostics and no partial published output. |
| M26 | M13, M15, and M21 provide the native frame | Parse SVG, inspect dimensions and alpha in RGBA, and independently decode PNG. Verify consistent scene geometry and useful errors on unsupported output or bounds. |
| M27 | M20 and M26 provide timing and raster frames | Independently decode a looping WebP. Check dimensions, order, frame delays, cumulative timing, and loop metadata against the authored timeline. |
| M28 | M23 and M25 provide a verified mechanism and CLI | Run the progressive examples including hemiacetal and enolase net, checking each declared starting graph, key intermediate states, and final outcome as applicable. |
| M29 | M24 and M25 expose independent consumer routes | Build a separate Cargo project using `ferrum_api::reaction` and invoke the staged executable via Python `subprocess`. Verify usable outputs and actionable failure behavior from both. |
| M30 | M26-M29 provide real output and varied fixtures | Decode final artifacts independently. Verify expected bond, label, highlight, arrow, and position changes at selected timestamps and validate timing and loop facts. |
| M31 | M24-M30 establish public behavior and proof | Publish authoring, API, CLI, format, limits, and example instructions. Independently run the documented examples and check links. |
| M32 | M01-M31 are accounted for and required reviews pass | Rerun final normal-entry and repository checks, reconcile results with baseline, and link reproducible consumer and visual evidence in the ledger. |

Parallel-plan ready: yes. The baseline, policy, contract, and renderer evidence have separate
owners. Contract consumers can develop against agreed fixtures while upstream implementation
proceeds. Owners sequence shared files and review the listed prerequisites before integration.

## Test and verification strategy

- Run focused Rust tests and format checks during edits. At integration run `./check_rust.sh`
  and `./build.sh`, then use `source source_me.sh && python3` for the installed-extension suite,
  selected CLI and Qt checks, and Python subprocess acceptance. Check each entry point's runner
  dependencies against the session's execution boundaries. The aggregate `./all_test.sh` hygiene
  lane uses Git discovery. Verify affected paths directly and record exit status, test counts, and
  any uncovered checks.
- Keep durable coverage for qualified identity, atomic rejection, explicit H identity, timing
  boundaries, and public contract behavior. Use the existing render corpus and temporary decoded
  measurements for campaign evidence. Follow [PYTEST_STYLE.md](../../PYTEST_STYLE.md).
- Validate decisions with the smallest representative fixture, including a negative control for
  meaningful gates. Decode file outputs with an independent consumer. Derive expected chemistry
  from authored fixtures and comparison frames, using the admitted timeline for frame selection.
- Require a fresh independent review of each integrated workstream and final combined behavior.
  Record the reviewer, scope, commands, evidence, and disposition in the progress ledger. Route a
  failure to the owner, fix or refine the boundary from the evidence, rerun the failing check and
  affected checks, and request a fresh review. Keep independent ready work moving during retries.
- The manager resolves open implementation choices by testing the simplest candidate against the
  contract and observed failure, recording the decision and consequence, and rerunning dependents
  when shared semantics change. Builds, measurements, review, repair, and closure are automated.

## Migration and compatibility policy

Use one canonical reaction schema and one Rust implementation shared by the public API and CLI.
Existing CDML and document operations remain governed by their existing contracts. Check retained
CLI and Python behavior through established entry points as the Rust baseline changes.

## Risk register

| Risk | Impact | Trigger | Owner | Mitigation |
| --- | --- | --- | --- | --- |
| Qualified targets resolve incorrectly | Wrong atom or bond changes | A fixture repeats a local ID | Contract and document | Prove molecule-scoped atom resolution and order-independent bond selection before evaluation |
| Edits or rendering leak changes into prior states | Inspection and replay disagree | Rejected or repeated evaluation changes prior facts | Engine and frames | Compare source and checkpoints before and after rejection and repeated evaluation |
| Label or canvas drift | Decoded animation misrepresents the mechanism | Ink measurements or landmarks diverge | Fonts, render bridge, and acceptance | Trace the issue to its owning font, geometry, or frame rule and rerun decoded evidence |
| Encoder timing differs from the authored sequence | Misleading tempo, hold, or looping | Decoded cadence or loop metadata differs | Export | Compare interval and cumulative duration, fix encoder mapping, then repeat decode |
| Documentation or implementation drifts from an agreed contract | Consumers depend on stale syntax or behavior | Public smoke or example fails | Contract, guide, and manager | Update the authoritative definition, regenerate or update dependents, and rerun consumers |

## Rollout and release checklist

- [x] Final locked Rust verification and local native build both pass.
- [x] Independent Rust and Python subprocess consumers reproduce the examples.
- [x] Decoded visual and timing evidence passes for the selected example frames.
- [x] Fresh integration review disposes of findings and records final evidence.

## Documentation close-out requirements

- Complete [ferrum_rust_reaction_animation_progress.md](ferrum_rust_reaction_animation_progress.md)
  with final decisions, milestone dispositions, reviewer scopes, and evidence locations.
- Update [FERRUM_API_CONTRACT.md](../../FERRUM_API_CONTRACT.md), [USAGE.md](../../USAGE.md),
  and [CHANGELOG.md](../../CHANGELOG.md) with the delivered public behavior.
- Preserve reproducible commands and required receipts. Prune temporary checks whose outcomes are
  documented and whose continued retention has no durable regression value.
