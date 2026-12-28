# Plan: turn reaction animations up to 11

## Context

The glycolysis bond breaks and joins sounded like too much and looked like "meh". Measured on
rendered frames, the peak burst is about 50 px tall in hexokinase (1770 px wide canvas) and 97 px
in aldolase, and it is gone in 220 ms. Three causes, all in the code:

- `accents.rs` caps the burst at 1.7 label heights, then shrinks it to avoid the nearest letter.
- `intensity` stops at 1.0, and hexokinase, PFK and aldolase are already there.
- Placement was authored for legibility, so the breaking bonds have no room around them.

Outcome: `intensity` runs to 11, with Fantasia lightning as the default blast and ACME TNT as an
option, plus a layout tool that uses simulated annealing to give the blast a stage.

### What the sources say

| Source | Idea | Use here |
| --- | --- | --- |
| Illusion of Life, "Exaggeration" | Dave Hand redid a gag six times, then went "so extreme"; Walt: "that's just what I wanted" | Overshoot first, then trim |
| Illusion of Life, *Rite of Spring* lightning | Forked bolts, dazzle from alternating black and white frames | Forked bolts, dark-to-light bands |
| Illusion of Life, Jack Boyd | "I came along with a splash and destroyed you!" | Effects stay behind the molecule |
| Lasseter, timing | No inbetweens = "hit by a tremendous force" | Full size on the commit frame |
| Lasseter, anticipation | Faster action needs larger anticipation | Tremble before the snap |
| Lasseter, exaggeration | Not in isolation, and not everything at once | Fragments fly too; one hero per step |

### Your decisions

- Lightning is the default. TNT is an option.
- Steps 1, 3, 4 and 10 go to 11 (you were unsure, and each is one number in its JSON file).
- The blast marks the break and the helix marks the join. The docs call them visual cues, not
  energy changes.

## 1. The dial

Files: `reaction/types.rs`, `engine/limits.rs`, `scene.rs`, `choreography.rs` in
`packages/ferrum-rust/crates/api/src/`, and `crates/render/src/reaction_scene.rs`.

- `animation.intensity` accepts 0 to 11. Values from 0 to 1 render exactly as today, and the
  default stays 1.
- New `animation.blast`: `lightning` (default) or `tnt`. It applies above intensity 1. Asking for
  `tnt` at 1 or below is an input error that says to raise the intensity.
- Add `lightning` and `tnt` to `AccentPhase` and `ReactionAccent`. `burst` remains the small spark.
- One hero per step: if a step breaks a bond between two non-hydrogen atoms, its breaks to H stay
  at the small spark. Apply the same rule separately to joins.

## 2. The blast

Split drawing into `reaction_scene/accents/lightning.rs` and `accents/tnt.rs`, reusing
`Brush::polygon`. Starting values below get tuned by looking at frames.

- **Size:** radius grows from 1.7 to about 4.5 label heights at 11 (roughly 240 px in hexokinase).
- **Time:** grows from 220 to about 700 ms. Full size on the first frame, slow fade.
- **Lightning:** a storm glow of nested opaque bands, 4 to 6 forked bolts with a white core and
  electric blue rim, two re-strikes with new shapes, then a fading afterglow.
- **TNT:** white-yellow flash, jagged red/orange/yellow fireball, shock ring, tumbling debris, then
  smoke puffs that drift and shrink.
- **Readability:** big shapes pass behind letters instead of shrinking. Every color keeps at least
  5.5:1 contrast with black ink. Small debris skips label boxes, where it could pass for electrons.
- **Bounds:** vertices clamp to the canvas. No full-canvas wash, because `crop_loop` in
  `capture_glycolysis_gallery.py` trims to used pixels and would keep the whole canvas.
- **Flash safety:** at most three flashes in any second, so no literal black/white strobing.
- **Repeatable:** bolt shapes come from fixed tables, so scrubbing and export match.

## 3. Motion and helix

Files: `effects.rs`, `choreography.rs`, `trajectory.rs`, `accents/helix.rs`.

- Compression stays at today's maximum, since a shorter bond cannot show a clean split.
- Above 1, add a small sideways tremble during the hold, and grow the fly-apart from 0.12 to about
  0.55 bond lengths with a wider follow-through.
- Add a short decaying jolt of the whole drawing at the break, zero at step ends. Skip it when the
  step has authored waypoints, which must stay exact.
- The helix gets wider and brighter, with a larger contact flash. In steps with a blast, it starts
  after the main flash so the two do not compete.

## 4. Molecule placement by simulated annealing

New authoring tool: `devel/refine_reaction_layout.py`. It rewrites the example drawings once, and
you review the diff. Ferrum playback itself does no optimizing. Use `scipy.optimize.dual_annealing`
with a fixed seed (add `scipy` to `pip_requirements-dev.txt`). The existing `anneal.rs` handles only
two-way label choices, so it does not fit.

**What moves**

- Each molecule as a rigid body: shift and rotation, with the main substrate held fixed.
- Rotatable groups: swing a substituent around its attachment atom, bond length unchanged.
- Landing spots: where the phosphate and H+ end up, at the correct new bond length.
- Aldolase is one molecule, so there the tool adjusts fragment travel and substituent angles.

**What stays fixed:** Haworth ring shapes, bond lengths, stereocenter neighbors and all chemistry.

**Score, over the start, break, travel and end poses**

- Clear space around the breaking bond, up to the blast radius.
- Breaking bond near the center of the used area.
- Clear travel path, with enough distance to read as motion.
- Penalties for label overlap, bond crossings, tilted molecules, wasted canvas and large changes
  from the current drawing.

The tool writes the CDML points, JSON motions and canvas size only if the score improves and
`ferrum reaction validate` passes. Otherwise it leaves the files alone and reports why.

## 5. Examples and docs

- Set intensity 11 in `01_hexokinase`, `03_pfk`, `04_aldolase` (C3-C4 step) and
  `10_pyruvate_kinase`, then refine those four layouts. Leave the other steps as they are.
- Add `examples/reactions/hcl_cleavage_tnt.json` as the runnable TNT example.
- Render aldolase both ways to `output/blast_compare/` so you and your wife can compare them.
- Regenerate the protocol schema with the `generate_protocol_v1` example. Refresh the gallery clips
  with `devel/capture_glycolysis_gallery.py`.
- Update `REACTION_API.md`, `REACTION_COOKBOOK.md`, `GLYCOLYSIS_GALLERY.md`,
  `examples/reactions/README.md`, `devel/DEVEL_README.md` and `CHANGELOG.md`.

## Order

1. Dial and lightning, tuned on aldolase and hexokinase.
2. Motion and helix.
3. TNT.
4. Layout tool, using the tuned blast radius.
5. Examples, gallery and docs.

Another session committed to this repo while I was planning, so recheck `git status` and the
capture script before editing.

## Verification

- **Unchanged below 1:** before editing, save SVG frames for every example. At the original
  intensities they must match byte for byte afterward.
- **Rust tests:** extend the existing tests in `reaction_visual/playback.rs` and
  `reaction_scene/tests.rs`. Cover the 0 to 11 range, the `tnt` error, the one-hero rule, unchanged
  molecular ink with the blast removed, and exact step endpoints.
- **Checks:** `./check_rust.sh`, `./build.sh`, then `pytest` for the measurement and lint tests.
- **Alignment:** the gallery capture runs the all-frame bond-to-glyph audit. Any violation blocks
  the new clips.
- **Layout:** the same seed gives the same files. Compare InChI, bond lengths and Haworth ring
  coordinates before and after.
- **Looks:** inspect frame strips at the hold, break, +40, +120, +300 and +700 ms. Then get one
  independent `image_evaluator` review asking whether the break is the most striking moment and
  every label stays readable.
