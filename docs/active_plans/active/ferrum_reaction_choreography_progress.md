# Ferrum reaction choreography progress

This ledger closes the execution work for
[ferrum_reaction_choreography.md](ferrum_reaction_choreography.md). It records
the observed acceptance evidence for the pre-production V2 reaction animation
system. The evidence covers the shipped example corpus. It does not prove
alignment for every future structure an author may supply.

## 2026-12-27 playback recheck

The [glycolysis example](../../REACTION_COOKBOOK.md#follow-glycolysis-steps-4-and-5)
brings the current set to 13 CDML studies. All 1,885 sampled states passed
the playback audit, including 363 for glycolysis. The glycolysis loop keeps
30 atoms and total charge -4 through both net transformations. The second
transformation now plays continuously in both smooth and energetic modes.
Seven separate steroid rotations passed all 49 measured WebP frames.
The original delivery counts below refer to the earlier example set.

## Accepted decisions

| ID | Decision | Evidence |
| --- | --- | --- |
| C01 | V2 replaces the pre-production embedded-CDML format. JSON references bounded external CDML files and can use trusted inline SMILES. | Schema, resolver, CLI, protocol, and examples use `ferrum-reaction-v2`. |
| C02 | Structure changes use complete persistent identity correspondence or an explicit map. | Admission rejects ambiguous, incomplete, duplicate, and incompatible mappings. |
| C03 | Ferrum choreographs chemical changes by default, while JSON supplies timing, intensity, and path overrides. | Deterministic preparation and sampling tests cover `auto`, energetic, smooth, and instant intervals. |
| C04 | Bond breaking and formation use native glyph clipping before transition geometry. | A positive split or grow has two attached halves of at least 2.5 stroke widths and a center gap of at least one stroke width. Infeasible bonds are refused. |
| C05 | Bond-order changes stay connected while lanes move. | A single stroke stays centered until the lanes have a stroke-wide channel. The audit checks the expected lane count at each sampled progress value. |
| C06 | Strict visual evidence measures atom and bond ink separately from highlights and arrows. | The archival and rapid audits use renderer-issued source-order groups, while decoded WebP checks use the full presentation. |

## Milestone ledger

| Milestones | Status | Completion evidence |
| --- | --- | --- |
| M01 | Completed | The baseline was recorded before the Rust policy refresh. |
| M02-M04 | Completed | V2 schema, external source references, and resolver ownership are implemented and specification reviewed. |
| M05-M06 | Completed | Native SMILES preserves individually mapped explicit H. The rebuilt staged mapped-H smoke passed after the registration correction. |
| M07-M11 | Completed | Complete correspondence, immutable ordered keyframes, target-derived chemistry, formal-charge conservation, and diagnostics are covered by focused engine and protocol tests. |
| M12-M17 | Completed | Orientation-preserving fitting, residual interpolation, paths, obstacle routing, and exact endpoints are admitted and tested. |
| M18-M24 | Completed | Deterministic sampling supplies tension, recoil, approach, connection, settling, and exact endpoint behavior without overriding authored paths. |
| M25-M30 | Completed | Native clipping, readable split/grow halves, center gaps, continuous order lanes, and strict label admission passed dense renderer sweeps and corrected all discovered transition defects. |
| M31-M35 | Completed | The shared Rust facade, safe CLI source boundary, protocol V2, SVG/PNG/RGBA/WebP render path, and 12-study gallery are implemented. |
| M36-M37 | Completed | Eight migrated CDML timelines, five focused studies, and a separate mapped-SMILES pose workflow validate and animate. The 12 CDML WebPs produced by the staged CLI are byte-identical to the Rust gallery artifacts. Two clean gallery and capture regenerations matched. |
| M38-M39 | Completed | The static native and Qt corpora each report zero violations for 14 fixtures. The full animation receipts below accepted the regenerated V2 gallery. |
| M40 | Completed | Rust and Python consumers prepare, inspect, render, validate failures, and export reaction artifacts through public interfaces. |
| M41 | Completed | Fresh full-resolution decoded WebP review accepted the corrected H-Cl break at 720 ms, ammonia association at 760 ms, mapped proton transfer, and sampled order changes. |
| M42 | Completed | API, cookbook, usage, contract, examples, generated gallery, and changelog describe V2 and its separated SMILES smoke. Documentation review corrected formal-charge wording to match the total-charge rule. |
| M43 | Completed | The full integration, visual, consumer, native, Qt, Python, and reaction evidence routes accepted the final workspace state. |

## Final evidence

The final checks address the high-impact risk from the original review, namely
whether a human can see a glyph-aligned bond terminal at every visible reaction
state.

| Evidence route | Decisive result | Scope and limit |
| --- | --- | --- |
| Rust policy gate | 1,386 Rust tests passed with strict Clippy and Rust documentation warnings denied. Five separately exercised native/font checks also passed. | Rust workspace and documented public APIs. |
| Static final ink | Native and Qt measurement corpora each accepted 14 fixtures with zero violations. | Fixed molecule fixtures. |
| Archival animation recheck | 1,038 archived frames passed under the final split and order-transition policy. The 9,078 measured endpoints had zero label collisions. Maximum centerline error was 0.04948 glyph height. | Saved V2 gallery manifests. Initial order-transition topology findings were audit-classification errors and were remeasured under the corrected connected-lane policy. |
| Archival source coverage | The separate SMILES archival audit accepted 37 frames. A fresh rerender of H-Cl cleavage, association, and mapped proton transfer accepted 178 frames. Native-PNG and decoded-WebP ink masks had minimum intersection-over-union of 1.0 across 1,075 retained comparisons. | Explicit-SMILES and the high-risk transition examples. |
| Rapid decoded playback | 12 reactions, 1,512 public SVG samples, and 1,038 decoded WebP display frames passed. It measured 1,039 distinct SVG-and-facts samples and safely reused 473 identical holds. Minimum full-presentation intersection-over-union was 0.99525. Hydrogen count, cap height, baseline, and side checks had zero failures. | Fast independent playback confirmation. The retained archival receipt remains the durable evidence. |
| Consumers and staged workflows | The rebuilt staged CLI validated and animated all 13 JSON scripts. The 13 CLI and Qt smokes, Rust and Python consumers, and 286 Python binding tests passed. The 151 targeted Qt/native checks also passed, with intentional overlap between those scopes. | Public caller paths and staged local runtime. |
| Repository suite | `source source_me.sh && pytest tests/` passed. The suite emitted 21 non-blocking source-size advisories. | Repository Python and hygiene checks. |

## Review and correction record

- `v2specinput` and `v2protocol` accepted ingress, mapping, CLI, and protocol
  ownership after generated-schema and mapped-H coverage were added.
- `v2specmotion` and `v2eyes` exposed invisible positive H-Cl and association
  fragments. `v2tipfix` and the final renderer correction changed the geometry
  to readable attached halves and preserved the visible center gap.
- `v2quality` exposed a mapped-H collision at 350 ms. `v2posefix` corrected
  retained-fragment registration. The fresh staged mapped-H smoke passed.
- `v2hcorrection`, `v2audit`, `v2fastproof`, and the final audit correction
  separated molecule ink from presentation overlays, distinguished 0-to-N
  splits from order changes, and checked complete playback timing.
- `v2decodedeyes` independently reviewed full-resolution decoded output. Its
  initial downscaled observation was corrected before acceptance because the
  scaling removed narrow three-pixel transition strokes.
- `v2endcheck` found one documentation mismatch. Per-atom formal charges may
  change during a valid mechanism while total formal charge remains conserved.
  `v2accuratedocs` corrected the public wording.

## Repeatable verification

Run these commands from the repository root. The capture and audit paths are
deliberately caller-selected so each run has fresh evidence.

```bash
./build.sh
source source_me.sh && python3 tests/test_reaction_smiles_v2.py
source source_me.sh && pytest tests/
source source_me.sh && python3 -m measure_stack.batch \
  --manifest-root output_glyph_alignment/v2 --fail-on-violation
```

Build a clean Rust capture and verified animation set as described in
[measure_stack/README.md](../../../measure_stack/README.md), then run both
animation evidence routes with empty caller-selected directories. The Rust
example publishes `output_reactions/summary.json` after checking the CDML
studies. The latest run listed 1,244 decoded frames and 70 proof times.
The separate SMILES case runs through the staged CLI.

```bash
source source_me.sh && python3 -m measure_stack.reaction_animation_audit \
  --input-dir examples/reactions --capture-dir CAPTURE_DIR --output-dir ARCHIVE_DIR
source source_me.sh && python3 -m measure_stack.reaction_playback \
  --capture-dir CAPTURE_DIR --webp-dir output_reactions --output PLAYBACK_REPORT.json
```

`CAPTURE_DIR`, `ARCHIVE_DIR`, and `PLAYBACK_REPORT.json` are placeholders.
The archival command retains per-frame layers and reports. The playback command
is a complementary decoded-WebP check and does not replace the archival receipt.
