# Ferrum reaction animation progress

This ledger records delivery evidence for
[ferrum_rust_reaction_animation.md](ferrum_rust_reaction_animation.md). `Verified` means the
listed check passed. The counts below describe the original eight-study release.
For the current twelve CDML studies and separate SMILES run, see the
[choreography ledger](ferrum_reaction_choreography_progress.md).

## Milestone ledger

| Milestones | Status | Evidence and remaining action |
| --- | --- | --- |
| M01 | Baseline recorded | Previous baseline: 1,269 Rust tests passed and 5 were ignored. It recorded 3 compiler findings, 267 PyO3 checks, and 3,144 missing-docs warnings. |
| M02-M03 | Verified | macOS arm64 uses Rust and Cargo 1.101.0. The workspace policy and locked dependency graph were checked. |
| M04-M08 | Verified | `spec_retry` accepted source M04-M31. `RUSTDOCFLAGS='-D warnings -D missing-docs' ./check_rust.sh` passed with 1,331 Rust tests, 0 failed, and 5 ignored. |
| M09 | Verified | `./build.sh` produced the CPython 3.12.16 staged CLI, GUI launcher, and extension. Their receipt was validated. |
| M10-M12 | Verified | 92 font assets were verified. Atkinson Hyperlegible Next Regular H and collision measurements are stable. 14 Rust and 1 ammonium materialized fixtures passed. |
| M13 | Verified | Native SVG geometry, clipping, label outlines, and paint order are covered by the materialized and decoded fixtures. |
| M14-M18 | Verified | Qualified identity, immutable state, transactional edits, and explicit-H transfer passed source and final integration review. |
| M19-M21 | Verified | Timed poses and stable scene geometry passed final integration review. The 14 strict Qt fixtures report no violations. |
| M22-M23 | Verified | `review_d10` accepted donor-capacity repairs. The added repeated-bond regression passed in the focused 7/7 CLI rerun. |
| M24-M25 | Verified | Rust facade and staged CLI are exercised by retained consumers. 9 retained CLI smoke checks passed. |
| M26-M27 | Verified | Rust and Python consumers produced byte-identical SVGs and an 11-frame, 600 ms WebP. |
| M28 | Verified | Final gallery contains 8 SVGs, 8 lossless WebPs, 597 decoded frames, and 42 proof PNGs. |
| M29-M30 | Verified | Separate Rust and Python routes produced matching artifacts. Decoded gallery evidence covers the declared visual chemistry. |
| M31 | Verified | `spec_retry` accepted the source documentation. [REACTION_COOKBOOK.md](../../REACTION_COOKBOOK.md) consumer instructions and gallery links passed headless checks. |
| M32 | Accepted | Final integration review is ready to close with no implementation blockers or drift. |

## Decisions and review status

| Decision | Status | Recorded outcome |
| --- | --- | --- |
| D1 | Verified | Rust 1.101.0 and the 2024-edition workspace configuration are in use. |
| D2-D5 | Verified | Atkinson Hyperlegible Next Regular remains the proportional reaction-label face. Decoded H and collision measurements are stable. |
| D6-D7 | Verified | Contrast and molecule-qualified, unordered bond identity rules passed final integration review. |
| D8 | Verified | CDML stages repeated molecule-local IDs while preserving qualified source identity. |
| D9 | Verified | Scheduled playback frames receive geometry validation. |
| D10 | Verified | `review_d10` accepted the transient-arrow donor-capacity repair. Its repeated-bond regression passed in the focused 7/7 CLI rerun. |
| D11 | Verified | Named CLI input opens only a regular file with `NOFOLLOW` and `NONBLOCK`. Output publication is atomic create-new. |
| D12 | Verified | `reaction_scene/molecule.rs` performs a per-run collision sweep. Its step-1, 500 ms regression passed. |

`quality_final` reported the D10 gap. `review_d10` accepted the repair and focused regression.
The independent integration review found no implementation blockers or drift.

## Reproducible evidence

Run these commands from the repository root unless a command changes directory explicitly.

```bash
RUSTDOCFLAGS='-D warnings -D missing-docs' ./check_rust.sh
./build.sh
mkdir -p tests/_temp
(cd packages/ferrum-rust && cargo test --locked -p ferrum-document --test atom_label_bond_alignment_corpus glyph_bond_raster_handoff_emits_every_renderable_alignment_case -- --ignored)
source source_me.sh && python3 -m measure_stack.batch --manifest-root output_glyph_alignment/v2 --fail-on-violation
source source_me.sh && PYTHONPATH="$PWD/tests:$PYTHONPATH" python3 tests/e2e/e2e_measure_stack_qt.py --output-dir "$(mktemp -d "$PWD/tests/_temp/measurement_qt.XXXXXX")" --fail-on-violation
(cd packages/ferrum-rust && cargo run --release --locked -p ferrum-api --example reaction_gallery -- ../../examples/reactions ../../output_reactions)
```

- The strict Rust run above passed with 1,331 tests, 0 failed, and 5 ignored. All five opt-in
  Rust tests also passed. Three ran against
  `build/runtime/python/.dylibs/libferrum_chem.dylib` and two glyph tests.
- `measure_stack.batch` accepted 14 Rust fixtures and 1 ammonium materialized fixture. The Qt
  capture lane accepted 14 strict fixtures with no violations.
- The native corpus measured 60 endpoints across 14 fixtures: zero collisions, zero violations,
  and at most 0.022059 glyph heights of perpendicular error. Ammonium N and H maintain a 6 px,
  one-stroke gap with zero perpendicular drift. Mono I, W, and digit widths match in both Qt views.
- Both pinned OFL licenses and 92 font assets verified their catalog hashes.
- Focused PyO3 schema checks passed 9/9, including exact documented `string`-`const` `oneOf`
  pairs and unchanged wire values. The full PyO3 suite passed 286 checks. The Qt allocator
  threshold checks passed 27/27 and the full Qt suite passed 450 checks.
- After `./build.sh`, CPython 3.12.16 validated the staged CLI, GUI launcher, extension, and
  receipt. The retained smoke set passed 9 CLI and 4 Qt/PyO3 end-to-end checks. 17
  `measure_stack` and 15 runtime-receipt tests also passed.
- The final gallery has 8 SVGs, 8 lossless WebPs, 597 decoded frames, and 42 proof PNGs. Both
  public consumers generated byte-identical SVGs and the same 11-frame, 600 ms WebP.

## Compatibility and maintenance notes

- The CLI consumes the Rust reaction facade rather than a separate chemistry implementation.
- The two-path whitespace registry exempts only the pinned OFL licenses from whitespace cleanup.
  This keeps both upstream files byte-for-byte identical and preserves their registered hashes.
- The RDKit CMake build includes `<vector>` directly for LLVM 23 compatibility.
- The optional template catalog remains an optional, Rust-owned capability and does not expand
  reaction authoring scope.

## Final integration disposition

The original integration used headless DOM checks. The current example publishes
`summary.json` after checking the SVGs, decoding the WebPs and verifying the proof
frames. The [measurement tools](../../../measure_stack/README.md) check the
rendered output directly. No browser or manual inspection is required.
