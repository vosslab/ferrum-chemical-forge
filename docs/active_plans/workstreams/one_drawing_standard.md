# One drawing standard workstreams

Execution record for the original plan in [bond-to-label-ratio.md](../bond-to-label-ratio.md).
Luna owned bounded document, gallery, and capture work. Sol owned geometry and cross-crate work.

## Milestone status

M1 through M6 passed final integration review (`integration_final`).

| Milestone | Owners and dependencies | Evidence and review |
| --- | --- | --- |
| M1 Charge signs | Sol. Independent of the unit work. | Charge placement and the near-diagonal regression passed review. |
| M2 Point units | Luna / Sol. Independent once the parser signature was fixed. | All six coordinate forms and all six width forms decoded identically within each group. New CDML writes bare points and a rewrite preserves untouched `cm` values. The pre-M3 gallery Python AST comparison also passed. |
| M3 Shared static standard | Luna / Sol. After M2. | Native corpus and hydrogen controls passed. Coverage includes repeated `coords` at the 18 pt cutoff on large pages, page growth, sugar and compact-group geometry, and exact inherited Qt widths. Direct and SDF-open glucose passed shared-scale stereo E2E. `spec_large` and `quality_large` passed. |
| M4 Reaction label size | Sol. After M3. | `spec_width_motion` and `quality_width_motion` passed. Rust and Python consumers use the shared frame label size. The automatic split timing gives short routed H bonds room for both attached strokes and the center gap. |
| M5 Reaction layouts | Sol. After M4. Kinases, isomerase, aldolase, GAPDH, mutase, and standalone studies had separate layout owners. | `spec_layout` and `quality_layout` passed. The authored-source audit passed. A 13-degree rotation of the `h2c` endpoint in `02_f6p.cdml` cleared the C1-H label, preserving chemistry and timing. |
| M6 Captures and documentation | Luna for galleries and captures, Sol for shared ratio checks. Final acceptance follows M1-M5. | Rerendered all ten glycolysis loops. `measure_stack.reaction_playback` verified 1,485 scheduled samples and 805 encoded frames, including 202 samples for the updated step 02. Static captures and the `visual_static`, `visual_loops`, `spec_clearance`, and `quality_clearance` reviews passed. |

M1-M4 went through `spec_static`, `spec_geometry`, and `spec_corrections`, followed by
`quality_static`, `quality_geometry`, and `quality_corrections`. The final `./check_rust.sh`,
`./build.sh`, `./all_test.sh`, and `git diff --check HEAD` all passed. The full suite passed
10,547 repository pytest tests, the CLI and Qt end-to-end checks, 293 PyO3 binding tests, and
450 Qt tests. Qt captures and checks ran offscreen.

## Decisions

| ID | Decision | Owners and verification |
| --- | --- | --- |
| D1 | Use `try_parse_length_pt` and preserve errors for non-finite lengths. | M2 parser and proof. |
| D2 | Preserve the established PyO3 exports and compatibility conversion functions. | M2 bindings and consumers. |
| D3 | Count 399 unique catalog SMILES, including ammonium, plus three added cases for nitro, phosphate, and ATP. Three single-atom controls leave 399 of 402 cases with a heavy-bond mean. | M3 corpus sweep. |
| D4 | Pool initial and explicit target structures for reaction label sizing. Exclude Haworth ring edges and convert an H-only pool to equivalent heavy-bond lengths. | M4 reaction preparation and M5 audit. |
| D5 | Prove decoded equality for six coordinate and six width forms. Preserve untouched authored values when writing CDML. | M2 unit proof. |
| D6 | Place generated terminal H at 0.75 of the heavy-atom bond length and retain the H-only fallback. | M3 hydrogen placement. The native controls confirm 18 pt terminal H alongside 24 pt heavy bonds. |
| D7 | Use shared page growth with session undo batching and landscape behavior; retain 18 pt generated coordinates on large pages. | M3 import and `coords` owners; repeated-coordinate large-page probes passed. |
| D8 | Keep authored user templates at their authored scale. | M3 Qt and catalog placement. |
| D9 | Keep ratio ranges in shared geometry, expose them through PyO3, and report authored endpoint drift as an audit error. | M3 geometry and M5/M6 audit. Both heavy-bond and H-bond ranges use the shared contract. |
| D10 | Lower HCl intensity from 1.0 to 0.8 for the HCl cleavage step, to make the split at 680 ms legible. Retain the energetic style, 750 ms commit, and 1,500 ms step duration. | M5 standalone reaction studies. The source comparison checks the full script and permits only the approved intensity change. |
| D11 | Keep independent CDML sources and atom namespaces for glycolysis steps 04 and 05. Preserve pose continuity within each clip and chemical identity across clips. | M5 layout. Step 04 keeps 23 of 26 centers fixed during ring opening and translates the product fragments during cleavage. Step 05 retains all 10 heavy-atom centers and two H centers across its target transition. |

## Verification evidence

- **Units.** The one-time unit proof reconfirmed 6 of 6 equivalent coordinate forms, 6 of 6
  equivalent width forms, a visible response to a different width, preserved authored `cm`
  coordinates, and bare generated coordinates. Its default Haworth comparison used the current
  binary on both sides.
- **Static geometry.** The one-time sweep rendered 402 of 402 molecules through the native CLI
  with zero import, render, or paint coverage failures. The 399 heavy-bond means were 24 pt.
  The promoted sweep also rendered 20 hydrogen controls with 65 visible 18 pt terminal H bonds.
  The separate six native probes confirmed the 24/18 pt targets. The 18 pt coordinate cutoff
  accounts for roundoff with a tolerance capped at 1e-6 pt. The exploratory test at page anchors
  of 1e11 pt exposed the precision limit of that tolerance.
- **Measurement and E2E.** The native and Qt `measure_stack` gates passed 14 fixtures each.
  `e2e_measure_haworth.py`, `e2e_sugar_projections.py`, `e2e_complex_depictions.py`, and
  `e2e_reaction_workflow.py` passed. `e2e_stereo_depiction.py` confirmed that the direct and
  SDF-open routes preserve glucose stereochemistry when `coords` regenerates the drawing
  at the shared 24 pt bond scale.
- **Authored reactions.** The one-time layout audit against `df3c2fe4cb31f9ad670181aa9b303c6f58bd5b66`
  found zero preservation failures and zero ratio outliers in 32 CDML assets across 24 pools
  including the methanol consumer. The baseline had 59 distinct outlier bonds in 19 files.
  The 264 eligible heavy-bond occurrences now span 1.8261-2.3774 and the 80 H-bond occurrences
  span 1.2301-1.7901. The proof preserves chemistry and checks 27 exempt Haworth edges.
  Native inspection found zero chemistry or stereo differences at 92 comparable endpoints.
  The current CLI prepares all 23 scripts. The final isomerase adjustment changed only the
  coordinates of the `h2c` endpoint in `02_f6p.cdml`, rotating it about C1 by 13 degrees.
  The baseline enolase and pyruvate kinase scripts fail the CLI's fixed-hydrogen-side check
  and are covered by the authored-source comparison.
- **Static captures.** The biochemistry, steroid, Haworth, and Qt capture scripts passed.
  The biochemistry and steroid plates use a median ratio of 2.0. The Haworth capture verified
  336 drawings and the Qt tour produced 14 WebPs. `visual_static` independently reviewed
  the decoded static images.
- **Reaction captures.** All 13 `reaction_gallery` standalone clips passed with 1,368 decoded
  frames and 77 landmarks. The accent loop has 64 frames. Supplementary strict measurements
  verified 1,186 encoded-frame reports across 12 of those clips plus the 37-frame inline SMILES clip.
  Two disjoint sets of verified measurements covered all 219 encoded frames of the standalone
  glycolysis clip. Both checks found zero violations.
- **Glycolysis pathway.** `capture_glycolysis_gallery.py` runs `reaction_audit` and
  `measure_stack.reaction_playback` across the ten clips. The input receipt counts 211 heavy bonds,
  37 covalent H bonds, and 27 exempt Haworth edges. The full playback checks covered 1,485 scheduled
  samples and 805 encoded frames with zero violations. All 202 samples for the corrected isomerase
  were rechecked separately. The other nine receipts matched across two full captures.
- **Routed stretch.** The automatic stretch before a split changed the rendered frames at
  seven timestamps in the standalone glycolysis animation and six timestamps in the pathway's
  step 02 isomerase loop.

The one-time sweep and constant search were removed at closeout. The evidence above records
their results.

## Follow-up verification

| Workstream | Scope | Verification and review |
| --- | --- | --- |
| `letter_new`, `letter_coverage` | Use US Letter portrait for new blank Ferrum Qt documents. Resolve paper settings on existing CDML as before, with A4 portrait as the built-in fallback. | `letter_spec`, `letter_quality`, `letter_retest_spec`, and `letter_retest_quality` passed. Qt startup and **File > New** created clean 612 by 792 pt Letter portrait documents with zero history. Offscreen Save As, close, reopen, and Document Properties succeeded. Explicit Legal landscape and missing-paper A4 controls passed. Inherited A5 landscape remained intact. |
| `global_examples` | Share the authored CDML pose checks between `reaction_audit` and `reaction_gallery`. Check all standalone studies before writing any gallery images. | Automatic Rust preflight checked all 13 standalone clips (1,368 decoded frames). `reaction_audit` passed on all ten glycolysis scripts. Mutated heavy-bond and H-bond cases, including a mapped target, were rejected before image creation. The separate methanol API consumer passed. |

`./build.sh` and `./check_rust.sh` passed. `./all_test.sh` exited 0 with 10,550 repository tests, all CLI and Qt E2E checks, 298 PyO3 tests, and 454 Qt tests. `letter_integration` approved after the full gate passed. The related changelog entry is in place.

## Static-standard audit follow-up (2026-12-28)

The static audit checks ordinary drawings against the 2:1 bond-to-label
standard. Special projections and explicit overrides retain their authored
proportions.

| Work item | Evidence | Status |
| --- | --- | --- |
| `matched_views` | Pytest measured a median bond-to-label ratio of 2.0 in each of PIP2, DAG, and IP3. E2E checks verified rendering and stereochemistry. The generator uses the shared default and honors an explicit source placement length. | Passed. |
| `static_atp` | Neutral ATP coordinates changed to give a 24-pt heavy-bond median. The 33 measured distances ranged from 20.91 to 25.74 pt. Bond records, bond types, and stereochemistry were preserved. Native stereo E2E and hydrogen-placement checks passed. | Passed. |
| `native_bond_snap` | Six targeted tests verified the optional 24-pt hex grid anchored at the fixed endpoint and the priority of explicit angles and fixed distances. | Passed. |
| `qt_inherited_ratio` | Atom Properties displays inherited size and color from the effective drawing standard and gives priority to an atom's explicit size or color. All 458 Qt tests passed on the dev build. | Passed. |
| `compact_label_ratio` | A short drag passed attachment preparation, commit, and redraw with a 20-pt compact-group label and a 3-pt stroke. | Passed. |
| `materialized_scale` | Newly materialized H uses 75 percent of the retained drawing bond scale. A 48-pt ethane drawing with 24-pt labels produced six 36-pt H bonds. The 24-pt standard yields 18-pt H bonds when no usable scale can be retained. | Passed. |
| `ratio_sweep` | The native CLI rendered all 402 cases with 8,108 atoms and 8,215 bonds. Each of the 399 bonded cases had a 24 pt heavy-bond mean. The other three were single atoms. All 23 H controls passed with 71 terminal H bonds at 18 pt. | Passed. |
| Repository gates | The build and `./check_rust.sh` passed. Strict Rust and Qt measurements each passed all 14 fixtures. All 71 `measure_stack` tests and 10,553 hygiene tests passed. The aggregate `./all_test.sh` stopped during compact-group recovery after the selection missed the old endpoint. After the fixture used two shared vertical hex steps, the original E2E passed. The remaining manifest and keyboard cases, 298 PyO3 tests, and 458 Qt tests passed in split runs. | Passed across split runs. |

- The two heavy bonds shorter than 18 pt were a C-C and a C-O bond, both 17.797 pt, in
  crowded chondroitin 4'-sulfate (CID 70678540). The native projected shape was retained.
- Three SVG comparisons matched the explicit 12 pt label setting and differed from 13 pt.
  Six additional ethane, hydrogen peroxide, and methane renders confirmed that new H bonds were
  18 pt at 24 pt scale and 36 pt at 48 pt scale, including a control with a pre-existing C-H bond.
- `spec_static_native`, `static_examples_spec`, `quality_native_static`, and
  `static_examples_quality` accepted the changes. `static_ratio_integration` approved them
  contingent on the remaining gates; those gates passed across split runs as recorded above.

## Plan archive

The remaining action is the human-owned archive move. Repository instructions reserve staging for
humans, and `.git` is read-only in this session.

```bash
git mv docs/active_plans/active/one_drawing_standard.md docs/archive/one_drawing_standard.md
```
