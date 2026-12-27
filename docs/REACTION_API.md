# Reaction animation API

Ferrum reaction animation prepares chemical keyframes, derives their structural changes, and samples a fixed-canvas animated scene. The same Rust preparation code serves the CLI, protocol, SVG and PNG stills, and looping lossless WebP.

Reaction JSON uses `ferrum-reaction-v2`. It references CDML drawings by filename. It never embeds CDML text. A structure can instead be an inline SMILES string when a trusted chemistry engine is available.

See [REACTION_COOKBOOK.md](REACTION_COOKBOOK.md) for runnable examples.

## Rust quick start

The Rust API receives an owned document plus a caller-owned source resolver. This keeps filesystem
policy at the application boundary and lets an application resolve drawings from a package,
database, or memory. This example reads [HCl cleavage](../examples/reactions/hcl_cleavage.json)
from a checkout next to your Rust project. Run it from your project's root.

```toml
[dependencies]
ferrum-api = { path = "../ferrum-chemical-forge/packages/ferrum-rust/crates/api" }
serde_json = "1"
```

```rust
use std::{collections::BTreeMap, error::Error, fs, path::Path};

use ferrum_api::reaction::{
    ReactionDocument, ReactionSources, inspect_reaction, prepare_reaction,
    render_reaction_svg, sample_reaction,
};

fn main() -> Result<(), Box<dyn Error>> {
    let examples = Path::new("../ferrum-chemical-forge/examples/reactions");
    let json = fs::read(examples.join("hcl_cleavage.json"))?;
    let input: ReactionDocument = serde_json::from_slice(&json)?;
    let mut sources = BTreeMap::new();
    for name in ["structures/hcl_cleavage.cdml", "structures/hcl_cleavage_product.cdml"] {
        sources.insert(name.to_owned(), fs::read_to_string(examples.join(name))?);
    }
    let prepared = prepare_reaction(input, &ReactionSources::new(&sources))?;
    println!("{} ms", inspect_reaction(&prepared).duration_ms);
    let split = sample_reaction(&prepared, 360)?;
    fs::write("frame.svg", render_reaction_svg(&split)?)?;
    Ok(())
}
```

Pass `.with_chemistry(&engine)` to `ReactionSources` when a script uses SMILES. The supplied `ChemEngine` must provide the hydrogen-preserving SMILES capability. SMILES sources have generated two-dimensional coordinates, stable IDs from atom-map numbers, and no implicit external file access.

## Public operations

| Function | Result |
| --- | --- |
| `reaction_schema` | The generated V2 JSON Schema |
| `prepare_reaction` | Validated keyframes and deterministic trajectories |
| `validate_reaction` | Geometry admission at every export timestamp |
| `inspect_reaction` | Keyframes, changes, timing, and choreography facts |
| `sample_reaction` | One frame at any valid millisecond |
| `render_reaction_svg`, `render_reaction_rgba`, `render_reaction_png` | One admitted frame |
| `encode_reaction_webp` | One complete lossless infinite-loop animation |

`PreparedReaction::endpoints()` holds the initial keyframe and each committed endpoint. `sample_reaction` exposes moving atoms, active overlays, and transitional bond facts. Reuse a prepared reaction to render many timestamps. Prepare a fresh one after changing the input or source text.

## Structure sources and identity

Each endpoint has exactly one source.

```json
{"cdml_file":"structures/hcl_cleavage.cdml"}
```

```json
{"smiles":"[CH3:1][O:2][H:3]"}
```

CDML names are nonblank relative `.cdml` paths. Parent traversal, absolute paths, raw XML, and unsupported file kinds are rejected by the resolver boundary. The CLI resolves names from the animation's directory, or `--base-dir` for standard input. Rust callers decide how a safe logical name becomes owned text.

CDML atoms use `molecule_id/atom_id`. Reused local atom IDs in separate molecules remain unambiguous. A SMILES source uses `smiles/<atom-map-number>` when every atom has a map number. It uses deterministic source-order IDs only for a standalone pose animation. A transition involving unmapped SMILES requires a complete `atom_map`.

Ferrum requires a complete one-to-one correspondence across structural keyframes. It preserves
element, isotope, and explicit individually mapped hydrogen identity. Formal charges may change
when the complete step conserves total formal charge and the resulting valences are supported.
Ferrum rejects ambiguous, incomplete, duplicate, or chemically incompatible correspondence.

## Authoring a transition

This variation uses the same two HCl drawings with a longer step and a
waypoint for the hydrogen. The [cookbook](REACTION_COOKBOOK.md#start-with-a-target-transition)
shows how to resolve the files from the CLI.

```json
{
  "schema":"ferrum-reaction-v2",
  "initial":{"cdml_file":"structures/hcl_cleavage.cdml"},
  "steps":[
    {
      "duration_ms":2400,
      "to":{"cdml_file":"structures/hcl_cleavage_product.cdml"},
      "animation":{"style":"energetic","intensity":0.8,"commit_ms":1200},
      "paths":[{
        "atom":"hcl/hydrogen",
        "waypoints":[{"at_ms":900,"x":538,"y":276}]
      }]
    }
  ]
}
```

A target structure supplies both the product chemistry and its intended endpoint positions. Ferrum derives broken, formed, and order-changed bonds plus formal-charge changes. It registers conserved fragments, then interpolates translation, rotation, and residual deformation. Authored paths override generated positions at their timestamps. Existing `edits` and `motions` remain available for an explicit mechanism or a position-only interval. One step cannot combine a target with competing explicit graph edits or motions.

`style` accepts `auto`, `energetic`, `smooth`, and `instant`. `auto` is the default. Preparation
resolves it to `energetic` when the step changes chemistry and to `smooth` for position-only
motion. `intensity` is finite from 0 through 1. The default commit is the transition midpoint.
`instant` keeps the exact initial frame until the endpoint, commits there, and refuses paths,
motions, or an earlier `commit_ms`. A non-instant chemical transition needs a commit strictly
inside its interval.

An energetic break builds tension, splits the rendered stroke at its center, recoils bounded
fragments, and settles. Formation approaches, grows inward from both clipped ends, connects,
and settles. During a change between a single and a multiple bond, one centered stroke
remains until the parallel lanes can leave a full stroke width of background between them.
Double-to-triple changes grow or retract the center lane. Chemistry stays discrete throughout.

## Chemical profile, arrows, and highlights

The supported reaction profile covers planar direct-root CDML molecules with normal single, double, and triple bonds. It retains isotope, formal-charge, attached-hydrogen, and electron-pair facts. Styled and aromatic bonds, compact groups, disconnected drawing labels, radicals, stereochemical SMILES, and unsupported reactive valences are refused.

Explicit edits keep total formal charge and persistent atom identity. A proton transfer needs an individually identified H atom. Attached-hydrogen counts describe a label and do not create a transferable atom.

Electron arrows use the moving atom or bond anchors and must account for a step's explicit chemistry. Named electron-pair marks cannot be spent twice. Transient arrows without chemistry still require valid donor capacity. Highlights and arrows appear only while their targets are meaningful in the sampled state.

## Strict bond-glyph alignment

During preparation, Ferrum chooses one side for each attached hydrogen group across
all playback samples. It combines the allowed side pairs and spacing costs by stable
atom ID, so two moving groups can resolve a conflict together. If no single assignment
works throughout playback, preparation reports a rendering error. Change the positions
or waypoints to make space. No placement settings are required in the animation JSON.

The sampled frame's `hydrogen_side` is `left` or `right` when a common baseline
position is available. If both sides are blocked across the sequence, Ferrum
tries `above` and `below`. A C-NH-C group can keep H below N through cleavage
even when the final drawing has room beside N. The H stays at full size and
the element remains the bond anchor.

For direct Rust scene rendering, call `ferrum_render::ReactionHydrogenLayout::default()`,
call `observe(&scene)` on each sample, then call `solve()` once. Copy the resulting
side for each ID to `ReactionSceneAtom::hydrogen_side` before rendering. A side supplied
at observation time constrains that ID across the sequence. The single-scene helper
`reaction_hydrogen_sides` reports the selected side first and tests the opposite
side on that axis with the other groups held still.

Every visible bond terminal comes from Ferrum's native glyph-clipping calculation. A partial
breaking or forming stroke may open only at its center. Its terminal remains clipped to the same
actual label outline used by a complete bond. Ferrum omits a transition stroke only at exact zero
extent. Every positive partial bond keeps both clipped terminals. Each half is at least 2.5 stroke
widths long and the center gap is at least one stroke width. The native bond must therefore span at
least six stroke widths from glyph-facing tip to glyph-facing tip. Ferrum refuses a bond too short
to meet those conditions, which prevents a detached dot from being drawn.

The acceptance audit checks every sampled frame. It separately measures both glyph-facing ends
and the intentional middle gap. It rejects label collisions, terminal detachment, off-axis
segments, incomplete stroke coverage, hydrogen baseline drift, and a full-label collision. The
existing static thresholds remain in force for every completed bond.

Atkinson Hyperlegible Next Regular provides molecule labels as bundled outlines. A viewer does not need that font installed.

The default stroke is 1/12 of the atom font size. The ordinary face-on gap is 0.10 em.
For example, at 640 by 320 the 20 px font gives a 1.67 px stroke and a nominal 2 px
gap. Both double at 1280 by 640. Measured gaps vary with the outline, angle, decorations
and raster sampling. See [the measurement guide](GLYPH_BOND_MEASUREMENT.md).

## Timing, output, and limits

The default canvas is 1280 by 640 with an opaque white background. Coordinates are pixels, with x increasing rightward and y downward. Default playback is 25 fps followed by a 1,000 ms final hold.

The export schedule contains regular frame-grid times, every step boundary, every authored waypoint, and each choreography landmark. This preserves a short split, connection, or settling event. WebP loops continuously. SVG, PNG, RGBA, and WebP all use the same sampled frame and native renderer.

The current limits include 4,096 pixels per canvas axis, 60 fps, 60,000 ms final hold, 512 steps, 1,024 atoms, 3,072 bonds, 3,600 unique sample times, 512 million total sampled pixels, and 64 MiB output artifacts. The generated schema and validation diagnostic are authoritative when a limit changes.

## Errors and protocol

`ReactionError::Invalid` reports invalid source, identity, chemistry, timing, or geometry input. `ReactionError::Render` reports a sampled scene that cannot satisfy the native drawing rules. `ReactionError::Encode` reports failed or oversized output.

The operation protocol offers `reaction.validate.v2` and `reaction.inspect.v2`. Its default
executor deliberately has no filesystem resolver. A protocol caller supplies a trusted
out-of-band reaction resolver when a CDML reference is intended. Protocol JSON carries logical
source names only. It carries neither source bytes nor native handles.

Use the generated schema for shape checking. Use Ferrum preparation for source, chemistry, correspondence, timing, and rendering admission. Decode produced artifacts independently when an application depends on their pixels or playback timing.
