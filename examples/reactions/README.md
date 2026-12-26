# Reaction animation examples

These scripts start with a single atom highlight and build toward mapped reactions. The twelve
CDML-backed gallery scripts use a 1280 x 640 canvas at 25 frames per second. `smiles_pose.json`
is a separate generated-pose smoke with a 640 x 360 canvas at 30 frames per second.

Run these commands from the repository root with the Ferrum CLI on your path.

```bash
ferrum reaction validate examples/reactions/carbonyl_hydration.json
ferrum reaction render examples/reactions/carbonyl_hydration.json --at-ms 7000 -o hydration.svg
ferrum reaction animate examples/reactions/carbonyl_hydration.json -o hydration.webp
```

## From highlighting to reactions

| Script | What to look for | Frame time (ms) |
| --- | --- | ---: |
| [hcl_cleavage.json](hcl_cleavage.json) | A target-derived H-Cl cleavage, tension, split, and recoil. | 360 |
| [association.json](association.json) | Two mapped structures approach and form a bond from both glyph-aligned ends. | 1080 |
| [structure_interpolation.json](structure_interpolation.json) | Smooth registration from one hand-authored water pose to another. | 900 |
| [smiles_pose.json](smiles_pose.json) | A generated SMILES pose with stable atom-map identities. | 600 |
| [mapped_proton_transfer.json](mapped_proton_transfer.json) | Three CDML keyframes, complete maps, and a proton waypoint. | 900 |
| [highlight_oxygen.json](highlight_oxygen.json) | One atom halo picks out ethanol's oxygen. | 1600 |
| [highlight_carbonyl.json](highlight_carbonyl.json) | An oxygen halo leads into a highlight on the whole carbonyl group in acetaldehyde. | 2200 |
| [rigid_water_motion.json](rigid_water_motion.json) | A curved translation and a rotation preserve the water molecule's bond lengths and angle. | 2960 |
| [proton_transfer.json](proton_transfer.json) | The mapped hydrogen moves from hydronium to methoxide, yielding water and methanol. | 3040 |
| [bond_order_change.json](bond_order_change.json) | Net ethene hydrogenation changes the C=C to a single bond as the two C-H bonds form. | 3760 |
| [carbonyl_hydration.json](carbonyl_hydration.json) | Protonation, water attack, and deprotonation form the geminal diol and regenerate hydronium. | 7000 |
| [hemiacetal.json](hemiacetal.json) | Acetaldehyde and methanol form 1-methoxyethan-1-ol in one net reaction event. | 5200 |
| [enolase.json](enolase.json) | 2-Phosphoglycerate loses water and gains the double bond in phosphoenolpyruvate. | 4880 |

The hydration script draws paired electron-flow arrows at its three chemical commits. Inspect
the states immediately before, at, and after those commits with `reaction inspect --at-ms`.

The hemiacetal and enolase scripts each play for 9 seconds, including a
2-second final hold. They depict net connectivity changes. The enolase scene
uses the trianionic forms of 2-phosphoglycerate and phosphoenolpyruvate and
leaves substrate stereochemistry unspecified. Each moving hydrogen has its
own atom ID throughout the reaction.

The `hcl_cleavage`, `association`, `structure_interpolation`, `smiles_pose`, and
`mapped_proton_transfer` examples isolate the new choreography and source features before the
larger mechanisms. Every reaction-center bond, including a split or growing bond, must retain its
native glyph-facing tip. At 360 ms, `hcl_cleavage` shows its visible center split. At 1080 ms,
`association` shows its growing connection. Every positive transition preserves both clipped tips,
at least 2.5 stroke widths per half, and a center gap of at least one stroke width. Its complete
native bond must be at least six stroke widths long. Ferrum refuses a bond that cannot satisfy
those conditions, preventing a short fragment from reading as a detached dot.

The gallery produces SVG, looping WebP, and PNG proof frames for the 12 CDML-backed scripts.
`smiles_pose.json` is a separate staged-CLI smoke because it requires the trusted native chemistry
bundle.

The gallery command also writes `index.html` into its output directory. Open that generated file
beside the SVG and WebP artifacts for a local preview. Its source template is
[gallery.html](gallery.html), so a clean gallery build does not depend on a hand-edited output
directory.

See [REACTION_API.md](../../docs/REACTION_API.md) for the script fields and Rust API.
