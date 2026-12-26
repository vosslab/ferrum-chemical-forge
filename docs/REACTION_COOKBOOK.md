# Reaction animation cookbook

Build the local CLI first. Commands below run from the checkout root.

## Render an animation

```bash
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
build/bin/ferrum reaction validate - --base-dir examples/reactions < animation.json
```

Use `inspect --at-ms` to see the sampled frame. It reports positions, active overlays, and partial-bond transition facts. Use `inspect --json` without a time to inspect committed chemical keyframes.

## Start with a target transition

Create separate source drawings.

```text
my-reaction/
  animation.json
  structures/
    reactants.cdml
    products.cdml
```

Use the target as a step endpoint.

```json
{
  "schema":"ferrum-reaction-v2",
  "initial":{"cdml_file":"structures/reactants.cdml"},
  "steps":[{
    "duration_ms":2400,
    "to":{"cdml_file":"structures/products.cdml"}
  }]
}
```

Ferrum uses stable CDML atom IDs to derive the chemical difference and movement. Use the same molecule and atom IDs in both drawings when possible. Supply `atom_map` when the target has deliberately different IDs. Keep mapped H atoms explicit for proton transfer.

## Direct the choreography

`auto` is the default choreography style. Ferrum resolves it to energetic choreography for a
chemical change and to smooth interpolation for position-only motion. Energetic motion makes a
breaking bond tense, split, and recoil before the chemical commit. A forming bond approaches,
grows inward from both glyph-aligned tips, connects, and settles. The model retains exact initial
and final positions.

```json
{
  "duration_ms":2400,
  "to":{"cdml_file":"structures/products.cdml"},
  "animation":{"style":"energetic","intensity":0.8,"commit_ms":1200},
  "paths":[{
    "atom":"acid/proton",
    "waypoints":[{"at_ms":900,"x":620,"y":240}]
  }]
}
```

Choose `smooth` for a change that benefits from quiet motion. Choose `instant` when a deliberate
cut is clearer. An instant step has no path or motion override and commits only at its endpoint.
Keep an energetic commit inside the step. Use intermediate target drawings for multistep
mechanisms.

## Use SMILES for a simple scene

SMILES is convenient for a generated pose. Atom-map numbers carry identity across a SMILES transition. Explicit mapped H remains an atom.

```json
{
  "schema":"ferrum-reaction-v2",
  "initial":{"smiles":"[CH3:1][O:2][H:3]"},
  "steps":[{
    "duration_ms":1000,
    "paths":[{
      "atom":"smiles/3",
      "waypoints":[{"at_ms":500,"x":640,"y":280}]
    }]
  }]
}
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

The gallery program renders the 12 CDML-backed examples, decodes their WebPs, and checks declared
landmarks. It deliberately leaves `smiles_pose.json` to the staged CLI smoke because the public
Rust gallery does not select a native chemistry adapter.

```bash
(cd packages/ferrum-rust && cargo run --release --locked -p ferrum-api \
  --example reaction_gallery -- ../../examples/reactions ../../output_reactions)
source source_me.sh && python3 tests/test_reaction_smiles_v2.py
```

Run the opt-in animation audit after the gallery. It measures the drawn pixels at every sample, including partial bonds, and fails on any glyph-terminal alignment violation.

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
cargo run --manifest-path examples/reactions/rust_consumer/Cargo.toml
source source_me.sh && python3 examples/reactions/python_consumer.py \
  --ferrum build/bin/ferrum --output-dir tests/_temp/reaction_consumer/python
```

Keep the JSON, source drawings, inspection report, and decoded stills together whenever an animation becomes teaching material.
