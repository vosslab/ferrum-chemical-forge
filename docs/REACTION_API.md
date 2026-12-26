# Reaction animation API

Use `ferrum_api::reaction` to prepare a `ferrum-reaction-v1` script, inspect its committed
chemical states, and render an arbitrary frame or a complete WebP. The Rust API and CLI share
the same admission and rendering code. See [REACTION_COOKBOOK.md](REACTION_COOKBOOK.md)
for runnable scripts and authoring examples.

## Rust quick start

In a Rust application, add the checkout as a Cargo path dependency. This example assumes
the application and the Ferrum checkout are siblings. The workspace requires Rust 1.101.0 or
newer and a C compiler for the bundled WebP encoder. The reaction renderer and its bundled
fonts come through `ferrum-api`.

```toml
[dependencies]
ferrum-api = { path = "../ferrum-chemical-forge/packages/ferrum-rust/crates/api" }
serde_json = "*"
```

Use this as `src/main.rs`. It reads an authored JSON file, reports its playback duration, and
writes the first frame to `frame.svg` in the application's working directory.

```rust
use std::error::Error;
use std::{env, fs};

use ferrum_api::reaction::{
    ReactionDocument, inspect_reaction, prepare_reaction, render_reaction_svg, sample_reaction,
};

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args_os().nth(1).ok_or("pass a reaction JSON path")?;
    let input: ReactionDocument = serde_json::from_slice(&fs::read(path)?)?;
    let prepared = prepare_reaction(input)?;
    let report = inspect_reaction(&prepared);
    println!("Playback duration: {} ms", report.duration_ms);
    let frame = sample_reaction(&prepared, 0)?;
    fs::write("frame.svg", render_reaction_svg(&frame)?)?;
    Ok(())
}
```

```bash
cargo run -- ../ferrum-chemical-forge/examples/reactions/highlight_oxygen.json
```

## Public operations

| Function | Input | Result |
| --- | --- | --- |
| `reaction_schema` | None | JSON Schema generated from the Rust input types |
| `prepare_reaction` | Owned `ReactionDocument` | `PreparedReaction` with admitted input and immutable endpoints |
| `validate_reaction` | Borrowed `PreparedReaction` | Render geometry admission for every playback sample |
| `inspect_reaction` | Borrowed `PreparedReaction` | Owned `ReactionInspection` for the complete timeline |
| `sample_reaction` | Borrowed `PreparedReaction`, elapsed milliseconds as `u32` | Owned `ReactionFrame` with sampled positions and overlays |
| `render_reaction_svg` | Borrowed `ReactionFrame` | Complete UTF-8 SVG bytes |
| `render_reaction_rgba` | Borrowed `ReactionFrame` | Top-down, tightly packed RGBA8 bytes |
| `render_reaction_png` | Borrowed `ReactionFrame` | Complete PNG bytes |
| `encode_reaction_webp` | Borrowed `PreparedReaction` | Complete, lossless, infinitely looping WebP bytes |

Reuse one prepared value to sample and render multiple timestamps. In a caller that owns a
timeline editor, prepare a new value after changing the authored input. The plan's
`endpoints()` gives the graph at time zero and after each step. An inspection includes the
canvas, timing, total duration, initial state, and ordered steps with zero-based index, start and
end times, committed state, net bond and charge changes, and authored step overlays. A bond change
has a null `before` when the bond forms and a null `after` when it breaks. Inspect the sampled
frame for in-flight motion and visible overlays. The report lists global highlights at the top
level. Endpoint snapshots omit sampled overlays, and inspection bounds cover endpoint atom centers.
Call `validate_reaction` to check render geometry at all animation sample times. Rendering an
individually requested time checks that frame's geometry, including times outside the playback grid.

## Authoring the graph

- Set `schema` to `ferrum-reaction-v1`. Supply the starting CDML as the `document` string and
  the ordered intervals in `steps`. Set optional `canvas`, `timing`, and global `highlights`.
  Generate the schema with `reaction_schema()` or `ferrum reaction schema` to discover field shapes.
- Use direct-root molecules in a `<cdml xmlns="urn:ferrum:cdml">` document with planar element
  atoms, `point` coordinates, and normal `n1`, `n2`, or `n3` bonds between local atoms.
  The reaction profile admits isotope and formal-charge facts, attached hydrogen counts,
  and `electronpair` or `dotted_electronpair`
  marks. Compact groups, labels as separate drawing objects, and styled or aromatic bonds are
  outside this profile. The starting drawing's typography and paper settings give way to the
  fixed reaction style and authored canvas.
- Give each starting molecule and atom a nonblank, slash-free CDML `id` of at most 128 UTF-8
  bytes. Molecule IDs are unique in the document. Atom and bond IDs are local to their starting
  molecule. Select an atom as `molecule_id/atom_id`, for example `ethanol/oxygen`. The molecule
  prefix stays the same when a reaction connects or separates molecules.
- Select a bond with two qualified atom IDs, for example
  `{"a":"substrate/c","b":"substrate/o"}`. This pair is undirected. Use the same selector for
  a formed bond, including a new bond that joins atoms from different starting molecules.

## Authoring steps and poses

Every step has a positive `duration_ms`, with optional `edits`, `motions`, `highlights`, and
`arrows`. Enum values use a `kind` field with snake-case spellings.

| Edit kind | Fields in addition to `kind` |
| --- | --- |
| `break_bond` | `bond`, present when the step begins |
| `form_bond` | `bond`, absent when the step begins, and `order` from 1 to 3 |
| `set_bond_order` | `bond`, present when the step begins, and new `order` from 1 to 3 |
| `set_charge` | `atom` and new formal `charge` |

Ferrum checks the edits against the step's starting graph and checks the resulting graph as a
whole. Use at most one edit per bond and one charge edit per atom. Keep atom identity and total
formal charge across each step. To transfer a proton, include an individually mapped H atom in
the starting CDML. Break its donor bond, form its acceptor bond, and set the necessary donor and
acceptor charges together. The CDML `explicit_hydrogens` count describes attached hydrogens
without individual IDs. Both this count and the implicit hydrogen contribution stay fixed
throughout the reaction. An invalid step prevents preparation of the entire script.

The covalent model covers common charge-specific valences of H, B, C, Si, N, O, P, S, F, Cl,
Br, and I. Chemically unchanged isolated counterions can remain on the canvas. Formal charges
range from -8 to 8 and attached hydrogen counts from 0 to 8, subject to each element's supported
valence. A neutral mapped H has one single bond. Mapped H+ and H- are isolated ions.

Positions use the fixed canvas with positive x to the right and positive y down. One document
unit maps to one output pixel. All motion starts at the preceding endpoint.

| Motion kind | Fields in addition to `kind` |
| --- | --- |
| `move_atom` | `atom`, absolute `to`, and optional absolute quadratic Bézier `control` |
| `translate_group` | `atoms` and displacement `by`, with optional quadratic Bézier `control` displacement from each starting position |
| `rotate_group` | `atoms`, fixed absolute `center`, and signed `degrees`. Positive rotates clockwise on the canvas. |

Write points and displacements as `{"x":100,"y":60}`. An atom can appear in one motion per
step. Use consecutive steps to translate and rotate the same group. Check the full path and leave
room for the labels, bonds, halos, and arrowheads.

## Highlights and electron arrows

Use `{"kind":"atom","atom":"ethanol/oxygen","color":"#ffc857"}` for an atom halo.
For a bond halo, use `kind: "bond"` with a `bond` selector and `color`. The background and
halos accept opaque hex RGB in `#rgb` or `#rrggbb` form, with at least 5.5:1 sRGB contrast
against black. Step halos select targets in the starting state of that step. Global bond halos
select bonds that exist at some endpoint and appear while their bonds exist.

An arrow has `from`, `to`, and an absolute quadratic Bézier `control` point. Start at an
`atom` or existing `bond`. The atom source can include its local `mark` ID from inspection to
start at that particular electron pair. End at an `atom`, existing `bond`, or a `forming_bond`
specified by its two atoms. Atom anchors and bond midpoints follow the sampled pose. The fixed
control point sets the arc and its arrival direction. Give the curve enough space to clear nearby
ink as the anchors move. On a step with edits, the complete set of arrows must account for
the authored electron movement. The visible marks on each atom must fit its available nonbonding
pairs at each endpoint. Name the mark when an arrow spends a displayed pair, so it disappears
at commit. A step with arrows and no edits gives transient presentation: its arrows still need
available atom or bond donor pairs and cannot reuse a named mark, but they neither account for
edits nor consume marks. See the examples in
[REACTION_COOKBOOK.md](REACTION_COOKBOOK.md) for paired arrows and explicit proton motion.

## Timing and output geometry

A step starting at `start_ms` runs on `[start_ms, end_ms)`. Motion progresses through that
interval and its starting bonds follow the moving atoms. Step highlights and arrows appear
throughout it. At `end_ms`, the new graph and motion endpoint appear together. The next step's
overlays take effect immediately if there is a next step. The final state holds for
`timing.end_hold_ms`. Sample from time zero through
`PreparedReaction::duration_ms()`, inclusive.

The default canvas is 1280 x 640 with an opaque white background. Export uses the same fixed
coordinates, label font and bond rules across frames. Labels use bundled Atkinson Hyperlegible
Next Regular outlines in SVG, so viewers need no installed font. Bond clearance follows the
actual outline of atom labels. Ferrum chooses a consistent left or right side for attached
hydrogen labels across endpoints. When no side fits, adjust the neighboring atom positions.
Each raster frame has exact canvas dimensions and four bytes per pixel in RGBA output, with an
opaque background. Use a margin around the scene to allow for ink beyond atom centers.

The default timing is 25 fps with a 1,000 ms final hold. WebP samples the regular frame grid at
integer milliseconds, using `floor(n * 1000 / fps)` before the final endpoint. It also samples
every step boundary and holds the final pose. Identical images can share a longer encoded delay.
The WebP loop count is zero, meaning continuous playback.

## Resource limits

| Resource | Limit |
| --- | --- |
| Embedded CDML | 1 MiB of UTF-8 text |
| Canvas dimensions | 1 to 4096 px per axis |
| Frame rate and final hold | 1 to 60 fps and 1 to 60,000 ms |
| Steps | 512 |
| Atoms and bonds | 1024 atoms and 3072 bonds per endpoint |
| Per-step edits and motion | 4096 edits and 1024 motion entries covering at most 1024 atoms |
| Annotations | 256 global highlights, 256 highlights per step, and 256 arrows per step |
| Cached endpoint facts | 65,536 atoms, bonds, and marks summed across endpoints |
| Animation samples | 3600 unique timestamps and 512,000,000 total canvas pixels across samples |
| Encoded output | 64 MiB per SVG, PNG, or WebP artifact |

Preparation applies the sample and pixel budgets even if you plan to render one still. The
cumulative pixel budget is canvas width times height times unique samples, including the final
pose once. Reduce canvas dimensions, step durations, or frame rate to fit a larger timeline.

## Errors and integration

`ReactionError::Invalid` covers invalid input, sample times, or geometry. Preparation errors can
name the step and selector involved. `ReactionError::Render` covers rendering failures.
`ReactionError::Encode` covers animation encoding failures. JSON decoding with Serde can fail
before preparation. Match the error variant and show its detail as a diagnostic.

Publish returned bytes after the operation succeeds. Use the CLI to run a reaction from another
language or process and the [FERRUM_API_CONTRACT.md](FERRUM_API_CONTRACT.md) operation envelope
when you need machine-readable validation and inspection through the existing protocol. In
scripts, use the generated schema for shape checking and Ferrum for graph, timing, and render
admission. Check SVG, PNG, or WebP output independently when your application depends on decoded
geometry or playback timing.
