# Glyph-bond measurement guide

## Purpose and outcome

Ferrum measures the pixels that its renderer and Qt consumer actually produce.
It does not reuse renderer-issued glyph bounds, attachment axes, clipped bond
endpoints, or clearance values. That separation answers the useful question:
does the visible bond ink meet the visible atom glyph correctly?

There are two independent outcomes:

- A green measurement instrument means the manifest contract, pixel metrics,
  diagnostic images, and known-bad synthetic cases work correctly.
- Green alignment means every real Rust and Qt fixture satisfies the strict
  policy. The 2026-12-27 recheck passed all 14 fixtures in Rust and in Qt.

Rust owns the geometry to correct. Qt only replays the issued render plan and
is captured as a real consumer; it must not add a visual correction.

## Input evidence

Each V2 manifest binds the exact fixture CDML, graph identity, fixed capture
profile, and SHA-256 hashes for these rendered raster layers:

| Layer | What it establishes |
| --- | --- |
| Normal composite | The complete image users see. |
| Target-core glyph | The actual atom-character ink at each endpoint. |
| Full label | Core glyph plus isotope, hydrogen, charge, and other decoration ink. |
| Final bond footprint | The actual final ink belonging to one bond after style lowering. |

The fixed capture profile prevents a current drawing from improving its own
score merely by zooming, cropping, or changing the viewport. The V2 reader
also validates manifest shape, file paths, layer dimensions, and hashes before
measuring pixels.

The V2 suffix versions this serialized corpus contract. Capture-profile and
fixture IDs are unversioned present-tense identities; changing an internal
rectangle replaces its definition rather than retaining parallel generations.

## How the measurements work

For each bond endpoint, the library recovers the approach direction from the
centers of the two target-core glyph masks. It then samples only the final bond
footprint near that endpoint. For double and triple bonds, every visible lane
has equal weight, so antialiasing cannot shift the answer toward a thicker lane.

The library compares the recovered footprint with target-core and full-label
pixels. It also checks the complete scene, declared layer coverage, connected
components, and style-specific topology. Dashed topology uses complete
component geometry--separation, elongation, centerline, and visible axial
span--rather than renderer-selected dash phase. The algorithms are in
[`measure_stack/measure.py`](../measure_stack/measure.py). Its `MeasurementPolicy`
defines the general admission limits. A separate check protects the proportions
of the fixed default-style corpus.

### Regression checks for default drawings

The bond-to-label ratio compares the distance between atom centers with the
font size, giving 2.0 for the 24-point bond and 12-point label standard.
Exclude marked Haworth ring edges. The ordinary range is 1.6 to 2.4 between
non-hydrogen atoms and 1.2 to 1.8 for covalent bonds to H. Both ranges come
from `ferrum_geometry::drawing_standard::bond_to_label_ratio_range`,
also exposed by PyO3 as `ferrum_chem.bond_to_label_ratio_range(to_hydrogen)`.

The gallery audit checks the median for each bond type present in a static
drawing. An H-only drawing also reports its equivalent non-hydrogen ratio,
computed by dividing its H-bond ratio by 0.75. The Rust `reaction_audit`
checks every eligible bond in each authored CDML pose as a static drawing
against the animation's fixed label size. The ratio is a static-image goal.
Motion lengths may vary freely. Playback keeps a steady label scale and uses
the ink checks below to measure painted glyphs and clipped strokes throughout
the sequence. See [Bond-to-label ratio](REACTION_API.md#bond-to-label-ratio).

The ordinary gap is one tenth of the label size and the default stroke is
one twelfth. With the bundled Atkinson capitals these are roughly 15 and 12
percent of visible cap height. Parallel lanes share a slightly larger gap.
Reaction frames use a gap floor of one eighth of the label size capped at
2.5 points, or 2.5 pixels at the reaction raster density. The native and Qt
checks measure the following proportions.

- Horizontal single bonds and parallel bonds keep gaps between 12.5 and
  20 percent of the measured core height, allowing half a pixel for sampling.
  This distinguishes a 3.27 px diagonal gap on a 32 px core from the earlier
  [corrected example](active_plans/reports/glyph_bond_measure_stack_v2.md)
  at about 3.95 px.
- Horizontal single strokes occupy 10 to 15 percent of core height. Three
  interior columns of the isolated bond provide the median alpha-weighted
  width. This separates antialiasing from an actual change in line weight.
  The `bond_stroke_width_px` metric measures typical thickness
  along the center of the binary ink. A one-pixel line and a two-pixel
  line both have a maximum distance of one pixel to the background.
  Measuring both halves of the stroke distinguishes them. Solid wedges have
  varying width, so `gap_reference_stroke_width_px` uses the median pixel
  width of distinct, topology-valid incident normal bonds at either endpoint.
  The `gap_reference_stroke_width_source` field records `incident_normal_bonds` or the
  `bond_footprint` fallback. The raw wedge width remains in
  `bond_stroke_width_px`. Other styles use their own footprint width for both
  metrics. A three-pixel gap on the moving C-O bond measures 1.5 stroke widths.
  The same gap on a one-pixel hairline fails the 1.75-stroke limit. Sampling
  the center also keeps short hatches from looking thinner than long ones.
  Use the alpha measurement for line weight.
- The reaction visual tests check C-O and H-H spacing and line weight in
  enlarged SVG, native PNG and RGBA, and decoded WebP motion frames.
  The animation audits also require the expected number of lanes as order
  changes. A merged stripe can pass a centerline check alone.

When these checks fail, inspect both the isolated footprint and the composite
at the capture scale. Diagnose the gap, width and axis independently before
changing a threshold. Authored line widths retain the general admission limits.

## Renderer design being checked

Rust treats an atom label as semantic runs: structural element, isotope,
explicit hydrogen/count, and charge. The structural element remains centered at
the atom origin. Each resolved bond style supplies its complete terminal
footprint as an attachment corridor, including approach direction, transverse
extent, optical gap, and decoration clearance. Ferrum tries conventional
positions on each side before moving a decoration farther from its element.
Both placement and the final ink check reserve half the normal bond gap
around decorations. In the [angled bond tests](../packages/ferrum-rust/crates/render/src/tests/atom_label_attachment_corridors.rs),
the minus stays above oxygen on the open side of a nitro or phosphate bond.
Ferrum optimizes attached hydrogen placement jointly. The H and its count
move together. The same natural font gap separates H from its element on
either side. Where both baseline positions are blocked, the H itself
centers above or below the element. A count keeps its subscript offset.
An incident bond occupies a forward ray. Its extension behind the element
cannot push a label farther away.

The [ATP fixture](../examples/structures/atp_neutral_acid.cdml) exercises
two vertical bonds whose hydroxyls can face either way. The document test
`hydrogen_placement` checks their orientation, core centers, cap alignment,
baseline, scale and terminal gaps through the public render observation.

Core glyph outline support determines axial clipping. Decorations constrain
their own semantic placement. Final-operation admission then checks exact
lowered strokes and paths against all endpoint decoration ink. This ownership
keeps parallel lanes attached as one visual terminal while preserving isotope,
hydrogen, and charge notation. Wavy amplitude and the actual angle-derived
miter extent participate in the same final-footprint check.

## Skeletal gallery checks

The [biochemistry gallery commands](USAGE.md#refresh-the-biochemistry-galleries)
check peptide, fatty acid and steroid scenes before composing the plates.
[gallery_ink.py](../devel/gallery_ink.py) rasterizes each native stroke group
and atom outline in the same local frame at six samples per point. It measures
the approach to the element glyph, clearance from the entire label, cap
heights, line weight, lane count and continuity through unlabeled carbons.
It also checks round ends on ordinary strokes and distinguishes solid
and hashed wedges by their rendered shape. The shared
[hydrogen checks](../measure_stack/animation_hydrogen.py) measure cap height,
baseline and the subscript on the terminal amino group. For a stacked H
they check the reported direction, horizontal center and visible separation
from its element. The [cleavage test](../packages/ferrum-rust/crates/render/src/reaction_scene/tests/hydrogen.rs)
samples both painted C-N strokes and holds the H in place across the change.

The [sheet capture](../devel/beta_sheet_gallery.py) checks every H-to-O
contact against the intended strand directions and counts the separated
dashes in the decoded sheets and close-ups. The [chain layout](../devel/fatty_acid_geometry.py)
checks each drawn double bond against its E/Z descriptor using the positions
of both neighboring carbons. The cis/trans close-ups also check which side
of the horizontal double bond each chain leaves on the final plate.

## Stereochemistry in the published SVG

The [CLI checks](../tests/e2e/stereo_cli.py) compare direct CDML, regenerated
coordinates and mapped views with the source structure. The
[geometry checks](../tests/e2e/stereo_geometry.py) read the named ligands
on each configured double bond. A Z pair must lie on the same side of its
axis and an E pair on opposite sides. For each tetrahedral assignment, check
the other three ligands in parity order, using the center for an implicit H
or lone pair. Check the order of the directed bond endpoints too.

The checks render the original SVG viewport in memory, then sample individual
bond groups at four samples per scene point. This isolates one source bond from
its neighbors. A filled wedge or series of hashes must widen toward the correct
end. A hidden carbon must have ink within one stroke width of its vertex,
allowing for the first dash or a narrow apex. This is a continuity check at an
unlabeled vertex. The glyph clearance policy still governs labeled atoms.

For a configured double bond, the two painted lanes determine the visible axis.
The neighboring strokes must leave it on the correct sides. The check also
rejects missing strokes, a clipped viewport and unexpected bond crossings.
The reordered morphine fixture must clear every bond crossing. For ring
systems where a crossing remains, the [bridge test](../packages/ferrum-rust/crates/render/src/reaction_scene/tests.rs)
checks the visible gap in the lower stroke against a single or double bond
and during cleavage. The [renderer](../packages/ferrum-rust/crates/render/src/atom_bond/crossing.rs)
leaves 1.5 mean stroke widths of air perpendicular to the upper bond, allowing
for the rounded ends. Both tips of the lower bond must still fit.
The checks isolate complete labels, including H and charges, and reject
shared pixels with any molecular stroke. A POPC control reflects the outgoing
stroke across the double bond with the original CDML intact. If that drawing
passes, check how the sampler identifies the two ligand strokes and the
double-bond lanes. All sampling is local to the tests. Ferrum delivers
vector paths and strokes.

## Haworth projections

After building the CLI, `./all_test.sh` rerenders and measures all 16 configured
Haworth examples and four catalog D-glucose drawings. To run that check alone, use

```bash
source source_me.sh && python3 tests/e2e/e2e_measure_haworth.py --ferrum build/bin/ferrum
```

The command writes plain SVGs and a `measurements.json` report under
`output/haworth/`. It returns a nonzero status for missing source bonds,
crossed strokes, incomplete labels or failed endpoint measurements. CDML supplies
atom identities, connectivity and ring roles. The published SVG supplies the ink.

The same command exports the four catalog glucose drawings and their
sugar-code equivalents to SMILES and V2000. It compares each reimported
structure with the configured reference by standard InChI. This catches
lost stereo even when a drawing still looks correct.

For each ring the audit checks one heavy center and two tapered shoulders
directed toward it. It checks continuity where strokes meet at unlabeled
carbons and measures clearance and centering only at real glyphs. The single
internal C-O stroke in a condensed CH2OH group is implied by neighboring
labels. The audit checks the marked bond, both labels and their spacing.
Glycosidic bridges still require two drawn bonds.

The 20 drawings contain 36 rings and 427 chemical bonds. The report distinguishes
391 drawn bonds from 36 C-O bonds within CH2OH labels. The audit checks the
round ends and distinguishes the dark red ring oxygen from every other oxygen.
The six-residue glycogen test traces four alpha(1-4) bonds and the alpha(1-6)
branch between the two trimers. For each ordinary stroke,
the audit integrates three central strips of alpha coverage and projects the
width onto the stroke normal. This checks the 10 to 15 percent cap-height band
even when every line in a drawing has changed weight together.

The composite uses four samples per drawing point. Each shoulder also gets a
local capture at 16 samples per point. At 4x a translated copy of the same
shoulder can measure 8 or 9 samples near the tip and 17 near the base.
The finer capture resolves the taper without relaxing the twofold widening
requirement. The wide end must meet the heavy center.

Alpha-L-allopyranose exercises the crowded case where the rear CH2OH and two front
hydroxyls project into the ring. The [gallery capture](USAGE.md#refresh-the-haworth-gallery)
applies these measurements to all 336 monosaccharide drawings before publishing.
For each pyranose, the capture checks the two rows of corners, their shared
columns, and the midline through the two tips. It measures terminal letters
against the ring oxygen. Inward two-carbon arms use 75% labels, other crowded
interiors use 90%, and the stroke-width reference stays full size. The
[comparison with OASA](active_plans/audits/haworth_oasa_comparison.md) records
the earlier clearance trials and the current label counts.

The connectivity check measures the shortest distance from the terminal
pixels to the line segments of the measured core glyph's convex hull. A
horizontal bond approaching the opening of C can be correctly centered while
the nearest ink lies diagonally above or below the tip. Signed gaps and
collision checks still use the actual ink. The synthetic suite checks both
the centered case and a detached stroke.

For a hashed wedge, measure each hash across the bond axis. This checks
widening in the same direction as the drawn base even when the molecule
rotates. The [reaction audit](REACTION_COOKBOOK.md#check-a-full-animation)
uses the actual solid or hashed presentation of each sampled frame.
In a Haworth frame, each incident stroke must reach the unlabeled ring
carbon vertex. The audit checks the vertex pixel and its immediate neighbors
to allow for raster rounding. Printed labels, including the ring oxygen,
retain the usual glyph clearance and centerline checks.

## Run the lanes

To diagnose font differences on macOS, compare the bundled Atkinson face in
Rust and Qt QRawFont. The JSON reports the selected glyphs, baseline and ink
measurements for C, Cl, Br, H2, NH3+ and I. It identifies the Cargo source
and font by digest. These measurements are diagnostic.

```bash
source source_me.sh && python3 packages/ferrum-rust/devel/measure_m12_font_metrics.py
```

First run the deterministic contract oracle. It creates controlled good and bad
pixel scenes, then proves that every named bad fixture reaches its named failure
category. This verifies the measuring instrument; it does not assess Ferrum's
renderer.

```bash
source source_me.sh && python3 -m measure_stack.runner \
  --output-dir output_measure_stack_runner --fail-on-violation
```

Run the native Rust producer to capture the renderer's test-only 8x final-ink
layers. This strict gate publishes diagnostics and exits nonzero for any
violation:

```bash
devel/run_measure_stack_rust.sh
```

Build, then capture the real Qt consumer at normal display scale. Strict mode is
the default and passes only when bond-glyph alignment is good. Optional baseline
mode additionally freezes the accepted zero-finding classification.

```bash
./build.sh
devel/run_measure_stack_qt.sh --strict
devel/run_measure_stack_qt.sh --baseline
```

All lanes write ignored output directories containing V2 manifests, JSON
reports, per-case overlays, contact sheets, and `run_summary.json`. Use the
contact sheet to locate a reported fixture, then use its JSON report to see the
specific endpoint and metric that failed.

The 2026-08-31 accepted receipts contain seven deliberately negative synthetic
oracle scenes plus 14 real fixtures in each native and installed-Qt lane, all
with their required result. The oracle scenes reach every declared rejection
category; the real lanes have zero violations. A separate one-time rebuild
matrix exercised all 10 supported bond styles in eight directions through
actual Qt output: 80 scenes and 160 endpoints had zero violations or
collisions. Its measured gaps span
0.067-0.150 target-glyph heights and 0.221-1.500 stroke widths; maximum
perpendicular error is 0.0375 glyph heights.

## Endpoint statistics

| Statistic | Meaning | Strict policy |
| --- | --- | --- |
| `signed_gap_px` | Along-axis distance from target core-glyph edge to the nearest bond footprint. Negative means bond ink overlaps the full label. | Reported in pixels and normalized forms. |
| `signed_gap_strokes` | Gap divided by `gap_reference_stroke_width_px`. | At least 0.20 strokes for single-stroke styles and 0.60 for double/triple bonds. Maximum of 1.75 strokes. |
| `bond_stroke_width_px` | Pixel-derived typical width of this bond's final footprint. | Reported for diagnosis and used as the default gap reference. |
| `gap_reference_stroke_width_px` / `gap_reference_stroke_width_source` | Pixel-derived denominator used for `signed_gap_strokes` and its source. Solid wedges use the median width from distinct, topology-valid incident normal bonds at either endpoint when available. The default source is `bond_footprint`. | The same `signed_gap_strokes` limits apply to either source. |
| `signed_gap_glyph_height` | Gap divided by target-core glyph height. | No more than 0.22 glyph heights. |
| `perpendicular_error_px` | Sideways displacement of the local endpoint footprint from the core-to-core axis. | Reported in pixels and normalized form. |
| `perpendicular_error_glyph_height` | Sideways error divided by target-core glyph height. | No more than 0.12 glyph heights. |
| `own_core_collision_pixels` | Final bond pixels that overlap its own target core glyph. | Exactly 0. |
| `own_full_label_collision_pixels` | Final bond pixels that overlap its own complete label. | Exactly 0. |
| `third_full_label_collision_pixels` | Final bond pixels that overlap another atom's full label. | Exactly 0. |
| `final_footprint_coverage` | Fraction of declared final bond-footprint pixels visible in the normal composite. | At least 0.995. |
| `connectivity_components` | Eight-connected regions in one bond footprint. | Interpreted with style topology. |

Positive gap means a visible separation. A gap below the minimum indicates a
touching or detached-looking endpoint; a gap above the maximum indicates an
obvious detached bond. A negative gap is an overlap and is always bad.

The target-core glyph is deliberately narrower than the full label. Attachment
is judged against the chemical atom character, while collision is judged against
all visible label ink. That distinction lets a bond meet `Br` at its `B` core
without accepting a collision with an isotope or charge decoration.

## Scene and style statistics

| Statistic | Meaning | Strict policy |
| --- | --- | --- |
| `occupancy_fraction` | Fraction of the fixed capture image containing composite foreground ink. | 0.015 to 0.33 for presentation captures. |
| `minimum_margin_fraction` | Smallest blank border around visible composite ink. | At least 0.025. |
| `axis_occupancy_fraction` | Visible bounding-box share on the horizontal and vertical axes. | Reported independently so elongated chemistry is not mistaken for a tiny scene. |
| `dominant_axis_occupancy_fraction` | Larger of the two axis occupancies. | At least 0.10 for presentation captures. |
| `unexplained_foreground_fraction` | Composite ink absent from every declared glyph or bond layer. | At most 0.005. |
| `missing_declared_fraction` | Declared glyph or bond pixels absent from the composite. | At most 0.005. |
| `orphaned_atom_cores` | Connected atoms whose target-core glyph is not connected as expected. | None. |

Style topology checks use final pixels rather than abstract style names. They
confirm lane counts for double/triple bonds, connected endpoint ink, expected
wavy turns, wedge widening, hashed segmentation, and distinct Haworth-front
forms. These are robust visual sanity checks, not a claim that raster analysis
can prove every artistic quality of every path.

## Reading current results

Strict green means that every real fixture satisfies the pixel policy. Baseline
green means that capture is healthy and its frozen accepted-zero receipt has not
changed. A strict receipt with any violation means: **the measurements work,
and bond-glyph alignment is outside the accepted specification.**

Use the failed category to select the Rust owner:

- Systematic sideways error: private glyph optical anchors.
- Gap, attachment, coverage, or style topology: endpoint clipping and style
  lowering.
- Third-label collision: complete-plan admission.

Keep geometry corrections in the Rust owner selected by the failed metric. Use
the fixed corpus and strict policy unchanged for the before/after measurement.

## Scope and limits

This is a developer and E2E evidence lane rather than a permanent fast pytest
suite or product API. It covers Ferrum's fixed corpus and supported bond styles; it
does not establish SVG, PDF, or PNG backend parity, infer arbitrary chemistry
from text, or substitute for every broader desktop usability evaluation.

Permanent measurement tests retain deterministic, inline behavioral cases for
manifest validation, metrics, and demonstrated dashed raster-phase independence.
The 80-scene actual-Qt stress matrix, contact-sheet review, native capture, and
installed-Qt capture are one-time or developer/E2E evidence and remain outside
permanent pytest.

V2 measures Ferrum's byte-verified Atkinson Hyperlegible Next Regular
molecule-label face. Rust owns its tight curve bounds, placement, and clipping;
a future role change requires fresh native and Qt evidence under the same
pixel-only policy.

For contract details and current evidence, see
[`active_plans/active/glyph_bond_visual_quality_goal.md`](active_plans/active/glyph_bond_visual_quality_goal.md)
and [`measure_stack/README.md`](../measure_stack/README.md).
