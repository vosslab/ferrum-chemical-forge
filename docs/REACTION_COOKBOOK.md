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
    "duration_ms":2400,
    "to":{"cdml_file":"structures/hcl_cleavage_product.cdml"}
  }]
}
```

Read the JSON on standard input so the filenames resolve under `examples/reactions`.

```bash
build/bin/ferrum reaction animate - --base-dir examples/reactions \
  -o "$reaction_output/cleavage.webp" < "$reaction_output/cleavage.json"
```

Ferrum uses stable CDML atom IDs to derive the chemical difference and movement. Use the same molecule and atom IDs in both drawings when possible. Supply `atom_map` when the target has deliberately different IDs. Keep mapped H atoms explicit for proton transfer.

## Direct the choreography

`auto` is the default choreography style. Ferrum resolves it to energetic choreography for a
chemical change and to smooth interpolation for position-only motion. Energetic motion makes a
breaking bond tense, split, and recoil before the chemical commit. A forming bond approaches,
grows inward from both glyph-aligned tips, connects, and settles. The model retains exact initial
and final positions.

Replace the single step in `cleavage.json` with this object to bend the
hydrogen's path. Use a new output name when rendering the second animation.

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

## Check a full animation

```bash
for reaction_input in examples/reactions/*.json; do
  build/bin/ferrum reaction validate "$reaction_input"
  build/bin/ferrum reaction animate "$reaction_input" \
    -o "$reaction_output/$(basename "${reaction_input%.json}").webp"
done
```

The Rust example renders 12 CDML-backed studies, decodes their WebPs, and checks declared
landmarks. A successful run writes `output_reactions/summary.json` with artifact paths,
sample times and decoded frame counts. The staged CLI verifies `smiles_pose.json` with
the native chemistry adapter.

```bash
(cd packages/ferrum-rust && cargo run --release --locked -p ferrum-api \
  --example reaction_gallery -- ../../examples/reactions ../../output_reactions)
source source_me.sh && python3 tests/test_reaction_smiles_v2.py
```

The animation audit measures ink at every sample, including partial bonds, and fails
on any glyph-terminal alignment violation.

```bash
audit_output=$(mktemp -d /private/tmp/ferrum_reaction_audit.XXXXXX)
source source_me.sh && python3 -m measure_stack.reaction_animation_audit \
  --input-dir examples/reactions --output-dir "$audit_output"
```

The audit accepts an omitted transition stroke only at exact zero extent. Every positive partial
stroke keeps both native glyph-facing terminals. Each half is at least 2.5 stroke widths long and
the center gap is at least one stroke width. The full native bond must be at least six stroke
widths long. Ferrum refuses a bond that cannot meet those limits.

## Inspect a split and join

The compact examples expose useful visual checkpoints. At 360 ms, the H-Cl cleavage is an active
center split. At 1080 ms, the association example is an active connection growing from both
clipped ends.

```bash
build/bin/ferrum reaction render examples/reactions/hcl_cleavage.json --at-ms 360 \
  -o "$reaction_output/hcl-split.svg"
build/bin/ferrum reaction render examples/reactions/association.json --at-ms 1080 \
  -o "$reaction_output/association-join.svg"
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
