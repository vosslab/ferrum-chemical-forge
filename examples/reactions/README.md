# Reaction animation examples

These scripts start with a single atom highlight and build toward mapped reactions.
Most CDML examples run at 25 frames per second on a 1280 x 640 canvas.
The combined glycolysis example uses 1600 x 660 to show both products. `smiles_pose.json`
uses a 640 x 360 canvas at 30 frames per second.

Run these commands from the repository root with the Ferrum CLI on your path.

```bash
ferrum reaction validate examples/reactions/carbonyl_hydration.json
ferrum reaction render examples/reactions/carbonyl_hydration.json --at-ms 7000 -o hydration.svg
ferrum reaction animate examples/reactions/carbonyl_hydration.json -o hydration.webp
```

## From highlighting to reactions

| Script | What to look for | Frame time (ms) |
| --- | --- | ---: |
| [hcl_cleavage.json](hcl_cleavage.json) | H-Cl compresses and splits. Red and orange rays fly out of the gap. | 805 |
| [hcl_cleavage_tnt.json](hcl_cleavage_tnt.json) | The same H-Cl split gets a cartoon explosion. | 805 |
| [association.json](association.json) | A rotating ice helix draws the atoms together and tightens into the N-H bond. | 500, 1000, 1250 |
| [structure_interpolation.json](structure_interpolation.json) | Smooth registration from one hand-authored water pose to another. | 900 |
| [smiles_pose.json](smiles_pose.json) | A generated SMILES pose with stable atom-map identities. | 600 |
| [mapped_proton_transfer.json](mapped_proton_transfer.json) | Three CDML keyframes, complete maps, and a proton waypoint. | 900 |
| [highlight_oxygen.json](highlight_oxygen.json) | A rounded rectangle highlights ethanol's oxygen. | 1600 |
| [highlight_carbonyl.json](highlight_carbonyl.json) | A rounded oxygen highlight leads into a highlight on the whole carbonyl group in acetaldehyde. | 2200 |
| [rigid_water_motion.json](rigid_water_motion.json) | A curved translation and a rotation preserve the water molecule's bond lengths and angle. | 2960 |
| [proton_transfer.json](proton_transfer.json) | The mapped hydrogen moves from hydronium to methoxide, yielding water and methanol. | 3040 |
| [bond_order_change.json](bond_order_change.json) | Net ethene hydrogenation changes the C=C to a single bond as the two C-H bonds form. | 3760 |
| [carbonyl_hydration.json](carbonyl_hydration.json) | Protonation, water attack, and deprotonation form the geminal diol and regenerate hydronium. | 7000 |
| [hemiacetal.json](hemiacetal.json) | Acetaldehyde and methanol form 1-methoxyethan-1-ol in one net reaction event. | 5200 |
| [enolase.json](enolase.json) | 2-Phosphoglycerate loses water and gains the double bond in phosphoenolpyruvate. | 4880 |
| [glycolysis.json](glycolysis.json) | Two groups of three carbons become matching D-glyceraldehyde 3-phosphate molecules. | 6500 |

## Glycolysis examples

Compare the [AMP group in hexokinase](glycolysis/01_hexokinase.json) with
the [NAD label in GAPDH](glycolysis/06_gapdh.json). Both use
[labeled entities](../../docs/REACTION_API.md#labeled-entities) to keep
the reacting groups visible.

Watch [all ten steps](../../docs/galleries/GLYCOLYSIS_GALLERY.md). The scripts
reference editable CDML drawings at their respective scene scales. In
[step 2](glycolysis/02_isomerase.json), two mapped open-chain poses connect
the six-membered glucose and five-membered fructose Haworth rings. In
[step 4](glycolysis/04_aldolase.json), the [Haworth ring](glycolysis/04_fbp_ring.cdml)
opens into a [mapped chain](glycolysis/04_fbp_open.cdml), then a TNT blast
marks the C3-C4 split. Gold and teal highlights follow the two fragments.
The [gallery command](../../docs/USAGE.md#refresh-the-biochemistry-galleries)
uses [enolase.json](enolase.json) for step 9. To render steps 4 and 5
separately, run

```bash
build/bin/ferrum reaction animate examples/reactions/glycolysis/04_aldolase.json -o aldolase.webp
build/bin/ferrum reaction animate examples/reactions/glycolysis/05_triose_isomerase.json -o triose.webp
```

The [glycolysis walkthrough](../../docs/REACTION_COOKBOOK.md#follow-glycolysis-steps-4-and-5)
shows how to move whole fragments, track hydrogens through a net transformation
and compare the two products after a half-turn. Each of the 30 atoms keeps its
identity throughout the 15-second loop.

Standardize the source CDML poses before refining a layout around a bond break.
After changing a pose, resample the reaction to check its choreography and
clearance. See [DEVEL_README.md](../../devel/DEVEL_README.md#standardize-a-reaction-pose).

## Reading the animations

The hydration script draws paired electron-flow arrows at its three chemical commits. Inspect
the states immediately before, at, and after those commits with `reaction inspect --at-ms`.

The hemiacetal example plays for 9 seconds, including a 2-second final hold.
The [enolase loop](../../docs/galleries/GLYCOLYSIS_GALLERY.md#9-enolase)
plays for 6.28 seconds at 50 frames per second. It shows the net conversion
of 2-phospho-D-glycerate to phosphoenolpyruvate, both in their trianionic
forms. The C2 stereocenter disappears as the double bond forms. Both water
hydrogens keep their own atom IDs throughout the reaction.

The `hcl_cleavage`, `association`, `structure_interpolation`, `smiles_pose`, and
`mapped_proton_transfer` examples isolate the new choreography and source features before the
larger mechanisms. Every reaction-center bond, including a split or growing bond, must retain its
native glyph-facing tip. At 720 ms, `hcl_cleavage` shows its visible center split. At 1080 ms,
`association` shows its growing connection. Every positive transition preserves both clipped tips,
at least 2.5 stroke widths per half, and a center gap of at least one stroke width. Its complete
native bond must be at least six stroke widths long. Ferrum refuses a bond that cannot satisfy
those conditions, preventing a short fragment from reading as a detached dot.

The example runner produces SVG, looping WebP, PNG proof frames, and a machine-readable
`summary.json` for the 13 CDML-backed scripts.
`smiles_pose.json` is a separate staged-CLI smoke because it requires the trusted native chemistry
bundle.

The machine-readable summary lists every verified animation, its sampled SVG time, decoded frame
count, proof timestamps, and artifact paths. It supports unattended inspection by tests and other
tools without generating an HTML gallery.

See [REACTION_API.md](../../docs/REACTION_API.md) for the script fields and Rust API.
