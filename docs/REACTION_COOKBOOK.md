# Reaction animation cookbook

Build the local CLI first. Commands below run from the checkout root.

## Render an animation

```bash
mkdir -p output
reaction_output=$(mktemp -d output/reactions.XXXXXX)
reaction_input=examples/reactions/proton_transfer.json

build/bin/ferrum reaction schema > "$reaction_output/schema.json"
build/bin/ferrum reaction validate "$reaction_input"
build/bin/ferrum reaction inspect "$reaction_input" --json > "$reaction_output/inspection.json"
build/bin/ferrum reaction inspect "$reaction_input" --at-ms 1200 --json > "$reaction_output/midpoint.json"
build/bin/ferrum reaction render "$reaction_input" --at-ms 1200 -o "$reaction_output/midpoint.svg"
build/bin/ferrum reaction animate "$reaction_input" -o "$reaction_output/reaction.webp"
```

The JSON references drawings stored beside it. The CLI resolves a file reference relative to the JSON file. For standard input, pass `--base-dir`.

```bash
build/bin/ferrum reaction validate - --base-dir examples/reactions < "$reaction_input"
```

Use `inspect --at-ms` to see the sampled frame. It reports positions, active overlays, and partial-bond transition facts. Use `inspect --json` without a time to inspect committed chemical keyframes.

Author CDML positions, canvas dimensions and waypoints in points. Raster
output uses one pixel per point. Read `label_size` in a sampled frame to
check the steady label size used throughout the animation. A median
24-point bond between non-hydrogen atoms gives 12-point labels. The
bond-to-label ratio is a goal for static images. Authored CDML pose audits
check the initial and target drawings, while motion lengths may vary freely.
Playback audits measure ink alignment and stroke clearance. See
[Bond-to-label ratio](REACTION_API.md#bond-to-label-ratio).

## Start with a target transition

Start with the [HCl molecule](../examples/reactions/structures/hcl_cleavage.cdml)
and [separated ions](../examples/reactions/structures/hcl_cleavage_product.cdml).
Save this JSON as `"$reaction_output/cleavage.json"`. The two drawings stay in
the examples directory.

```json
{
  "schema":"ferrum-reaction-v2",
  "initial":{"cdml_file":"structures/hcl_cleavage.cdml"},
  "steps":[{
    "duration_ms":1500,
    "to":{"cdml_file":"structures/hcl_cleavage_product.cdml"},
    "animation":{"style":"energetic","intensity":0.8,"commit_ms":750}
  }]
}
```

Read the JSON on standard input so the filenames resolve under `examples/reactions`.

```bash
build/bin/ferrum reaction animate - --base-dir examples/reactions \
  -o "$reaction_output/cleavage.webp" < "$reaction_output/cleavage.json"
```

Ferrum uses stable CDML atom IDs to derive the chemical difference and movement. Use the same molecule and atom IDs in both drawings when possible. Supply `atom_map` when the target has deliberately different IDs. Keep mapped H atoms explicit for proton transfer.

For bundled examples, keep authored bonds between non-hydrogen atoms within
1.6 to 2.4 times the label size. Use 1.2 to 1.8 for covalent bonds to H.
Measure between atom centers and skip marked Haworth ring edges. The gallery
and audit commands check both ranges against the label size chosen for the
entire animation. See [Check a full animation](#check-a-full-animation).

## Direct the choreography

`auto` is the default choreography style. Ferrum resolves it to energetic choreography for a
chemical change and to smooth interpolation for position-only motion. In an energetic
cleavage the departing group draws inward and holds while the bond is still intact.
The bond extends quickly and splits at its center. The fragment follows through
after the chemical commit and settles along an arc. A forming bond grows inward
from both glyph-aligned tips. The model retains exact initial and final positions.

Replace the single step in `cleavage.json` with this object to direct the
hydrogen's path yourself. The waypoint overrides the automatic wind-up for
this cleavage. Use a new output name when rendering the second animation.

```json
{
  "duration_ms":2400,
  "to":{"cdml_file":"structures/hcl_cleavage_product.cdml"},
  "animation":{"style":"energetic","intensity":0.8,"commit_ms":1200},
  "paths":[{
    "atom":"hcl/hydrogen",
    "waypoints":[{"at_ms":900,"x":538,"y":276}]
  }]
}
```

Choose `smooth` for a change that benefits from quiet motion. Choose `instant` when a deliberate
cut is clearer. An instant step has no path or motion override and commits only at its endpoint.
Keep an energetic commit inside the step. Use intermediate target drawings for multistep
mechanisms.

### Emphasize a break or join

Set `animation.blast` to `lightning` or `tnt` on an energetic step. Both styles
enlarge the main break cue and strengthen the helix on the main join when
present. The original compact burst is the default. Keep `intensity` between
0 and 1. Zero disables both cues. See [Bond accents](REACTION_API.md#bond-accents).

The two HCl examples share their drawings, commit and intensity. Render their
loops to see how the blast changes the emphasis at the split.

```bash
build/bin/ferrum reaction animate examples/reactions/hcl_cleavage.json \
  -o "$reaction_output/hcl-burst.webp"
build/bin/ferrum reaction animate examples/reactions/hcl_cleavage_tnt.json \
  -o "$reaction_output/hcl-tnt.webp"
```

## Label a cofactor

Choose which bonds students need to follow. In
[hexokinase](../examples/reactions/glycolysis/01_hexokinase.json), the
alpha phosphate belongs to **AMP**. The bridge oxygen and both remaining
phosphates stay visible. In [GAPDH](../examples/reactions/glycolysis/06_gapdh.json),
**NAD** replaces just the cap, leaving the reactive ring in view.

```bash
gallery=examples/reactions/glycolysis
build/bin/ferrum reaction inspect "$gallery/01_hexokinase.json" --at-ms 0 --json
build/bin/ferrum reaction render "$gallery/01_hexokinase.json" --at-ms 0 \
  -o "$reaction_output/amp.svg"
build/bin/ferrum reaction render "$gallery/06_gapdh.json" --at-ms 3700 \
  -o "$reaction_output/nad.svg"
```

Compare `entities[0].anchor` in the first frame with the AMP drawing.
The atom `atp/p_alpha` still appears in `atoms` as phosphorus. To make a
similar abbreviation, choose the atom bonded to the visible structure as
the anchor. Add the rest of the connected group to `members`. Leave
`members` out for a single cap. See the [two JSON examples](REACTION_API.md#labeled-entities).

## Split a Haworth ring

The aldolase script uses six document-level atom highlights. Rounded gold
highlights (`#ffd580`) follow C1-C3 into DHAP. Rounded teal highlights
(`#86e0ca`) follow C4-C6 into GAP.
[04_aldolase.json](../examples/reactions/glycolysis/04_aldolase.json)

```bash
aldolase=examples/reactions/glycolysis/04_aldolase.json
build/bin/ferrum reaction validate "$aldolase"
for ms in 0 2219 2220 4739 4740 4840 5720; do
  build/bin/ferrum reaction render "$aldolase" --at-ms "$ms" \
    -o "$reaction_output/aldolase-$ms.svg"
done
build/bin/ferrum reaction inspect "$aldolase" --at-ms 4840 --json
```

At 2,220 ms the smooth O5-C2 break opens the ring and the surviving
Haworth edges return to ordinary strokes. The six-carbon chain remains
connected. At 4,740 ms the energetic C3-C4 break splits it into two
products. At 4,840 ms look for the C3-C4 pair with `blast` set to `tnt` in
`accents`. A compact burst marks O4-H4 breaking in the simplified net transfer
of H4 to C3. This transfer follows the ring opening. At 5,720 ms
each product still carries its three carbon highlights through the final
hold. [Haworth ring transitions](REACTION_API.md#haworth-ring-transitions)

## Follow glycolysis steps 4 and 5

Watch [all ten glycolysis reactions](galleries/GLYCOLYSIS_GALLERY.md) separately.
The [15-second example](../examples/reactions/glycolysis.json) follows both
halves through two steps. It starts with open-chain fructose 1,6-bisphosphate.
Gold follows C1 through C3 and teal follows C4
through C6. Aldolase cleavage gives dihydroxyacetone phosphate (DHAP) and
D-glyceraldehyde 3-phosphate (GAP). The gold DHAP becomes a second GAP.
These are net changes. The script omits enzyme-bound intermediates.

```bash
glycolysis=examples/reactions/glycolysis.json
build/bin/ferrum reaction validate "$glycolysis"
build/bin/ferrum reaction inspect "$glycolysis" --at-ms 6500 --json
build/bin/ferrum reaction animate "$glycolysis" -o "$reaction_output/glycolysis-steps.webp"
```

| Time | What to inspect |
| --- | --- |
| 2,000 ms | Red marks the C3-C4 bond before cleavage. |
| 5,000 ms | The two fragments have separated. The gold carbonyl is at C2. |
| 6,500 ms | The carbonyl moves toward C3 as the mapped hydrogens change partners. |
| 8,000 ms | The two products share the same configuration. |
| 14,000 ms | A half-turn of the teal product puts both GAPs in the same orientation. |

To reuse this pattern, name one atom in each fragment. In the cleavage step,
`"atoms":{"fragment":"sugar/c3"}` selects the connected part that stays with
C3. The H that changes partners moves separately. The next step needs only
the [product drawing](../examples/reactions/structures/two_gap.cdml) to
derive the chemical edits and route the transferring hydrogens. See
[fragment selection](REACTION_API.md#move-a-fragment) and
[stereo assignments](REACTION_API.md#stereochemistry).

## Use SMILES for a simple scene

Atom-map numbers carry identity across a SMILES transition. In this example
the mapped H remains a separate atom and moves around the oxygen.
Save the example as `"$reaction_output/pose.json"`.

```json
{
  "schema":"ferrum-reaction-v2",
  "initial":{"smiles":"[CH3:1][O:2][H:3]"},
  "steps":[{
    "duration_ms":1000,
    "paths":[{
      "atom":"smiles/3",
      "waypoints":[{"at_ms":500,"x":688,"y":294}]
    }]
  }]
}
```

Inspect the generated positions before changing a waypoint. The path must
leave room for the bond throughout the move.

```bash
build/bin/ferrum reaction inspect "$reaction_output/pose.json" --at-ms 0 --json
build/bin/ferrum reaction animate "$reaction_output/pose.json" -o "$reaction_output/pose.webp"
```

The CLI loads Ferrum's sealed chemistry bundle for SMILES. Rust callers provide their trusted chemistry engine through `ReactionSources::with_chemistry`. Use CDML when a hand-authored drawing, electron-pair marks, or a complex reaction mechanism is required.

### Rotate a steroid

This estradiol pose uses `[OH]` to show both hydroxyl hydrogens. The gold and
teal highlights track their oxygens. The fragment selector rotates all four
rings together and returns them to the starting pose. Save the JSON as
`"$reaction_output/estradiol.json"`.

```json
{
  "schema":"ferrum-reaction-v2",
  "initial":{"smiles":"C[C@]12CC[C@H]3[C@H]([C@@H]1CC[C@@H]2[OH])CCC4=C3C=CC(=C4)[OH]"},
  "highlights":[
    {"kind":"atom","atom":"smiles/11","color":"#ffd580"},
    {"kind":"atom","atom":"smiles/20","color":"#86e0ca"}
  ],
  "timing":{"fps":25,"end_hold_ms":600},
  "steps":[
    {"duration_ms":1200,"motions":[{
      "kind":"rotate_group","atoms":{"fragment":"smiles/1"},
      "center":{"x":640,"y":320},"degrees":12
    }]},
    {"duration_ms":600},
    {"duration_ms":1200,"motions":[{
      "kind":"rotate_group","atoms":{"fragment":"smiles/1"},
      "center":{"x":640,"y":320},"degrees":-12
    }]}
  ]
}
```

```bash
build/bin/ferrum reaction validate "$reaction_output/estradiol.json"
build/bin/ferrum reaction animate "$reaction_output/estradiol.json" -o "$reaction_output/estradiol.webp"
```

## Check a full animation

```bash
for reaction_input in examples/reactions/*.json; do
  build/bin/ferrum reaction validate "$reaction_input"
  build/bin/ferrum reaction animate "$reaction_input" \
    -o "$reaction_output/$(basename "${reaction_input%.json}").webp"
done
```

The Rust `reaction_gallery` example checks every study's initial and explicit
target CDML poses against the shared bond-to-label ranges before writing any
SVG, WebP or proof frames. It renders 13 CDML-backed studies, decodes their
WebPs and checks declared landmarks. A successful run writes
`output_reactions/summary.json` with artifact paths, sample times and decoded
frame counts. The staged CLI verifies `smiles_pose.json` with the native
chemistry adapter.

```bash
(cd packages/ferrum-rust && cargo run --release --locked -p ferrum-api \
  --example reaction_gallery -- ../../examples/reactions ../../output_reactions)
source source_me.sh && python3 tests/test_reaction_smiles_v2.py
```

The Rust `reaction_audit` example checks the initial and explicit target CDML
poses against the shared bond-to-label ranges and captures each playback sample.
Its `capture_summary.json` reports bond counts, minima and maxima by type and
the number of exempt Haworth edges. The Python animation audit checks painted
ink at every sample, including partial bonds and glyph-terminal alignment.

```bash
audit_output=$(mktemp -d /private/tmp/ferrum_reaction_audit.XXXXXX)
(cd packages/ferrum-rust && cargo run --release --locked -p ferrum-api \
  --example reaction_audit -- ../../examples/reactions "$audit_output/frames")
source source_me.sh && python3 -m measure_stack.reaction_animation_audit \
  --input-dir examples/reactions --capture-dir "$audit_output/frames" \
  --output-dir "$audit_output/ink"
```

The Rust capture skips inline SMILES sources. The Python audit uses the CLI
for those samples.

The audit accepts an omitted transition stroke only at exact zero extent. Every positive partial
stroke keeps both native glyph-facing terminals. Each half is at least 2.5 stroke widths long and
the center gap is at least one stroke width. The full native bond must be at least six stroke
widths long. Small frames can need more space to keep the round caps apart
on a diagonal. See the [clipping rules](REACTION_API.md#strict-bond-glyph-alignment).

## Inspect a split and join

In the top row, H-Cl compresses. By 720 ms a gap has opened at its center.
A red-orange burst appears at 750 ms as the stroke disappears. Below, an
ice-blue helix spans the gap between ammonia and the proton. It brightens as the
atoms approach and winds into the N-H stroke. The bond glints when it
connects at 1,250 ms. These cues highlight changing bonds and carry no
information about heat or reaction energy.

![H-Cl bursts apart above. A rotating blue helix tightens into the N-H bond below.](screenshots/reactions/reaction_bond_accents.webp)

Compare the [accent phases](REACTION_API.md#bond-accents) with the visible
strokes. At 500 ms the association frame already has a `gather` accent
and its `bonds` array is empty. The graph changes at 750 ms. At 1,000 ms
the two ends of the stroke grow through the coil. At 1,250 ms the stroke
is complete and `snap` starts with `progress` zero.

```bash
build/bin/ferrum reaction inspect examples/reactions/hcl_cleavage.json --at-ms 805 --json
build/bin/ferrum reaction inspect examples/reactions/association.json --at-ms 500 --json
build/bin/ferrum reaction inspect examples/reactions/association.json --at-ms 1000 --json
build/bin/ferrum reaction inspect examples/reactions/association.json --at-ms 1250 --json
build/bin/ferrum reaction render examples/reactions/hcl_cleavage.json --at-ms 720 \
  -o "$reaction_output/hcl-split.svg"
build/bin/ferrum reaction render examples/reactions/hcl_cleavage.json --at-ms 805 \
  -o "$reaction_output/hcl-burst.svg"
build/bin/ferrum reaction render examples/reactions/association.json --at-ms 500 \
  -o "$reaction_output/association-approach.svg"
build/bin/ferrum reaction render examples/reactions/association.json --at-ms 1000 \
  -o "$reaction_output/association-join.svg"
build/bin/ferrum reaction render examples/reactions/association.json --at-ms 1250 \
  -o "$reaction_output/association-snap.svg"
```

## Use an external Rust consumer

The [Rust consumer](../examples/reactions/rust_consumer/Cargo.toml) resolves CDML from a `BTreeMap`, prepares an animation, samples a midpoint, and renders an artifact. The [Python consumer](../examples/reactions/python_consumer.py) drives the CLI using files beside its animation JSON.

```bash
cargo run --locked --manifest-path examples/reactions/rust_consumer/Cargo.toml \
  -- "$reaction_output/rust"
source source_me.sh && python3 examples/reactions/python_consumer.py \
  --ferrum build/bin/ferrum --output-dir "$reaction_output/python"
```

Keep the JSON, source drawings, inspection report, and decoded stills together whenever an animation becomes teaching material.
