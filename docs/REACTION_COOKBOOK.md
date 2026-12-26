# Reaction animation cookbook

Build the local CLI as described in [INSTALL.md](INSTALL.md). Run these commands from the
Ferrum checkout root. Use [REACTION_API.md](REACTION_API.md) for the Rust API and the
details of authoring a reaction script.

## Render your first animation

The ethanol example shows the drawing, highlights its oxygen, then returns to the unhighlighted
drawing for the final hold. The halo is visible from 1000 ms through 3239 ms.
[highlight_oxygen.json](../examples/reactions/highlight_oxygen.json)

```bash
mkdir -p output
reaction_output=$(mktemp -d output/reactions.XXXXXX)
reaction_input=examples/reactions/highlight_oxygen.json

build/bin/ferrum reaction schema > "$reaction_output/schema.json"
build/bin/ferrum reaction validate "$reaction_input"
build/bin/ferrum reaction inspect "$reaction_input" --json > "$reaction_output/inspection.json"
build/bin/ferrum reaction render "$reaction_input" --at-ms 0 -o "$reaction_output/start.svg"
build/bin/ferrum reaction render "$reaction_input" --at-ms 1500 -o "$reaction_output/halo.png"
build/bin/ferrum reaction animate "$reaction_input" -o "$reaction_output/ethanol.webp"
```

Open `start.svg` and `halo.png` to compare the same pose without and with the halo. Play
`ethanol.webp` in a viewer that supports animated WebP. The inspection should show no bond or charge
changes and a total duration of 4240 ms, including the 1000 ms final hold.
If `webpmux` is available, run `webpmux -info "$reaction_output/ethanol.webp"` to check the
1280 x 640 canvas, loop count of zero, and frame delays that add up to 4240 ms.

To author a variant, copy the JSON file to a new path. In its second step, change the atom selector
or halo color, validate the saved file, then render at 1500 ms again. To start with your own drawing,
replace the `document` string with CDML text serialized as a JSON string and supply selectors for
the new molecule and atom IDs. Begin with a preview of frame zero to check the starting geometry.

## Build up the sequence

The bundled scripts progress from one visual change to a detailed mechanism. Each script contains
its starting CDML. Read the fields for the capability you want to reuse.

| Input | What to examine |
| --- | --- |
| [highlight_carbonyl.json](../examples/reactions/highlight_carbonyl.json) | Atom and bond halos on an acetaldehyde carbonyl. Compare their selectors and timing. |
| [rigid_water_motion.json](../examples/reactions/rigid_water_motion.json) | Move the O and two mapped H atoms by the same displacement, then rotate them about a fixed center in a separate step. |
| [proton_transfer.json](../examples/reactions/proton_transfer.json) | Move an individually identified H from hydronium to methoxide. Compare the donor and acceptor bonds and charges before and after the commit. |
| [bond_order_change.json](../examples/reactions/bond_order_change.json) | Replace the C=C double bond with a single bond while breaking H-H and forming both C-H bonds in one step. |
| [carbonyl_hydration.json](../examples/reactions/carbonyl_hydration.json) | Follow acid-catalyzed hydration of acetaldehyde. Protonation, water addition, and deprotonation each have paired arrows. |
| [hemiacetal.json](../examples/reactions/hemiacetal.json) | Follow acetaldehyde and methanol to a hemiacetal through authored changes in connectivity, atom positions, and charge. |
| [enolase.json](../examples/reactions/enolase.json) | Follow the net change from 2-phosphoglycerate to phosphoenolpyruvate and water with mapped atoms and explicit bond edits. |

For carbonyl hydration, inspect the committed states and render just before and at the first
chemical change. In this script the first proton transfer commits at 3840 ms. Before it, the
arrow pair shows the carbonyl oxygen donating to the forming O-H bond and the donor O-H bond
returning a pair to its oxygen. At 3840 ms, the transferred H keeps its `acid/transferred_hydrogen`
ID and is bonded to `acetaldehyde/carbonyl_oxygen`.

```bash
reaction_input=examples/reactions/carbonyl_hydration.json
build/bin/ferrum reaction inspect "$reaction_input" --json > "$reaction_output/hydration.json"
build/bin/ferrum reaction render "$reaction_input" --at-ms 3839 -o "$reaction_output/transfer.svg"
build/bin/ferrum reaction render "$reaction_input" --at-ms 3840 -o "$reaction_output/committed.svg"
build/bin/ferrum reaction animate "$reaction_input" -o "$reaction_output/hydration.webp"
```

When authoring a multistep mechanism, check each step independently. First inspect the starting
bonds and charges for that step. Add the simultaneous edits and compare the committed state to
your expected product. Then add motion and arrows and render both during the step and at its
endpoint. Use a separate approach step when you want to move an intact molecule before a
bond change.

## Verify all bundled scripts

From the checkout root, use a fresh output directory to validate, inspect, and animate every
bundled script. All eight should produce inspectable JSON and playable WebP files.

```bash
mkdir -p output
reaction_output=$(mktemp -d output/reactions.XXXXXX)
(
  set -e
  for reaction_input in examples/reactions/*.json; do
    reaction_name=${reaction_input##*/}
    reaction_name=${reaction_name%.json}
    build/bin/ferrum reaction validate "$reaction_input"
    build/bin/ferrum reaction inspect "$reaction_input" --json \
      > "$reaction_output/$reaction_name.json"
    build/bin/ferrum reaction animate "$reaction_input" \
      -o "$reaction_output/$reaction_name.webp"
  done
)
```

A failed command prints a diagnostic. Review the first failure before running the remaining
scripts. Keep the source JSON and inspection with any decoded stills or animation you use
to check structure or timing.

## Try the standalone consumers

The [rust_consumer/Cargo.toml](../examples/reactions/rust_consumer/Cargo.toml) example creates
a reaction in Rust. The [python_consumer.py](../examples/reactions/python_consumer.py) example
passes JSON to the CLI with `subprocess`. Both translate the same methanol molecule with an
oxygen halo, check the resulting endpoints, and exercise a rejected selector.

```bash
mkdir -p tests/_temp/rust_consumer
cp -R examples/reactions/rust_consumer/. tests/_temp/rust_consumer/
cargo run --manifest-path tests/_temp/rust_consumer/Cargo.toml \
  -- tests/_temp/reaction_consumer/rust
source source_me.sh && python3 examples/reactions/python_consumer.py \
  --ferrum build/bin/ferrum --output-dir tests/_temp/reaction_consumer/python
```

The copy keeps Cargo's generated lockfile and build files in the disposable test directory.
The Python example uses the checkout's Python 3.12 environment.
