# Reaction animation API

Ferrum reaction animation prepares chemical keyframes, derives their structural changes, and samples a fixed-canvas animated scene. The same Rust preparation code serves the CLI, protocol, SVG and PNG stills, and looping lossless WebP.

Reaction JSON uses `ferrum-reaction-v2`. It references CDML drawings by filename. It never embeds CDML text. A structure can instead be an inline SMILES string when a trusted chemistry engine is available.

See [REACTION_COOKBOOK.md](REACTION_COOKBOOK.md) for runnable examples.

## Choosing a visual cue

| Goal | Where to author it | What a sampled frame contains |
| --- | --- | --- |
| [Name a molecule](#molecule-names) | Document or step `molecule_names` | The active name plaques in `molecule_names` |
| [Show AMP or NAD](#labeled-entities) | Document `entities` | `entities` alongside the original atoms and bonds |
| [Emphasize a break or join](#bond-accents) | Step `animation.style`, `animation.intensity` and `animation.blast` | Generated `accents` and separate stroke `transitions` |
| [Follow individual atoms](#highlight-scope-and-color) | Document or step `highlights` with `kind: "atom"` | Atom ID and color in `highlights` |
| [Track a colored fragment](#moving-color-regions) | Document or step `highlights` with `kind: "region"` | Anchor ID and relative vertices in `highlights` |
| [Split a ring in place](#haworth-ring-transitions) | CDML ring edges and a step with `edits` or `to` | Depth on `bonds[].haworth` and stroke progress in `transitions` |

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
use std::{error::Error, fs, path::Path};

use ferrum_api::reaction::{
    ReactionDocument, ReactionError, ReactionSources, inspect_reaction, prepare_reaction,
    render_reaction_svg, sample_reaction,
};

fn main() -> Result<(), Box<dyn Error>> {
    let examples = Path::new("../ferrum-chemical-forge/examples/reactions");
    let json = fs::read(examples.join("hcl_cleavage.json"))?;
    let input: ReactionDocument = serde_json::from_slice(&json)?;
    let read = |name: &str| {
        fs::read_to_string(examples.join(name))
            .map_err(|error| ReactionError::Invalid(format!("{name}: {error}")))
    };
    let prepared = prepare_reaction(input, &ReactionSources::new(&read))?;
    println!("{} ms", inspect_reaction(&prepared).duration_ms);
    let split = sample_reaction(&prepared, 720)?;
    fs::write("frame.svg", render_reaction_svg(&split)?)?;
    Ok(())
}
```

The resolver runs once per distinct CDML filename during preparation. A
`BTreeMap<String, String>` also works as a resolver for in-memory drawings.
`ReactionDocument::structures()` visits the initial source and each target in
order. Pass `.with_chemistry(&engine)` to `ReactionSources` for SMILES. The
engine must support hydrogen-preserving input and, for aromatic rings, Kekule
bond assignment.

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

`PreparedReaction::endpoints()` holds the initial keyframe and each committed
endpoint. Iterate over `prepared.sample_times_ms()` to use the export timeline
in a caller's own renderer. Each `sample_reaction` result exposes moving atoms,
stereo assignments, overlays and bond transitions. Reuse the prepared reaction
until the input or its sources change.

### Reading a sampled frame

`inspect_reaction` and `reaction inspect --json` return a timeline. Read
`initial` and `steps[i].state` for endpoint graphs. Read `highlights` and
`steps[i].highlights` for the two sets of authored overlays. Read
`initial.molecule_names` and `steps[i].state.molecule_names` for the active
names at each endpoint. The report's
`steps[i].commit_ms` is measured from the start of the animation. The input
`steps[i].animation.commit_ms` is measured from the start of that step.

Use `sample_reaction(&prepared, at_ms)` or `reaction inspect --at-ms` for the
pose at an absolute time. Read `atoms` and `bonds` for chemical identity,
charge and connectivity. The required `label_size` field gives the animation's
atom-label font size in points. Use `transitions` for partial strokes and `accents`
for emphasis. A transition uses order zero on the absent side of a break or
join. Its `progress` measures the change from `from_order` to `to_order`.
An accent has its own phase clock. Frame JSON omits empty `entities`,
`molecule_names`, `transitions` and `accents` arrays. Treat missing arrays as empty.

For Rust struct literals, supply `ReactionFrame::label_size` in points and
initialize `ReactionDocument::entities`, `ReactionDocument::molecule_names`,
`ReactionFrame::entities`, `ReactionFrame::molecule_names` and
`ReactionFrame::accents` with `Vec::new()` when unused. Set
`ReactionStep::molecule_names` to `None` to retain the current names.
Use `BlastStyle::Burst` in `Animation` and `BondAccent` literals for the
default effect.
Exhaustive matches on `Highlight` must handle `Highlight::Region`.
Existing V2 scripts can omit all presentation settings.

### Bond-to-label ratio

The bond-to-label ratio divides the distance between atom centers by the
atom-label font size. Preparation pools bond lengths from the initial drawing
and each explicit `to` drawing, counting each occurrence. It uses positive
lengths between non-hydrogen atoms and excludes marked Haworth ring edges.
If only positive covalent bond lengths to H remain, it divides each by 0.75
to get the equivalent non-hydrogen bond length. Half the median of the
resulting lengths is the label size in points. A 24-point median gives
12-point labels.

`PreparedReaction::label_size()` returns this value. Every frame uses it,
including edit-only and motion-only steps. The canvas determines how inline
SMILES drawings are placed. For a reaction with no eligible bonds, the
label size is the smaller of canvas width divided by 32 and canvas height
divided by 16.

The ratio is a goal for static drawings. For scripts that use only CDML
sources, `reaction_audit` checks each eligible bond in the authored initial
and explicit target poses as static drawings. Bonds between non-hydrogen atoms
have a goal range of 1.6 to 2.4 and covalent bonds to H have a goal range of
1.2 to 1.8. Motion lengths are free to vary. Throughout playback, the label
size stays fixed while alignment checks measure painted ink and stroke
clearance. The CLI supplies the chemistry runtime for
auditing playback in scripts with inline SMILES. See
[the audit recipe](REACTION_COOKBOOK.md#check-a-full-animation).

### Standardize CDML poses

`ferrum_api::reaction::standardize_reaction_pose(cdml, canvas, bond_length)`
returns positions in points keyed by `molecule_id/atom_id`. It places marked
Haworth rings on Ferrum's five- or six-membered templates with the original
ring center and the thick edge at the bottom. If the foreground is above
the ring oxygen, Ferrum turns the ring and all its branches together by
180 degrees to preserve the relative faces. The API scales pendant branches
and free acyclic components at the requested heavy-atom bond length.
Explicit bonds to hydrogen take 75 percent of that length. Ordinary cyclic cores and the
chains connecting them retain their shape. Free acyclic components retain
their centers.

Ordinary branches keep their directions relative to the ring. Ferrum checks
the saved coordinates against the canvas. It rejects placements that would
superimpose previously distinct atoms or require changing an authored stereo mark.

Use the returned positions to update the CDML as an authoring step. Preparation
and playback read the saved poses and let bond lengths vary during motion.
Resample the reaction after updating its sources, especially where the script
contains explicit motions or waypoints. See
[DEVEL_README.md](../devel/DEVEL_README.md#standardize-a-reaction-pose).

## Structure sources and identity

The `initial` drawing and each optional `to` drawing use exactly one source.
Steps with explicit edits or motion alone start from the preceding state.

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

### Labeled entities

Use the optional top-level `entities` array to draw a bold abbreviation at a
persistent atom. In [GAPDH](../examples/reactions/glycolysis/06_gapdh.json),
the label replaces a methyl cap. The nicotinamide ring, amide and transferred
hydrogen stay visible.

```json
{"entities": [{"label": "NAD", "anchor": "reaction/methyl"}]}
```

To abbreviate a connected group, list its other atoms in `members`.
[Hexokinase](../examples/reactions/glycolysis/01_hexokinase.json) includes
the alpha phosphate in **AMP** and draws the two remaining phosphates of ATP.

```json
{
  "entities": [
    {
      "label": "AMP",
      "anchor": "atp/p_alpha",
      "members": [
        "atp/o_alpha_double", "atp/o_alpha_acid", "atp/o5_prime", "atp/methyl_cap"
      ]
    }
  ]
}
```

Each `ReactionEntity` applies to the entire document. Use the persistent IDs
from the initial drawing, including when a target uses an `atom_map`.
If a terminal abbreviation has a consistently side-facing bond, Ferrum
anchors the facing letter throughout playback. The other letters read
along the same baseline. Vertical, multiple, or conflicting approaches
use a centered label. A sampled anchor atom may report
`entity_attachment` as `first`, `last`, or `center`.

| Field | Rule |
| --- | --- |
| `label` | Required. Start with an ASCII letter. Use up to 12 ASCII letters, digits or hyphens in total. |
| `anchor` | Required. This visible atom positions the label and carries every external bond. |
| `members` | Optional. List additional atoms once each. Omit the anchor. The default is an empty list. |

At each endpoint the group must be connected. Each atom can belong to only
one group. Keep the reacting atoms outside the group if students need to
see them. Attach arrows and halos to visible atoms or bonds. Anchor each
region to a visible atom.
Rendering rejects references to hidden members and hides accents on internal bonds.

The renderer clips external bonds to the lettering, hides internal bonds,
isotope numbers and attached hydrogen counts, and adds the group's total
formal charge as a superscript. For example, keep the positive charge on
the visible nicotinamide nitrogen in GAPDH and use the plain label `NAD`.

The sampled graph retains the source atoms for mapping, motion and chemistry
checks. These teaching examples keep methyl caps in the CDML. Formula and
charge calculations use those source atoms. Ferrum does not infer a full
cofactor from its abbreviation. See the [cofactor recipe](REACTION_COOKBOOK.md#label-a-cofactor).

### Molecule names

Use `molecule_names` to place molecule names beneath or beside the drawing.
These name plaques occupy fixed canvas positions. Bonded abbreviations such
as AMP and NAD use [labeled entities](#labeled-entities), which attach to the
chemical graph and carry external bonds.

The optional document array sets the initial names.

```json
{
  "molecule_names": [
    {"text": "Glucose 6-phosphate", "x": 480, "y": 590, "size": 18}
  ]
}
```

An optional step array replaces the complete active set at that step's
`animation.commit_ms`. Omitting the array keeps the current set through the
step and subsequent steps. An empty array clears the names at the commit.
Names persist through the final hold. A position-only step uses its commit
time for the same replacement behavior.

```json
{
  "molecule_names": [
    {"text": "Fructose 6-phosphate", "x": 480, "y": 590, "size": 18}
  ]
}
```

Each entry is a `ReactionMoleculeName` in the Rust API. The renderer uses
the same bold Atkinson Hyperlegible Next outlines for SVG, PNG, RGBA and WebP.

| Field | Rule |
| --- | --- |
| `text` | Required. Nonblank single-line text with no control characters. Use glyphs supported by the bundled bold face. U+207A renders as a raised plus, as in NAD&#x207A;. |
| `x` | Required. Horizontal center in canvas points, from 0 through canvas width. |
| `y` | Required. Text baseline in canvas points, from 0 through canvas height. |
| `size` | Required. Positive finite font size in points. |
| `color` | Optional. Opaque `#rgb` or `#rrggbb`, default `#172e42`. |

Each set accepts up to 256 names. Keep the full rendered lettering within
the canvas and clear of molecular ink. Names describe the authored state
without changing atoms, bonds, formula or stereochemistry. Sampled frames
contain the active set at the requested millisecond.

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
motion. `intensity` is finite from 0 through 1 and defaults to 1. The default commit is the transition midpoint.
`instant` keeps the exact initial frame until the endpoint, commits there, and refuses paths,
motions, or an earlier `commit_ms`. A non-instant chemical transition needs a commit strictly
inside its interval.

An energetic break pulls the departing fragment inward while the bond stays
intact. It holds briefly, extends faster, splits at the center and follows
an arc that settles once. The smaller fragment moves as a unit. Equal
fragments share the motion unless one gains a new partner. The larger
scaffold stays at rest through the wind-up. A waypoint on either fragment
takes precedence over that automatic motion. A bond whose removal leaves
both ends in the same fragment splits in place. The poses exaggerate the
change for teaching. They do not represent a molecular dynamics trajectory.

Formation approaches, grows inward from both clipped ends, connects and
settles. During a change between a single and a multiple bond, one centered stroke
remains until the parallel lanes can leave a full stroke width of background between them.
Double-to-triple changes grow or retract the center lane. Chemistry stays discrete throughout.

### Bond accents

Set `animation` on the step. Ferrum generates `BondAccent` entries for energetic
breaks and joins, including chemical changes with the default `auto` style.
A bond order change alone has no accent. Use `smooth` for unaccented
interpolation or set `intensity` to zero to keep energetic stroke easing
without accents or automatic fragment offsets.

Choose the optional `animation.blast` style for a step with positive intensity.

| Style | Break cue | Join cue |
| --- | --- | --- |
| `burst` (default) | Compact red and orange rays | Ice-blue helix and contact glint |
| `lightning` | Forked yellow bolts with amber edges | Stronger ice-blue helix and contact glint |
| `tnt` | Red and orange fireball with a shock ring and smoke | Stronger ice-blue helix and contact glint |

`lightning` and `tnt` emphasize at most one break and one join per step.
Ferrum chooses each bond independently, preferring bonds between
non-hydrogen atoms and breaking ties by sorted atom IDs. Additional
bonds use the default cues. Cue strength draws attention to the changing
bonds and carries no information about reaction energy.

The phase names are shared by all three styles.

| JSON phase | Rust variant | Visible event |
| --- | --- | --- |
| `burst` | `AccentPhase::Burst` | The default burst starts when the old stroke disappears. Lightning and TNT grow as the center gap opens. |
| `gather` | `AccentPhase::Gather` | A faint ice helix rotates around the bond axis, brightens and tightens into the stroke. |
| `snap` | `AccentPhase::Snap` | A single glint marks contact on the connected stroke. |

For example, this is the `accents` array in the [HCl frame at 805 ms](REACTION_COOKBOOK.md#inspect-a-split-and-join).
The graph already has zero bonds. Resolve the two IDs against `atoms`. A
missing `blast` field means `burst`. Expressive cues carry the same `blast`
value in the `burst`, `gather` and `snap` phases.

```json
[
  {
    "bond": {"a": "hcl/chlorine", "b": "hcl/hydrogen"},
    "phase": "burst", "progress": 0.25, "intensity": 0.8
  }
]
```

For a direct join, `gather` can begin while the atoms are still apart and
the bond is absent from `bonds`. Resolve its endpoints against `atoms` too.
If a step also breaks a bond, the helix waits until the chemical commit.
When an expressive break and join share a step, the stronger helix begins
after the opening flash.
The gather lasts at most 1,000 ms. A routed hydrogen follows its own stroke
timing. Formation usually reaches contact about two thirds of the way from
the start of stroke growth to the step endpoint.

`progress` is the elapsed fraction of the current phase. It resets at
contact. The opening lightning or TNT flash keeps `progress` at zero as its
`intensity` grows with the center gap. It reaches the authored intensity when
the old stroke disappears, and `progress` then advances through the blast.
The renderer keeps effects inside the canvas and paints behind
molecular ink. The cue follows the atom positions and leaves the authored path,
chemical commit and step duration intact. Use `sample_reaction()` to inspect
the scene at the exact millisecond of interest, including a generated impact
instant that may not appear in the export timeline. Use `sample_times_ms()`
to iterate over the playback samples available to an export or caller's
timeline.

### Move a fragment

For `translate_group` or `rotate_group`, set `atoms` to a list of atom IDs or
name one atom in the part that should move together.

```json
{"kind":"translate_group","atoms":{"fragment":"sugar/c3"},"by":{"x":-100,"y":0}}
```

Ferrum follows bonds present at both ends of the step, including those that
change order. It stops at a broken or newly formed bond. In a cleavage this
moves just the selected product. A transferring H can move independently.
Use `MotionAtoms::Fragment { fragment }` from Rust or convert a `Vec<AtomId>`
with `.into()`. Preparation expands the selection to stable IDs once per step.

### Route a moving hydrogen

On an interpolated `to` step, give H its own atom ID. In the target drawing,
add, remove or change its bond partner. When H exchanges partners along a
generated route, it follows the moving donor at departure and the moving
acceptor at arrival. Ferrum tries an arc on either side of the exchange,
then a direct route or a detour if space is tight. The hydrogen picks up
speed in the middle of the flight. Hydrogens that stay bonded travel with
their fragment. Explicit `motions` keep their authored paths and timing.

A free proton also needs room for its charge mark. On a detour the old
bond retracts before H travels and the new bond grows after it arrives.
The chemical commit time stays fixed. An authored
path for H takes precedence. If the playback audit reports a collision,
adjust the drawing or supply waypoints. The
[glycolysis example](REACTION_COOKBOOK.md#follow-glycolysis-steps-4-and-5)
uses two simultaneous transfers.

## Chemical profile, arrows, and highlights

The reaction profile accepts planar direct-root CDML molecules with ordinary
single, double and triple bonds and configured stereo wedges. It retains
isotopes, formal charges, attached hydrogens and electron pairs. SMILES
aromatic rings use alternating single and double strokes. For a mapped ring,
Ferrum retains the previous assignment when it satisfies the new aromatic
bond-order sum at every atom. Unsupported drawing styles, compact groups,
disconnected drawing labels, radicals and unsupported reactive valences
produce errors.

Explicit edits keep total formal charge and persistent atom identity. A proton transfer needs an individually identified H atom. Attached-hydrogen counts describe a label and do not create a transferable atom.

Electron arrows use the moving atom or bond anchors and must account for a step's explicit chemistry. Named electron-pair marks cannot be spent twice. Transient arrows without chemistry still require valid donor capacity.

### Haworth ring transitions

Use expanded CDML with `projection="haworth"` on the molecule and explicit
stereo semantics. Ring depth and chemical stereochemistry are independent.
The [aldolase drawing](../examples/reactions/glycolysis/04_fbp_ring.cdml)
uses three single-bond styles.

| CDML `type` | `haworth_position` | Frame `haworth` | Behavior |
| --- | --- | --- | --- |
| `n1` | `back` | `back` | Ordinary stroke that can open in place. |
| `w1` | `front` | `front_wedge` | Stable shoulder from the narrow end toward the viewer. |
| `q1` | `front` | `front_stroke` | Thick front edge that can split or join at its center. |

In aldolase, a smooth step opens O5-C2 and moves the atoms into a mapped
open-chain target. The surviving ring bonds switch to ordinary strokes at
the commit. A later energetic step breaks C3-C4 and moves the two fragments
apart. See [04_fbp_open.cdml](../examples/reactions/glycolysis/04_fbp_open.cdml)
and [04_aldolase.json](../examples/reactions/glycolysis/04_aldolase.json).

Use a `to` drawing with a `q1` edge to form a heavy front stroke. An explicit
`form_bond` edit creates an ordinary bond. The
[phosphoglucose isomerase example](../examples/reactions/glycolysis/02_isomerase.json)
uses smooth transitions between CDML targets to open the glucose ring at
O5-C1, shift the carbonyl from C1 to C2 and close O5-C2 into a fructofuranose
Haworth pose.
See the [gallery explanation](galleries/GLYCOLYSIS_GALLERY.md#2-phosphoglucose-isomerase)
for the structural evidence behind this 2D schematic.

### Highlight scope and color

Document `highlights` stay active through the final hold. Step `highlights`
add to them for that step only. Use opaque `#rgb` or `#rrggbb` colors with
at least 5.5:1 contrast against black. The renderer paints regions, accents,
bond halos, rounded atom highlights, molecular ink and electron arrows in
that order. Each `atom` highlight is a rounded rectangle that moves with
its atom.

A step can highlight a bond present at either endpoint, whether you supply
a target structure or explicit edits. The highlight follows the sampled graph.
At the chemical commit, a breaking bond loses its highlight and a forming
bond gains it. Step highlights end when the next step or final hold begins.

### Moving color regions

Use a `region` highlight to carry a background color with an atom. Each
pair in `offsets` gives the horizontal and vertical distance in points
from that atom. Positive values point right and down.

```json
{
  "kind": "region", "atom": "smiles/2", "color": "#e8ddff",
  "offsets": [[-16,-12], [16,-12], [0,18]]
}
```

Put this object in `highlights`. List 3 to 32 integer pairs in perimeter
order. Ferrum closes the polygon. At each sample, add each offset to the
anchor's current position. The polygon translates without rotating or scaling.
If the anchor is at (100, 80), the first vertex is at (84, 68).
Keep every vertex inside the canvas throughout the motion. Run
`reaction validate` to catch excursions between endpoints. Frame `bounds`
cover atom centers only.

## Stereochemistry

Use configured SMILES or CDML with `stereoSemantics` and matching
`stereoDepictions`. The sampled frame's `stereo` array identifies tetrahedral
centers by ordered ligands and parity, and double bonds by the axis, two
reference ligands and `e` or `z`. The field is omitted for unconfigured frames.
The same stable IDs apply after `atom_map` normalization. Generated SMILES
targets are aligned to the preceding pose. CDML positions stay as authored.

Ferrum carries unchanged assignments forward. An edit that changes the local
bonding clears the affected assignment. Use a configured `to` drawing to
specify a product's new stereochemistry. Solid and hashed wedges follow the
current ligand positions through compression and release. Changing the order
of an adjacent bond keeps the ligands connected. Once a stroke splits, or
while a new attachment is incomplete, Ferrum hides the wedge even if the
frame still carries the assignment. If the wedge bond itself changes order,
its changing lanes take precedence. The wedge stays off the other ligands.
An alkene drawing that contradicts its configured geometry fails validation.

## Direct Rust scene rendering

The `ferrum_api::reaction` render functions translate a sampled frame into
a visible scene. If you construct `ferrum_render::ReactionScene` yourself,
apply these rules before measuring labels.

- Set `ReactionScene::label_size` in points. Use the same value across the
  sequence so the molecular ink keeps its proportions.
- Populate `ReactionScene::molecule_names` with `ReactionSceneMoleculeName`
  values using text, center `x`, baseline `y`, size and an `Rgb24` color.
  Supply an empty vector for a scene without names. The renderer checks the
  full name outlines against the canvas. The caller chooses clear positions.
- Set `ReactionSceneAtom::entity` to `None` for ordinary atoms. For an
  abbreviation, set it to `Some(label)` on the anchor, supply the group's
  total `formal_charge`, clear isotope and hydrogen decorations and set
  `skeletal` to `false`. Omit hidden members, internal bonds and their accents.
- Handle `ReactionSceneHighlight::Region` and `ReactionSceneHighlight::Accent`
  in addition to atom and bond highlights. Pass the elapsed phase fraction to
  `ReactionAccent::Burst`, `ReactionAccent::Gather` or `ReactionAccent::Snap`.
  Map the frame's `BlastStyle` to the renderer's `ReactionBlast` for that phase.
  Both endpoint atoms must be visible even when the bond has disappeared.
- For `ReactionBondStyle::HaworthFrontStroke`, keep the visible bond's
  `order` at 1. A split uses transition orders 1 to 0 and a join uses
  0 to 1. The wedge styles require stable single bonds.

## Strict bond-glyph alignment

During preparation, Ferrum chooses one side for each attached hydrogen group across
all playback samples. It combines the allowed side pairs and spacing costs by stable
atom ID, so two moving groups can resolve a conflict together. If no single assignment
works throughout playback, preparation reports a rendering error. Change the positions
or waypoints to make space. No placement settings are required in the animation JSON.

The sampled frame's `hydrogen_side` is `left` or `right` when a common baseline
position is available. Ferrum can use `above` or `below` if other ink blocks
the baseline or two neighboring H labels would overlap. A C-NH-C group can
keep H below N through cleavage even when the final drawing has room beside N.
The H stays at full size and the element remains the bond anchor.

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
least six stroke widths from glyph-facing tip to glyph-facing tip. At small
output sizes Ferrum also keeps two pixel widths projected along the bond axis
clear between the caps. This prevents antialiasing from closing a diagonal
split. Ferrum refuses a bond too short to meet those conditions.

The acceptance audit checks every sampled frame. It separately measures both glyph-facing ends
and the intentional middle gap. It rejects label collisions, terminal detachment, off-axis
segments, incomplete stroke coverage, hydrogen baseline drift, and a full-label collision. The
existing static thresholds remain in force for every completed bond.

Atkinson Hyperlegible Next Regular provides molecule labels as bundled outlines. A viewer does not need that font installed.

The default stroke is 1/12 of the atom-label size. A single bond aimed straight
at a label uses a nominal gap of one tenth of that size. With 12-point labels
this gives a 1-point stroke and a 1.2-point gap. Parallel strokes use a floor
of one eighth of the label size capped at 2.5 points so their round caps
stay clear of the label. Measured gaps vary with the outline, angle,
decorations and raster sampling. See [the measurement guide](GLYPH_BOND_MEASUREMENT.md).

## Timing, output, and limits

The default canvas is 1280 by 640 points with an opaque white background.
Coordinates are in points, with x increasing rightward and y downward. Raster
output uses one pixel per point. Default playback is 25 fps followed by a
1,000 ms final hold.

The schedule prioritizes exact step boundaries, chemistry commit times, and
authored waypoints. Explicitly authored short intervals and holds remain
intact. It then adds regular frame-cadence times and generated choreography
cues only when they are at least 11 ms from selected samples. This avoids
accidental 1-10 ms intervals caused by combining the regular cadence with
every generated landmark. Chromium expands intervals at or below 10 ms to
100 ms during animated image decoding
([decoder source](https://chromium.googlesource.com/chromium/src/+/HEAD/third_party/blink/renderer/platform/graphics/deferred_image_decoder.cc)).
Arbitrary millisecond inspection and rendering remain available through
`--at-ms` and the sampling API. WebP loops continuously. SVG, PNG, RGBA, and
WebP all use the same sampled frame and native renderer.

The current limits include 4,096 points per canvas axis, 60 fps, 60,000 ms final hold, 512 steps, 1,024 atoms, 3,072 bonds, 3,600 unique sample times, 512 million total sampled pixels, and 64 MiB output artifacts. The generated schema and validation diagnostic are authoritative when a limit changes.

## Errors and protocol

`ReactionError::Invalid` reports invalid source, identity, chemistry, timing, or geometry input. `ReactionError::Render` reports a sampled scene that cannot satisfy the native drawing rules. `ReactionError::Encode` reports failed or oversized output.

The operation protocol offers `reaction.validate.v2` and `reaction.inspect.v2`. Its default
executor deliberately has no filesystem resolver. A protocol caller supplies a trusted
out-of-band reaction resolver when a CDML reference is intended. Protocol JSON carries logical
source names only. It carries neither source bytes nor native handles.

Use the generated schema for shape checking. Use Ferrum preparation for source, chemistry, correspondence, timing, and rendering admission. Decode produced artifacts independently when an application depends on their pixels or playback timing.
