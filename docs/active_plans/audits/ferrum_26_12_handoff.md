# Ferrum 26.12 handoff execution

Track progress in the [Ferrum 26.12 handoff checklist](ferrum_26_12_handoff_checklist.md).
This handoff holds the reproduction steps, evidence and execution ledger.

## Bond anticipation and release

See the [animation checks](ferrum_26_12_handoff_checklist.md#bond-anticipation-and-release).
The intended motion resembles a standing jump. A jumper crouches before pushing off.
Keep the scaffold still, draw the leaving group inward along the intact bond, pause
briefly at maximum compression, then pop the group outward as the stroke splits.
Let it follow through along its path and settle once. A small turn can help the
departing group follow an arc. Keep the rest of the molecule steady.

In the [enolase example](../../../examples/reactions/enolase.json), watch C2-H and
C3-O together. Keep the O-H pair together during the wind-up. The C2-C3 bond gains
its second stroke in place. This is a visual cue for a net reaction. The compression
does not describe a physical intermediate or the energy released.

### Wedge during compression

Biochemistry 05B slide 28 uses the shared choreography. Both breaking bonds
shorten by 25 percent and the carbon skeleton stays fixed. The original
renderer dropped the C2-H hashes when C2-C3 began changing order.

With Ferrum on PATH, run from the slide repository root. Compare the C2-H
stroke with its break progress and the tetrahedral assignment at C2.

```bash
reaction=biochem/LECT05/chemistry/enolase.json
out=$(mktemp -d _temp/enolase-stereo.XXXXXX)
for ms in 2360 2380 2840 3060 3100 3160; do
  ferrum reaction inspect "$reaction" --at-ms "$ms" --json > "$out/$ms.json"
  ferrum reaction render "$reaction" --at-ms "$ms" -o "$out/$ms.svg"
done
```

Before the fix the 2380, 2840 and 3060 ms samples showed one plain line
despite zero C2-H break progress. The [projection rule](../../REACTION_API.md#stereochemistry)
now distinguishes an adjacent order change from a split attachment. The
reported drawing retained its hashes at all four intact samples, including
2360 ms. A temporary opposite-parity drawing retained its solid wedge.
Both showed two plain terminal strokes at 3100 ms (35.2% split) and no
C2-H bond at 3160 ms.

### Animation reference for Ferrum

Compare the [pitcher's wind-up](https://en.wikipedia.org/wiki/Twelve_basic_principles_of_animation#Anticipation)
with the [bouncing balls](https://en.wikipedia.org/wiki/Twelve_basic_principles_of_animation#Squash_and_stretch).
The pitcher shows when to move in the opposite direction. The balls show how spacing
changes the sense of speed. In enolase, move H and OH toward their carbons together.
Keep atom labels and the O-H group rigid. Let the changing C-H and C-O distances
carry the squash and stretch.

John Lasseter's [1987 SIGGRAPH paper on traditional animation in 3D](https://www.cs.utexas.edu/~fussell/courses/cs384g-fall2013/projects/animator/lasseter.pdf#page=4)
illustrates how to make a quick action easy to follow. Start with anticipation and
staging on PDF page 4 (sections 2.3 and 2.4). For the bond, show the compressed pose
clearly before the stroke opens. Pages 5-7 cover follow-through, key poses, spacing
and arcs. Space the positions farther apart during release and closer as water settles.

### Check the compressed pose and release

Run from the Ferrum root. Compare the distance between the centers of `carbon_3` and
`hydroxyl_oxygen`, then track `carboxyl_carbon` as a reference on the scaffold.

```bash
for ms in 2640 2960 3012 3105 3183 3200 3240 3260 3320; do
  build/bin/ferrum reaction inspect examples/reactions/enolase.json --at-ms "$ms" --json
done
for ms in 0 451 563 657 750 1500; do
  build/bin/ferrum reaction inspect examples/reactions/hcl_cleavage.json --at-ms "$ms" --json
done
```

Original 26.12.0 measurements on 2026-12-27, in canvas pixels, illustrate the problem.

| Time (ms) | C3-O distance | Scaffold displacement from start |
| --- | ---: | ---: |
| 2640 | 117.3 | 0.0 |
| 2960 | 122.7 | 2.6 |
| 3260 (commit) | 127.4 | 5.2 |
| 3280 | 128.3 | 5.7 |
| 3420 | 117.9 | 1.5 |

The original motion pushed both ends outward before the break. The revised
[fragment poses](../../../packages/ferrum-rust/crates/api/src/reaction/effects.rs)
share [timing](../../../packages/ferrum-rust/crates/api/src/reaction/choreography.rs)
with the visible stroke. A slide trial used a 340 ms compression and 80 ms hold.
Ferrum scales the phases to the authored commit. No enolase offsets are required.

| Time (ms) | C3-O (px) | C2-H (px) | Breaking strokes |
| --- | ---: | ---: | --- |
| 2640 | 117.3 | 118.5 | Intact |
| 3012 and 3105 | 93.8 | 94.8 | Intact, compressed |
| 3183 | 104.1 | 105.5 | Last intact pose |
| 3200 | 108.0 | 109.6 | Splitting |
| 3240 | 117.4 | 119.5 | Almost gone |
| 3260 | 121.7 | 124.1 | Absent at commit |
| 3320 | 128.5 | 131.8 | Released |

The carboxyl carbon stayed fixed at (446, 320). The horizontal H-Cl example
compressed from 160 to 120 px and held from 451 through 563 ms. Its stroke
was still intact at 657 ms, disappeared at 750 ms and the ions finished
340 px apart. The same code handles both orientations.

The two [kinase loops](../../galleries/GLYCOLYSIS_GALLERY.md#1-hexokinase) use the
same timing with different product positions. The terminal P-O bond
measured 110 px at 1200 ms and 82.5 px from 1920 through 2100 ms. The
bridging oxygen stayed fixed. The red highlight follows the hydrogen
through the charge change at 2400 ms. Both Haworth rings stay intact.

## BIOL 301 acceptance recheck

The local rebuild after the CLI help correction uses payload `c53cd977d38f`
and adapter `ea0cec5a306c`. It passed the 14 strict alignment fixtures in
both Rust and Qt. The three [cookbook](../../REACTION_COOKBOOK.md) examples
for HCl cleavage, a curved path and mapped H motion passed 152 frame checks.

The [internal hydrogen recheck](#internal-hydrogen-recheck) and
[ring crossing recheck](#ring-crossing-recheck) used CLI payload `43521feb5940`.
The [editable sugar export fix](#editable-sugar-exports) used `56a6f1b2dbb6`,
the [independent slide checks](#independent-slide-checks) used `416fbee48903`,
the [first repair](#repaired-build) used `4829548c4890` and the original
report used `71be019b4529`. These builds all print `26.12.0`.

To recheck the local installation, run these from the Ferrum root. The
commands verify the selected binary and use the same public workflows
as the aggregate test runner.

```bash
source source_me.sh
python3 packages/ferrum-rust/local_runtime_receipt.py validate --runtime-root build/runtime/python
shasum -a 256 build/bin/ferrum.program build/runtime/python/.dylibs/libferrum_chem.dylib
python3 tests/e2e/e2e_lipid_strokes.py --ferrum build/bin/ferrum
python3 tests/e2e/e2e_complex_depictions.py --ferrum build/bin/ferrum
python3 tests/e2e/e2e_phosphoinositide.py --ferrum build/bin/ferrum
python3 tests/e2e/e2e_measure_haworth.py --ferrum build/bin/ferrum
```

### Earlier failures

The original December 26 run passed seven CLI suites and six reference and
binding cases. The independent check of rendered ink and exported molecules
found these failures in that earlier build.

- **H02, mixed stereo export.** The [three eicosanoids](../../../packages/ferrum-rust/crates/api/python/tests/test_eicosanoid_stereo_binding.py)
  retained E at bond 6 in CDML but lost it in SMILES, including after
  `coords`. Thromboxane A2 and prostacyclin retained their other Z bond.
- **H04, layout stereo.** POPC center 19 and thromboxane A2 and prostacyclin
  center 5 kept a hash when their neighbors reversed order on the page.
  Their recorded parity stayed unchanged.
- **H04, page fit.** Direct conversion placed 21 of 52 POPC atom centers and
  atom 0 of prostacyclin outside the SVG. POPC atoms 49-51 still extended
  past the right edge after `coords`.
- **H15, coverage.** Counting bonds missed a clipped, trans-looking POPC
  and incorrect substituent sides in rifampicin.
- **PIP2 cleavage.** The old input reversed PIP2 centers 30-33 relative to
  [PubChem CID 5497157](https://pubchem.ncbi.nlm.nih.gov/compound/5497157).
  The neutral parent gave `CNWINRVXAYPOMW-HCEOJQSMSA-N`. Transferring
  its wedges inverted IP3 centers 1-4.
- **Source build.** One work-in-progress build lacked `Layout.wedges`
  in an API test and failed aldoheptose and deoxy-tail tests. Another
  stopped at `crates/domain/src/sugar_projection/code.rs:109` with E0369.

ATP highlights, the original 96 short codes, the 20 graph and catalog
Haworth checks, glucose chairs, Fischer series and glycogen branch passed
that run.

### Reproduce the drawing failures

Use the POPC, rifampicin and eicosanoid constants linked above, one SMILES per input file.
Run from the Ferrum root with a fresh output directory for each molecule.

```bash
f=build/bin/ferrum
w=$(mktemp -d)
"$f" convert input.smi --to cdml -o "$w/direct.cdml"
"$f" coords "$w/direct.cdml" -o "$w/fitted.cdml"
for form in direct fitted; do
  "$f" render "$w/$form.cdml" --skeletal -o "$w/$form.svg"
  "$f" convert "$w/$form.cdml" --to smiles -o -
done
```

Indices are zero-based in these fixtures. For each CDML `doubleBond`, read its two
named ligand points. Take their signed distances from the same directed double-bond
axis. Equal signs mean the same side (Z) and opposite signs mean opposite sides (E).
Check the SVG lanes against those coordinates. The original fitted POPC gave -25.39
and +25.39 drawing units even though the record said Z. These are the old results.

| Input | Bond index | Expected | Direct drawing | After coords |
| --- | ---: | --- | --- | --- |
| POPC | 42 | Z | Z, clipped | E, tail clipped |
| Thromboxane A2 | 16 | Z | Z | E |
| Rifampicin | 2 | E | Z | Z |
| Rifampicin | 25 | E | E | Z |

## Scope and source

This execution ledger turns the evidence in the slide-builder
`ferrum_26_12_handoff.md` into Ferrum-owned work. The slide repository remains
an external reproducibility source. Ferrum keeps its own fixtures, tests, API
contracts, and evidence so its behavior does not depend on lecture files.

The outcome is chemically distinct, readable static and projected molecular
drawings. Every accepted route preserves configuration through import,
conversion, document preparation, layout, and rendering. Carbon skeletons
retain their bonds. Atom and bond highlighting works on ordinary CDML.

## Reproduction baseline

The December 26 slide-builder update describes the earlier installation.
The table records those historical failures. For a new run, retain the
`cargo_source_sha256`, CLI and CLI payload hashes from
`build/current/runtime/python/ferrum-local-runtime-receipt.json`.
The [projection commands](../../USAGE.md#carbohydrate-projections) reproduce the
current `haworth`, `haworth --cdml`, `fischer` and `chair` workflows.

| Case | Observed result | Required result |
| --- | --- | --- |
| Alpha and beta D-glucose through `convert`, `coords`, and SDF `open` | Each pair renders to an identical SVG. SDF retains parity semantic records but emits no directed depiction. | The five configured centers remain. C1 is the only inverted glucose center, and visible wedge or hash bonds distinguish the anomers. |
| R and S `C[C@H](O)F` | The pair renders identically. | The configured center and visible depiction distinguish the pair. |
| Aromatic ibuprofen and ATP native insertion | Configuration is absent after native aromatic normalization. | Aromaticity normalization retains tetrahedral, double-bond, and directed-bond facts. |
| `coords` on glucose | Bonds are approximately 1.5 drawing units and the depiction clips at the page edge. | Typical bonds are approximately 40 drawing units and the complete labeled molecule is on page. |
| Catalog alpha and beta D-glucopyranose | C3-OH is on the wrong side. Alpha C1-OH crosses a ring edge. | Haworth substituents follow C2 down, C3 up, C4 down, C5-CH2OH up, with C1-OH down for alpha and up for beta. |
| `show="no"` on ethanol carbons | Both C-C and C-O bonds disappear. | Carbon text is suppressed while all bonds and stereobonds remain connected at carbon vertices. |
| Static CDML ATP | The ordinary renderer has no atom or bond highlight surface. | Typed highlights render below molecular ink without changing stereo, labels, or clipped terminals. |

The baseline also found an incorrect beta-D-fructofuranose record and two
swapped L-ketohexose names. Those data corrections are independent of layout
or rendering work.

## December 27 recheck

Ferrum now gives RDKit the complete stereo graph for 2D layout. It orders a
working copy, then returns positions in the caller's atom order. The
[complex molecule checks](../../../tests/e2e/e2e_complex_depictions.py)
include reordered rifampicin and alpha-amanitin. A standard InChI of
alpha-amanitin exposed a separate layout call on import and different
aromatic ranks on regeneration. The original drawings had ten and five
crossings respectively. Both now draw without crossings.

The CLI payload was `416fbee48903384c69b79e1ac0b900d83a1cdbddc4030995f7937a03cfecb054`.
The local ABI 7 adapter was `6e91c66cdf8738eb7b8867eb026c50b4e4cf3135797fe2856cc69be5d896ea9d`.
Both values are SHA-256 digests.

- All 24 lecture molecules passed direct conversion and coordinate regeneration.
  Independent RDKit reads recovered the same isomeric graph from each of
  the 96 SMILES and 96 V2000 exports across both CLI export routes. The
  [drawing checks](../../../tests/e2e/stereo_geometry.py) rejected all 20
  deliberately altered SVGs with their CDML unchanged.
- The 48 drawings and three newly mapped PIP2, DAG and IP3 views passed all
  550 labeled bond ends at eight samples per point. The median gap was 13.85%
  of core height. The largest perpendicular error was 2.69%. The
  [measurement guide](../../GLYPH_BOND_MEASUREMENT.md#regression-checks-for-default-drawings)
  explains how Ferrum measures short hatch marks and thin bonds.
- The [Haworth gallery](../../galleries/HAWORTH_GALLERY.md) passed all 336 drawings,
  3,912 visible bonds and 2,488 labeled ends. The 20 additional graph and
  catalog projections passed 391 visible bonds and 249 labeled ends.
  The largest perpendicular error was 3.03% of core height overall and
  1.85% in the four [L-glycero-L-allo](../../galleries/HAWORTH_GALLERY.md#d-glycero-d-allo-heptopyranose)
  and [D-glycero-L-manno](../../galleries/HAWORTH_GALLERY.md#d-glycero-l-manno-heptopyranose)
  pyranoses. Both anomers kept aligned corners. Interior capitals measured
  25 or 26 pixels against the 34-pixel ring oxygen.
- The Rust API produced 1,774 direct and regenerated drawings from up to
  128 distinct SMILES for each of seven molecules. All 256 rifampicin drawings kept
  the source configuration and had no crossings. Their bond lengths ranged
  from 0.957 to 1.159 times the drawing median. All 256 alpha-amanitin
  drawings were also free of crossings. All 27,534 labeled ends passed
  without ink overlap. Eighteen morphine drawings had a bridge crossing.

The broader Rust API trial combined 401 distinct catalog CIDs with 640 random
[PubChem](https://pubchem.ncbi.nlm.nih.gov/) CIDs. Python's random seed
2612 selected 160 from 1 through 100,000 and 480 from 100,001 through
100,000,000. For each source, the trial also reversed atom order and used
noncanonical SMILES, skipping duplicate strings. All 4,148 direct and
regenerated drawings passed independent SMILES and V2000 readback, stereo
geometry, page fit and skeletal SVG checks. At eight samples per point,
all 46,896 labeled bond ends passed the gap and centering checks without
ink overlap. The largest perpendicular error was 2.88% of core height.
Another 118 drawings of small molecules, radicals and salts passed all
172 labeled ends.

The local CLI independently rendered 2,082 direct and regenerated drawings.
All passed the label and viewport checks. The 1,041 distinct sources included
399 Ferrum catalog entries, CIDs 180 and 5282847 from the biology catalog
and the same 640 random inputs. These were one-time trials. The permanent
tests run offline.

In CID 44536 a plus could drift away from the nitrogen. In CID 11827789
a phosphate minus sat close to a bond. Trying the usual superscript
positions first kept each charge with its atom. The
[angled bond test](../../../packages/ferrum-rust/crates/render/src/tests/atom_label_attachment_corridors.rs)
covers both approaches to oxygen. All 476 drawings from 120 charged inputs
and 1,440 rotations of 20 small charged structures rendered successfully.

On `416fbee48903`, 42 drawings of 11 CIDs
retained crossings at ring systems. CID 75104672 showed a crossing only
with the reversed traversal. In CID 85154828 the butyl bond from a bridging
nitrogen crosses the ring. Rotating the tail alone did not clear it. The
other affected CIDs were 30551, 36016, 52511, 64365, 4900903, 6706960,
7288944, 85236912 and 87771229.

The [frame audit](../../../measure_stack/README.md) passed 1,075 samples
across 13 reactions. Four moving methanol frames exposed a measurement
error. A two-pixel bond was counted as 1.5 pixels, making a three-pixel
gap appear too large. The corrected measurement passed the original
limits, including the negative control with a one-pixel bond. All 1,512
playback samples matched their display intervals across 1,038 decoded
frames in 12 WebP animations.

The rebuild passed 1,473 Rust tests and all ten opt-in tests, 10,408
repository checks, 293 binding tests, 442 Qt tests and the CLI and Qt
workflows. The measurement suite passed 64 tests, seven instrument
controls and all 14 fixtures in both the Rust and Qt captures.

### Independent slide checks

On the same December 27 build, all 84 drawings of 21 test structures passed
with two atom orders, both directly and after `coords`. A fresh PubChem sample
covered 128 CIDs and 22 alternate atom orders. All 300 drawings passed the
page, crossing and stereo checks. RDKit recovered the input configuration
from both SMILES and V2000 exports. Python seed 3012712 selected 64 CIDs
from 1 through 100,000, then 64 from 100,001 through 100,000,000.

Use the [gallery code, ring and anomer](../../galleries/HAWORTH_GALLERY.md#allo-2-heptulopyranose)
to reproduce a Haworth drawing. The six course projections and all four
allo-2-heptulopyranoses passed the substituent and bond clearance checks.
For the lower left panel, run

```bash
build/bin/ferrum haworth --sugar-code MKLLLLM --ring pyranose --anomer alpha -o alpha.svg
```

On `416fbee48903`, a separate export check found
that `haworth --cdml` followed by `convert --to smiles` left the centers
unassigned for all six course projections. For `ARLRDM` pyranose, both
anomers gave `OCC1OC(O)C(O)C(O)C1O`. V2000 also left all five centers
unassigned. Ordinary isomeric SMILES conversion preserved them.

### Editable sugar exports

The old projection writers retained positions and drawing styles but omitted
the tetrahedral records. RDKit found zero assigned centers in all 336 gallery
structures exported to SMILES and V2000. Catalog glucose had the same defect.

The [shared writer](../../../packages/ferrum-rust/crates/document/src/chemistry/sugar_projection_cdml.rs)
now saves the configured graph's tetrahedral centers. Ring perspective remains
a drawing choice. The four catalog recipes kept their coordinates, label
settings and directed bond styles. Regenerate older CDML without
`stereoSemantics` from its original code, ring and anomer or isomeric SMILES.

The [Haworth check](../../../tests/e2e/e2e_measure_haworth.py) compares SMILES
and V2000 readback with configured reference glucose for both ring forms and
both anomers, through the catalog and the sugar-code command. It rejected
all four original catalog documents. To try one of the original failures, run

```bash
build/bin/ferrum haworth --sugar-code ARLRDM --ring pyranose --anomer beta --cdml -o beta.cdml
build/bin/ferrum convert beta.cdml --to smiles -o -
```

With CLI payload `56a6f1b2dbb6` and ABI 7 adapter `d63b76c67b6c`, a one-time
RDKit comparison covered 336 gallery projections, 16 configured SMILES inputs,
four catalog drawings and a Rust client's five Fischer projections and two
glucose chairs. All 1,089 SMILES, V2000 and V3000 exports matched the
corresponding isomeric references.

Each format retained all 1,712 configured centers in the gallery. Inverting
only the anomeric carbon reproduced the other anomer in all 168 pairs.
Compare by connectivity because canonical SMILES can traverse L-xylose
and L-arabinose in different orders between anomers.

On `c2141f7672c0`, `coords` flipped a beta-D-xylopyranose ring while keeping
the old front edge. New drawings [name their projection](../../CDML_FORMAT_SPEC.md#molecule-attributes).
Rust and Python clients confirmed that generic layout and Clean Geometry
declined eight Haworth, Fischer and chair drawings. All eight accepted
explicit translations, reopened at the mapped positions and retained their
configuration in all three exports. The Python client also checked the four
catalog drawings. A mixed document produced no partial output.

## Internal hydrogen labels can hide bonds

The December 27 BIOL 301 rebuild used payload `56a6f1b2dbb6`. All seven
configured single rings and seven linked sugars recovered their input
stereochemistry from editable CDML through both SMILES and V2000 exports.
The linked cases included maltose, lactose, sucrose, maltotriose, two
branched glucans and cellotetraose with a specified beta reducing end.

On `56a6f1b2dbb6` a separate ordinary CDML render lost the central nitrogen
and both bonds in this dimethylamine example. Save the XML as `nh.cdml`.

```xml
<cdml xmlns="urn:ferrum:cdml"><molecule id="m">
<atom id="a" name="C" show="yes"><point x="80" y="100" z="0"/></atom>
<atom id="b" name="N" show="yes" hydrogens="on" explicit_hydrogens="1"><point x="120" y="100" z="0"/></atom>
<atom id="c" name="C" show="yes"><point x="160" y="100" z="0"/></atom>
<bond id="ab" start="a" end="b" type="n1"/>
<bond id="bc" start="b" end="c" type="n1"/>
</molecule></cdml>
```

```bash
build/bin/ferrum validate nh.cdml
build/bin/ferrum render nh.cdml --to svg -o nh.svg
build/bin/ferrum render nh.cdml --skeletal --to svg -o nh-skeletal.svg
```

Validation reported zero diagnostics. The original SVG contained only
the terminal carbon labels. Expected ink includes the central NH and both
C-N bonds. Check atom visibility and incident strokes independently.
A successful process exit and a nonempty image both miss this failure.

The course saw missing bonds at internal NH sites in arginine, guanine,
N2-methylguanine, uracil, X-gal, alpha-amanitin, an Ala-Ser-Val peptide
and the Gly76-Lys48 model in both normal and skeletal views. A newly
added A-G-C strand reproduced it at guanine. Representing those H atoms
as bonded neighbors retained connectivity. RDKit recovered the same
isomeric graph. The slide helper also checks ordinary renders for
unpainted bonds.

### Internal hydrogen recheck

The SHA-256 digests for the recheck are
`43521feb594078e853203052bd5147f49cb82ebcc4f452d1638bb5747e1e6e1b` for the CLI
and `117e1bc46895306132248b6bea76e585b1d9c641bf2f9e97c8d176b276cf7848` for
the native chemistry adapter.

Ferrum now keeps N on the bond axis and centers full-size H above or below
it when both baseline positions are blocked. The example above keeps both
C-N strokes in each view. Attached H can stay in the CDML label. The
[reaction test](../../../packages/ferrum-rust/crates/render/src/reaction_scene/tests/hydrogen.rs)
checks the same placement across cleavage and a change in the H count.

- Eight small NH, CH and CH2 structures at five-degree intervals produced
  576 graphs and 1,152 ordinary and skeletal drawings. All 3,888 labeled
  bond ends passed. SMILES and V2000 readback preserved all eight identities.
- Guanine, uracil, Ala-Ser-Val and alpha-amanitin passed another 275
  labeled ends in both views, including 56 at internal NH groups.
- The CLI published all nine combinations of SVG, PDF and PNG with
  ordinary, skeletal and highlighted output. Moving an O to one point
  from N made the bond impossible to draw. All nine attempts then failed
  without an output file. The [recovery steps](../../TROUBLESHOOTING.md#a-partial-render-blocks-publication)
  identify the omitted bond in an editable working copy.

### Ring crossing recheck

RDKit now receives a layout copy with consistent bond order and the same
tetrahedral assignments. All 2,030 direct and regenerated drawings across
eight challenging structures passed chemical readback, visible stereo and
page checks. None had crossings. This includes 256 morphine drawings and
256 of CID 75104672. All 32,910 labeled ends passed.

The [broader trial](#december-27-recheck) again passed 4,148 drawings of
1,041 CIDs and all 46,896 labeled ends. The largest perpendicular error
was 2.95% of core height. Of these drawings, 40 still had geometric
crossings in 10 ring systems. At all 52 intersections the final SVG left
visible space between the unrelated strokes in both skeletal and ordinary
views. The ring graph stays intact.
The [crossing rule](../../GLYPH_BOND_MEASUREMENT.md#stereochemistry-in-the-published-svg)
needs enough room on a single bond to preserve both tips.

An additional pass kept the ordinary carbon labels visible for each
original SMILES input and its regenerated layout. All 2,082 drawings
passed, including all 102,092 labeled ends. The median gap was 13.56%
of core height. The largest perpendicular error was 3.12%. No bond
ink touched a label in either view.

## Repaired build

The December 26 payload `4829548c4890` passed direct and regenerated
drawings of 24 BIOL 301 molecules. The comparison covered every entry with
a directional SMILES bond plus the configured complex molecules and cleavage
participants. All ten Ferrum reference inputs matched the lecture SMILES.
Each of the 48 drawings went through `convert` and `document export`.
The latter selected the molecule by its durable ID. RDKit independently
read all 96 SMILES and 96 V2000 exports and recovered the original isomeric
graphs. The [CLI checks](../../../tests/e2e/checks.tsv) use Ferrum fixtures
and standard InChI so they run without the slide repository.

### Drawn configuration

The signed distances below are observations in scene points. A global turn or
reflection may change both signs. The [geometry checks](../../../tests/e2e/stereo_geometry.py)
require the correct relative sides and independently sample the ink of both
ligand bonds against the two visible lanes.

| Molecule | Bond | Expected | Direct offsets | Regenerated offsets |
| --- | ---: | --- | ---: | ---: |
| POPC | 42 | Z | +12.93, +12.93 | -29.36, -29.36 |
| Thromboxane A2 | 16 | Z | -34.58, -34.58 | -34.58, -34.58 |
| Prostacyclin | 14 | Z | +24.20, +25.90 | +24.20, +25.90 |
| Rifampicin | 2 | E | -29.78, +9.02 | -23.05, +18.85 |
| Rifampicin | 4 | Z | -31.33, -3.71 | -38.39, -10.34 |
| Rifampicin | 25 | E | -28.77, +11.74 | -19.34, +9.53 |
| Rifampicin | 49 | E | +33.67, -33.63 | +33.38, -33.43 |

[POPC](../../../tests/e2e/e2e_lipid_strokes.py) retained all 52 atoms, 51 bonds
and both tails inside each viewport. The mark at glycerol center 19 changed
from a hash to a wedge as the arrangement reversed. The [complex cases](../../../tests/e2e/e2e_complex_depictions.py)
cover the same change at center 5 of thromboxane and prostacyclin. The
opposite face of the directed ligand determines the sign of the tetrahedral
center. An implicit H or lone pair projects at the center. This preserves
the bridge assignments at thromboxane centers 10 and 12 and the wedge at
rifampicin center 28.

The independent run rejected 20 altered SVGs with the original CDML intact.
Changes included reflecting a ligand, hiding a lane, collapsing the two
lanes, clipping or deleting a tail, and reversing a wedge. The only crossing
in the 48 reference drawings was the N-containing bridge over the aromatic
bridge in both morphine layouts (bond pair 19 and 20).

### Label measurements

The independent comparison covered 48 lecture drawings and three matched
views. It sampled isolated SVG layers at 8x using the [measurement stack](../../../measure_stack/measure.py)
ink convention. It measured each core letter from its visible outline and
used the opposite atom's position for the direction to a skeletal vertex.
This supplements the two pixel-only Rust and Qt fixture runs.

| Labeled ends | Count | Median directed gap | Largest centering error |
| --- | ---: | ---: | ---: |
| Single | 334 | 13.68% | 2.49% |
| Double | 134 | 14.40% | 0.87% |
| Hash | 46 | 13.67% | 0.84% |
| Solid wedge | 36 | 13.66% | 0.58% |

Percentages use measured core height. All 550 endpoints passed the general
gap and centerline limits. The median gap was 13.79%. No sampled bond
overlapped a label. The [permanent checks](../../../tests/e2e/stereo_geometry.py)
also compare complete labels, including H and charges, with all bond ink.

### Matched coordinates

The [cleavage check](../../../tests/e2e/e2e_phosphoinositide.py) renders all
three structures directly, after `coords`, and after matched placement.
All 46 DAG and 24 IP3 positions match their parent atoms. The shared cleavage
oxygen has charge zero in PIP2 and DAG and -1 in IP3. Both lipid drawings
retain four Z bonds. The [example](../../../examples/structures/phosphoinositide/README.md)
uses the document API to refresh directed stereo on the final coordinates.
A separate Rust consumer compiled the documented example against the public
crate. It applied one translated placement to each document and recovered
all 139 requested positions at revision one.

The independent check of each matched SMILES and V2000 export compared the
depicted charge first, then the full InChIKey. Only PIP2 required protonating
the five anionic oxygens for comparison with the neutral PubChem reference.

| Structure | Charge drawn | Reference | Compared InChIKey |
| --- | ---: | --- | --- |
| PIP2 | -5 | [5497157](https://pubchem.ncbi.nlm.nih.gov/compound/5497157) | `CNWINRVXAYPOMW-FCNJXWMTSA-N` |
| DAG | 0 | [6438587](https://pubchem.ncbi.nlm.nih.gov/compound/6438587) | `NSXLMTYRMFVYNT-IUJDHQGTSA-N` |
| IP3 | -6 | [21761708](https://pubchem.ncbi.nlm.nih.gov/compound/21761708) | `MMWCIQZXVOZEGG-XJTPDSDZSA-H` |

### Projection recheck

All 25 projection tests passed with the installed adapter, including C5,
deoxy ring sites and rejection of sites beyond closure. The [reference tests](../../../tests/test_biomolecule_reference_data.py)
also check the names of both heptose series and 3-ketoses.

```bash
export FERRUM_SUGAR_PROJECTION_ADAPTER="$(realpath build/runtime/python/.dylibs/libferrum_chem.dylib)"
(cd packages/ferrum-rust && cargo test --locked -p ferrum-domain -p ferrum-api \
  --lib sugar_projection -- --include-ignored)
```

### Integration results

The December 26 rebuild passed `./check_rust.sh` with 1,461 tests. Separate
native adapter, font, raster and projection runs covered all eight opt-in
tests. The installed `./all_test.sh` run passed the CLI and Qt workflows,
10,269 repository checks, 293 binding tests and 442 Qt tests.

The measurement suite passed 62 tests and seven instrument controls.
Both strict alignment runs passed 14 fixtures. The reaction audit measured
1,075 samples across 13 reactions. The gallery decoded 1,038 frames across
12 WebP animations. All 1,512 playback comparisons passed.

## December 26 recheck

The updated slide-builder handoff identifies the original failures as historical.
Its linked illustration review asks for a six-residue glycogen graph on 04C35.
The slide data includes a three-residue branch. The accompanying
`openstax-3.9-glycogen` figure shows two maltotriose chains. The
[Ferrum example](../../../examples/structures/glycogen_branch.smi) follows the
figure's upper C1 to the lower middle C6, with the free reducing OH down.
The audit follows the projected graph through all six rings and five bridges.

The [gallery](../../galleries/HAWORTH_GALLERY.md) checks 336 projections from short codes.
Cellotetraose requires the reducing end to be configured. The source with
unspecified C1 fails at atom 25. The beta fixture exercises the configured
molecule. Alternating cellulose illustrations, repeat brackets, hydrogen bonds,
fiber hierarchy, slide placement and projected readability belong to the slide
composition. The [enolase example](../../../examples/reactions/README.md) shows
net connectivity with unspecified substrate stereochemistry.

The following SHA-256 values distinguish these inputs and the installed build
from earlier runs carrying the same 26.12.0 version.

| Input | SHA-256 |
| --- | --- |
| Slide-builder handoff | `67c77923002dd8115c64786ff87026cac90b791797bba812ea0e81ef205aed8e` |
| Linked illustration review | `0cc23fedd99d0037afa1b07f19002a931d9b1b6df1f94afbc75a6a427901eea3` |
| Cargo source | `cf1fcb00dfdb9b6c5ed7a1135b4f7142a02e434f4bed13b034cdd6b564224da2` |
| Native source | `843b733482e53f920949c16a6151691dffdda4310e0a789352c8ed698c4b87a8` |
| CLI launcher | `8ea6103742eef8ccc133e5b71004e67132fe1b5a9e947af359902cf7530516b9` |
| Repaired CLI payload | `4829548c489040ce0ca20ba2e05b9815ff867e944a7582944e34be6c27448a36` |
| Earlier CLI payload | `71be019b4529a9ecc5255c365f08466fefb282cfe105785d49a2959346d4c1c8` |

### Measured Haworth geometry

The [measurement runner](../../GLYPH_BOND_MEASUREMENT.md#haworth-projections)
sampled the final SVG ink at four times drawing scale. The table expresses
distances as percentages of visible capital height. These observations give
a comparison point for future font and clipping changes. The measurement
policy defines the acceptance limits.

| Set | Glyph endpoints | Painted gap range | Median gap | Largest centering error | Ordinary stroke width range |
| --- | ---: | ---: | ---: | ---: | ---: |
| 336 short-code drawings | 2,488 | 11.8-19.9% | 14.6% | 3.03% | 11.2-12.9% |
| 20 catalog and graph drawings | 249 | 12.2-18.1% | 14.6% | 1.90% | 11.6-12.9% |

No measured endpoint overlapped its label. The two sets include some of the
same sugars through different input paths. The gallery measured 3,912 drawn
bonds. The catalog and graph set measured 391, including the six-ring branch.

## Decisions

- Follow the [CDML ring design](../../CDML_FORMAT_SPEC.md#haworth-sugar-drawings)
  and the [August catalog contract](../reports/current_migration_handoff_20260814.md).
  A continuous heavy front has one center and two tapered shoulders. The
  requested glucose corrections concern substituent direction and crossings.

- Preserve complete `MolGraph` stereo facts across every normalization step.
  A conversion that cannot preserve a fact returns a typed refusal. It never
  silently emits an achiral document.
- Treat CDML semantics and directed bond presentation as one preparation
  result. Parity alone is insufficient when the drawing needs configuration.
- Generate projection positions from the verified graph, with explicit
  acceptance fixtures for glucose, ribose, linked sugars, and alpha(1-6)
  branches. Static recipes remain a catalog convenience, not the sole source
  of carbohydrate correctness.
- Keep labels, bond clipping, stroke width, and glyph-gap measurement in the
  native renderer. Projection and highlighting code issue structural facts
  rather than post-process SVG paths.
- Use independent semantic and raster assertions. Tests compare configuration,
  atom and bond identity, directed presentation, topology, viewport fit, and
  measured glyph alignment. They do not use byte-equivalent SVG fixtures.

## Execution ledger

| ID | Owner | Outcome | Depends on | Completion evidence | Status |
| --- | --- | --- | --- | --- | --- |
| H01 | `aromatic` | Preserve chirality, directions, and bond stereo through native aromatic kekulization. | Native graph adapter | `e2e_stereo_depiction.py` compares semantic records and visible ink for aromatic ibuprofen R/S and ATP. | Complete |
| H02 | `convert` | Preserve direct SMILES to CDML and CDML to SMILES stereo facts. | H01 | Public CLI checks retain glucose and R/S configuration through CDML, SMILES, and InChI. SMILES export derives slash directions from configured double bonds after clearing drawing marks. | Complete |
| H03 | `sdf` | Regenerate SDF wedge and hash directions from retained tetrahedral parity. | Native SDF adapter | The Rust `native_sdf_stereo_adapter` test and public CLI V2000 round trips reopen alpha/beta and R/S with distinct parity and wedge/hash ink. Native import calls one RDKit `wedgeMolBonds` pass before wire export. | Complete |
| H04 | `coords` | Scale and fit generated coordinates in CDML drawing space. | H02 | CLI coordinate checks require normal bond scale, page fit, retained stereo, and complete ink for glucose, POPC, rifampicin and eicosanoids. | Complete |
| H05 | `glucose` | Correct catalog glucose geometry and hydrogen labels. | None | The four D-glucopyranose and D-glucofuranose recipes preserve their ring faces and C1 inversion. CLI checks count five hydroxyls, one methylene, 12 chemical edges and 11 drawn bonds per drawing. | Complete |
| H06 | `reference` | Correct fructofuranose and L-ketohexose data. | None | Configured InChI and sugar-code tests. | Complete |
| H07 | `skeletal` | Keep eligible hidden-carbon bond vertices in the render plan. | H01-H03 for stereo cases | Ethanol and stereo fixtures retain every expected source bond. Neutral terminal hydroxyls show one hydrogen when skeletal facts permit it. | Complete |
| H08 | `static` | Add typed static atom and bond highlights plus the `--skeletal` CLI path. | H07 | Rust and public CLI checks retain ordinary ink and stereo while placing three ATP atom colors and bond highlights below molecule ink in SVG, PDF, and PNG. | Complete |
| H09 | `sugar_core` | Provide graph stereo and layout facts shared by projections. | H01 | Domain and native-adapter tests establish ring detection, neighbor order, parity, and explicit typed rejection. | Complete |
| H10 | `cyclic` | Generate graph-driven Haworth layouts for configured sugars and linked rings. | H09 | CLI and native-adapter tests cover glucose, ribose, deoxyribose, sucrose, lactose, maltose, and alpha(1-6) isomaltose. Tests also cover maltotriose, three- and six-residue glycogen branches and beta-cellotetraose. Only a marked terminal CH2OH can imply its C-O stroke. The sucrose fructofuranose rotates as a complete unit, retaining the same molecular front face even though its bold edges appear above the rotated ring on the page. | Complete |
| H11 | `fischer` | Generate open-chain Fischer projections from configured graphs. | H09 | CLI checks require CHO-to-CH2OH placement and D-glucose OH sides right, left, right, right. They check C2 ketones, including fructose and dihydroxyacetone. | Complete |
| H12 | `chair` | Generate the beta-D-glucopyranose 4C1 chair. | H09, H10 | Domain and CLI checks render both anomers with a nonplanar contour, distinct output, and all 12 source bonds. | Complete |
| H13 | `sugar_api` | Publish Haworth, Fischer, and chair CLI and Rust routes. | H09-H12 | The CLI and Rust API accept configured SMILES, reject unsupported topology and publish complete SVGs. Haworth also accepts short codes. [Editable projections](#editable-sugar-exports) retain tetrahedral assignments through SMILES and molfile export. | Complete |
| H14 | `mixed` | Admit mixed alkene and tetrahedral stereo for the verified eicosanoids. | H01 | Python binding tests compare source-derived configured tetrahedral centers and E/Z maps for prostaglandin E1, thromboxane A2, and prostacyclin. | Complete |
| H15 | `handoff_e2e` | Add permanent public CLI regression coverage for this handoff. | H01-H14 | Registered CLI checks cover stereo, selected-root and batch V2000 export, skeletal bonds, ATP highlights, Haworth measurements, Fischer and chair projections, POPC strokes, morphine, alpha-amanitin and rifampicin. The complex cases compare stereo on reimport with the source. | Complete |

## Broader chemistry cases

The cases below extend the core Ferrum work. Ferrum-owned examples and tests cover the
first three. The registered cleavage check runs the matched generator.
Watson-Crick and RNA/DNA comparisons remain slide-level authoring artifacts and
are outside this repository's completed scope.

| Case | Acceptance criteria |
| --- | --- |
| PIP2 cleavage | The matched generator maps all 46 DAG atoms and all 24 IP3 atoms from PIP2, including the charge-changing cleavage oxygen, and verifies stereo, clearance, and page fit. |
| Chlorophyll Mg-N | The public coordination API renders chlorophyll a and b with four glyph-clipped dashed Mg-N links, and the examples verify every atom stays inside the page. |
| Alpha-amanitin and rifampicin | `e2e_complex_depictions.py` converts and skeletal-renders alpha-amanitin with 64 atoms and 68 bonds, including its sulfoxide lone pair, and rifampicin with 59 atoms and 63 bonds. Every accepted source bond has visible SVG ink. |
| Slide-level Watson-Crick contacts | Retained as external slide authoring work. |
| Slide-level RNA and DNA comparisons | Retained as external slide authoring work. |

## Autonomous acceptance checks

The manager runs the public workflows and assigns independent review to a
fresh agent. Each check below has its own executable evidence. On a failure,
the manager assigns a correction to the owning module, reruns the failing
case, and repeats the affected integration checks. A reviewer can reproduce
each result from Ferrum alone. No milestone waits for a person to inspect
output or approve a drawing.

| Case | Executable evidence | Acceptance |
| --- | --- | --- |
| Charged ATP | `e2e_stereo_depiction.py` | Native ATP retains all four ribose centers. Charged and neutral drawings retain their molecular strokes under three phosphorus highlights and a bond highlight. |
| Adenine amino group | `e2e_stereo_depiction.py` and skeletal depiction unit tests | Both terminal N and bracketed NH2 produce the three amino glyphs. Explicit hydrogen suppression, charge and double-bond attachment prevent inference. |
| Sugar identity | `e2e_ferrum_verb_cli.py` and `devel/capture_haworth_gallery.py` | The D-glucose reference code `ARLRDM` names the sugar. The code path requires explicit ring form and anomer. Configured SMILES and four catalog keys also supply these facts. Only C1 changes side between alpha and beta. |
| Projection comparison | `e2e_sugar_projections.py` and native sugar tests | C1 switches sides in both chair and Haworth forms. Fischer shows CHO and CH2OH termini and the right, left, right, right OH sequence. |
| Haworth ink | `e2e_measure_haworth.py` | All four catalog and 16 graph projections retain their source edges, front profiles and continuous ring junctions, with no crossings or glyph violations. The manager reruns this after changes to geometry, labels or clipping. |
| Skeletal connectivity | `e2e_complex_depictions.py` and `e2e_lipid_strokes.py` | Morphine retains 25 bonds and five directed stereobonds through conversion and coordinate regeneration. POPC retains both tails, separated cis double-bond strokes and the glycerol stereobond. |

Run all CLI checks through `./all_test.sh`. The [Haworth check](../../GLYPH_BOND_MEASUREMENT.md#haworth-projections)
writes plain SVGs and machine-readable measurements to `output/haworth/`.
The 20 drawings cover single, linked and branched rings. A nonzero exit or a missing
report fails the check. The example below provides a reproduction input for diagnostics.

### Charged ATP reproduction

Run from the Ferrum root in a fresh scratch directory. The input is the
`ATP` constant in [e2e_stereo_depiction.py](../../../tests/e2e/e2e_stereo_depiction.py).
The IDs below apply to this conversion. For other inputs read the P IDs from
the generated CDML and follow their connections from ribose.

```bash
ferrum="$PWD/build/bin/ferrum"
work=$(mktemp -d)
printf '%s\n' 'C1=NC(=C2C(=N1)N(C=N2)[C@H]3[C@@H]([C@@H]([C@H](O3)COP(=O)([O-])OP(=O)([O-])OP(=O)([O-])[O-])O)O)N' > "$work/atp.smi"
"$ferrum" convert "$work/atp.smi" --to cdml -o "$work/atp.cdml"
"$ferrum" render "$work/atp.cdml" --skeletal \
  --highlight-atom ferrum-atom-v1-16=A7D9DE \
  --highlight-atom ferrum-atom-v1-20=F8C77D \
  --highlight-atom ferrum-atom-v1-24=CDACE1 \
  -o "$work/atp.svg"
printf '%s\n' "$work/atp.svg"
```

## Review and closure

Every implementation task requires a fresh specification review, a separate
quality review, and exact focused test evidence. The integration review then
runs `./build.sh`, `./check_rust.sh`, `source source_me.sh && pytest tests/`,
the installed CLI E2E corpus, strict Qt glyph measurement, and the reaction
alignment audit. Review failure has one response: correct the owning boundary,
rerun its focused evidence, then repeat the affected integration checks.

Known external evidence belongs to the handoff source at
`/Users/vosslab/djot-slide-builder/docs/active_plans/audits/ferrum_26_12_handoff.md`.
This ledger intentionally has no runtime dependency on that path.
