# Reaction animation examples

These scripts start with a single atom highlight and build toward mapped reactions.
Each JSON file contains its starting CDML, a fixed 1280 x 640 canvas, and a timeline
at 25 frames per second.

Run these commands from the repository root with the Ferrum CLI on your path.

```bash
ferrum reaction validate examples/reactions/carbonyl_hydration.json
ferrum reaction render examples/reactions/carbonyl_hydration.json --at-ms 7000 -o hydration.svg
ferrum reaction animate examples/reactions/carbonyl_hydration.json -o hydration.webp
```

## From highlighting to reactions

| Script | What to look for | Frame time (ms) |
| --- | --- | ---: |
| [highlight_oxygen.json](highlight_oxygen.json) | One atom halo picks out ethanol's oxygen. | 1600 |
| [highlight_carbonyl.json](highlight_carbonyl.json) | An oxygen halo leads into a highlight on the whole carbonyl group in acetaldehyde. | 2200 |
| [rigid_water_motion.json](rigid_water_motion.json) | A curved translation and a rotation preserve the water molecule's bond lengths and angle. | 2960 |
| [proton_transfer.json](proton_transfer.json) | The mapped hydrogen moves from hydronium to methoxide, yielding water and methanol. | 3040 |
| [bond_order_change.json](bond_order_change.json) | Net ethene hydrogenation changes the C=C to a single bond as the two C-H bonds form. | 3760 |
| [carbonyl_hydration.json](carbonyl_hydration.json) | Protonation, water attack, and deprotonation form the geminal diol and regenerate hydronium. | 7000 |
| [hemiacetal.json](hemiacetal.json) | Acetaldehyde and methanol form 1-methoxyethan-1-ol in one net reaction event. | 5200 |
| [enolase.json](enolase.json) | 2-Phosphoglycerate loses water and gains the double bond in phosphoenolpyruvate. | 4880 |

The hydration script draws paired electron-flow arrows at 3000, 7000, and
10400 ms. Inspect its protonated carbonyl at 3840 ms, protonated geminal diol at
8160 ms, and final hydrate with regenerated hydronium at 12720 ms.

The hemiacetal and enolase scripts each play for 9 seconds, including a
2-second final hold. They depict net connectivity changes. The enolase scene
uses the trianionic forms of 2-phosphoglycerate and phosphoenolpyruvate and
leaves substrate stereochemistry unspecified. Each moving hydrogen has its
own atom ID throughout the reaction.

See [REACTION_API.md](../../docs/REACTION_API.md) for the script fields and Rust API.
