# Plan: One unit and one drawing standard for chemical drawings

## Context

The bond-to-label ratio varies, the minus sign is wrong, and both the scales and the units come from
duplicated code. The label solver and glyph clipping are shared. The numbers fed into them are not:
about a dozen places each choose a bond length, and reactions choose a label size separately.

**This plan uses one unit, the point (pt, 1/72 inch).** The bond-to-label ratio is bond length
divided by label size, so it is a plain number with no unit.

| Drawing | Bond (pt) | Label (pt) | Ratio | Who picks the bond length |
| --- | --- | --- | --- | --- |
| Haworth side bonds ("decent") | 21.3 | 12 | 1.78 | `HAWORTH_ARM` in `domain` |
| Fatty acids ("nice and tight") | 22 | 12 | 1.83 | `LENGTH` in `devel/fatty_acid_geometry.py` |
| Beta sheet backbone ("about right") | 24 | 12 | 2.00 | `STEP` in `devel/beta_sheet_gallery.py` |
| Steroids ("garbage") and every SMILES import | 40 | 12 | **3.33** | separate `40.0` constants in `document` and `api` |
| Reactions from SMILES | varies | varies | 2.00 | `SMILES_BOND_EM` in `api/src/reaction/sources.rs` |
| Reactions from CDML, median per file | 101 to 160 | 27.5 to 45 | **2.36 to 4.36** | hand-authored files plus canvas size |
| Reactions from CDML, individual bonds | 58 to 250 | 27.5 to 45 | **1.51 to 5.89** | hand-authored files |

The drawings you like sit between 1.78 and 2.00. Haworth ring edges are excluded: they are a fixed
silhouette, not a bond-length example.

The unit mess in the code:

| Problem | Evidence |
| --- | --- |
| The cm-to-pt factor exists six times in Rust | `geometry/src/units.rs` owns it, but five files in `document/src` redefine it |
| Coordinates have five separate parsers with different rules | Three reject `px`; two accept it |
| Widths and coordinates follow different rules | Widths accept bare and `px` but not `cm`; the spec claims `cm`, `mm`, and `in` work |
| Ferrum writes two formats | SMILES import writes bare points; `typed_molecule_insertion/xml.rs` writes `cm` |
| `px` is not a pixel | Every reader that accepts it treats 1 px as 1 pt |
| Reactions call their coordinates pixels | The same CDML numbers are points everywhere else |
| Gallery scripts hide a pt-to-pixel step | Magnifications 1.8, 3.6, 4.35, and 6 are all just named "scale" |

Causes:

- **The documented standard is the bad one.** `docs/DESIGN_DECISIONS.md` sets 40 pt bonds with 12 pt
  labels. The good galleries look good because their scripts bypass it. The entry cites BKChem/OASA,
  but only its Qt grid uses 40 pt. OASA's own beta-sheet tool uses 19.8 pt.
- **Reaction labels ignore the molecule.** `canvas_scale` in `render/src/reaction_scene.rs` sizes
  labels from canvas width and height. With 120 pt bonds, the 1800 x 720
  canvas gives 45 pt labels and the 880 x 650 canvas gives 27.5 pt labels.
- **The minus is a hyphen.** `AtomLabelFacts::text_pieces` emits `-`. The bundled font
  has a real minus, U+2212, which is 70 percent wider and matches the plus.
- **The macron look is coded in.** `charge_translations` in `render/src/glyph_metrics.rs` tries upper
  right, then *centered above* with a gap of only 5 percent of the label
  size, then upper left. When a bond occupies the upper
  right, the sign sits on the O like an accent.

**Feasibility check, already run.** I rescaled 402 SMILES imports (the repository PubChem YAML
plus four charged test cases) and rendered them with the current binary. All 402 render at 40, 28, 24, 22, and
20 pt. Failures begin below that: 6 at 14 pt, 90 at 10 pt. So 24 pt needs no label-solver rewrite.

## Objectives

- Every length inside Ferrum, and every length Ferrum writes, is in points.
- Generated static drawings aim for a 2:1 bond-to-label ratio with 24 pt bonds and 12 pt labels.
- At the default static scale, covalent bonds to H are 18 pt and drawn hydrogen bonds are 36 pt.
- One Rust module owns those numbers; Rust, PyO3, Qt, and gallery scripts read them from it.
- Reaction label size follows the molecule's bond length and stays constant through an animation.
- Charges use true plus and minus glyphs at a corner of the atom, never as an accent.
- Rerender the galleries. Review static proportions and check reaction playback for clear labels,
  legible bond strokes, and correct chemistry as atoms move.

## Design philosophy

**Fix the design, not the symptom.** Changing the steroid `SCALE` cannot help: it magnifies bonds and
glyphs together. The rejected alternative is keeping 40 pt bonds and raising labels to 20 pt. It
gives the same ratio, but also forces new stroke, wedge, lane, and text defaults, and makes every
page more crowded. Shortening bonds leaves glyph, stroke, and clearance rules untouched.

- Evidence strategy for uncertain methods: rerun the 402-molecule sweep after each scale change, and
  inspect decoded images at gallery size.

## Scope

- Convert units in one place, on input and at raster output only.
- Add the shared drawing standard and replace every independent bond, font, and stroke default.
- Derive a fixed reaction label size from authored bond lengths. Improve poses where crowding or
  uneven spacing makes the chemistry harder to read.
- Correct the charge glyph and its placement order.
- Remove page-fit code that silently shrinks bonds.
- Rerender galleries, GUI screenshots, and animations; update docs and the design decision.

## Non-goals

- Rewrite the hydrogen placement solver, glyph clipping, or collision checks.
- Rescale existing user documents on open; authored coordinates and `<standard>` values still win.
- Add a user-facing ratio option or a unit preference.
- Set RDKit's bond length; `geometry` keeps sole control of scale.
- Remove `cm` reading: BKChem files use it, so the one reader still accepts it.
- Change Haworth drawings. Ring size and shape, side bonds, dark red ring oxygen, and the 90 percent
  inner-label rule stay as they are.

## Name and owner of the ratio

**The name is "bond-to-label ratio"**: `BOND_TO_LABEL_RATIO` for the constant, `bond_to_label_ratio` for
measured values, and the same words in docs. No abbreviation, and no second name in Rust, Qt, or
gallery scripts.

- **Bond length** is the distance between the two atom centers, not the visible part of the line.
- **Label size** is the font size, not the height of a particular letter. "Label" fits better than
  "glyph" because an O, an H, and a small charge sign have different heights at one font size, and
  the code already says `AtomLabel` throughout.

**RDKit cannot control this ratio, and should not.** It returns atom centers only and knows nothing
about label size. I checked: it draws every ordinary bond at 1.5 of its own units, and Ferrum's adapter
in `chemistry/native/ferrum_chem_adapter.cpp` leaves that default alone.

| Step | Owner | Decides |
| --- | --- | --- |
| Shape | RDKit | Angles, ring layout, relative atom centers |
| Scale | `place_molecule_depiction_v1` in `geometry` | Rescales the mean bond to the requested length |
| Standard | `drawing_standard.rs` | Requested length: label size times the ratio |

RDKit does have a bond-length setting. Using it would add a second place to set scale, and Ferrum
would rescale the result anyway. The existing scale step stays; the fix is what gets passed to it.

## Bond lengths by kind

Real distances, and the drawn length each one gets:

| Kind | Real length | Relative to C-C | Drawn | Drawn relative to C-C |
| --- | --- | --- | --- | --- |
| C-C single bond | 1.54 A | 1.00 | 24 pt | 1.00 |
| Covalent bond to H (C-H, N-H, O-H) | 1.09, 1.01, 0.96 A | 0.71 to 0.62 | 18 pt | 0.75 |
| Hydrogen bond, H to acceptor | about 1.8 to 2.0 A | 1.2 to 1.3 | 36 pt | 1.50 |
| Hydrogen bond, donor atom to acceptor atom | about 2.9 A | 1.9 | 54 pt (18 + 36) | 2.25 |

- **Covalent bonds to H at 0.75** leave a visible line between two labels. The approved beta sheet
  already draws N-H at 18 pt.
- **Hydrogen bonds at 1.5** follow your rule. Strictly, the H-to-acceptor gap is 20 to 30 percent
  longer than C-C, so 50 percent is a mild exaggeration that makes the weak contact easy to see.
- **Double and triple bonds stay at 24 pt.** Real ones are shorter (C=C 1.34 A, 0.87 of C-C; C#C
  1.20 A, 0.78), but drawing that would distort benzene and other rings, make chains uneven, and make
  atoms jump when an animated bond changes order. The extra lines already show the bond order.
- Other bonds, such as C-O and P-O, also stay at 24 pt.

RDKit draws bonds to H at the same length as every other bond. After placement, one shared step in
`document` slides each explicit terminal H along its bond to 18 pt, keeping the angle. An H with more
than one neighbor stays where it is.

**The bond-to-label ratio uses bonds between non-hydrogen atoms only.** Otherwise a molecule with many
explicit H atoms would measure as too tight. If a drawing has only bonds to H, such as HCl or water,
divide their length by 0.75 first.

## Unit policy

| Where | Unit | Rule |
| --- | --- | --- |
| All geometry, strokes, labels, and canvases | pt | The only unit in Rust, PyO3, and Qt scene code |
| CDML that Ferrum writes | pt | Bare numbers, no suffix |
| CDML that Ferrum reads | bare, `pt`, `px`, `cm`, `mm`, `in` | One parser converts to pt; legacy `px` means 1 pt |
| Paper size attributes | mm | Paper sizes are defined in mm; converted once through `units.rs` |
| Raster output | pixel | Reaction and PNG export: 1 pixel per pt. Galleries: a named `PIXELS_PER_POINT` |
| Ratios and clearances | none | A fraction of label size or stroke width. Stop using "em" as a name in code and docs |

Names carry the unit only where a different one could be meant: `_PT` for the standard constants,
`_mm` for paper, `_px` for raster code.

## Architecture boundaries and ownership

`packages/ferrum-rust/crates/geometry/src/units.rs` already exists and becomes the only converter and
length parser. `CdmlLength`, `ScenePoints`, and `PresentationLengthUnitV1` go away if nothing needs
them after the cutover.

New module `packages/ferrum-rust/crates/geometry/src/drawing_standard.rs`. `geometry` sits upstream of
`render`, `domain`, `document`, `document-render`, and `api`, so there is no dependency cycle.

| Name | Value | Replaces |
| --- | --- | --- |
| `LABEL_SIZE_PT` | 12 | `DEFAULT_ATOM_FONT_SIZE`, both `BUILTIN_TEXT_FONT_SIZE` copies |
| `BOND_TO_LABEL_RATIO` | 2 | `SMILES_BOND_EM` |
| `BOND_LENGTH_PT` | `BOND_TO_LABEL_RATIO * LABEL_SIZE_PT` = 24 | all `40.0` bond constants |
| `COVALENT_H_BOND_LENGTH_PT` | 0.75 x `BOND_LENGTH_PT` = 18 | `HYDROGEN_BOND_LENGTH` = 24 in `hydrogen_materialization_v1.rs` |
| `HYDROGEN_BOND_CONTACT_PT` | 1.5 x `BOND_LENGTH_PT` = 36, H to acceptor | contact length implied by `PITCH` in `devel/beta_sheet_gallery.py` |
| `BOND_STROKE_PT` | 1 | `DEFAULT_BOND_STROKE` |
| `LANE_SPACING_IN_STROKES` | 4 | same name in `render/src/atom_bond.rs` |
| `WEDGE_WIDTH_PT` | 5 | `DEFAULT_WEDGE_WIDTH` |

Haworth keeps its own constants in `domain/src/haworth/layout.rs`. Its 21.3 pt side bonds are
already close to 2:1 (1.78, or 1.98 with 90 percent inner labels), and the ring is a separate design.

### Mapping (milestones -> components)

| Milestone | Component | Review boundary |
| --- | --- | --- |
| M1 | `render` label layout | Charge glyph and position only |
| M2 | `geometry/src/units.rs`, CDML readers and writers | One parser, one written format |
| M3 | `geometry` standard and all static consumers, PyO3, Qt | No private bond or font default remains |
| M4 | Reaction scene, frames, protocol | Consistent label size through playback |
| M5 | Reaction example CDML | Readable poses with preserved chemistry and atom maps |
| M6 | Galleries, screenshots, docs | Final pixels |

### File scope

Paths are under `packages/ferrum-rust/crates/` unless shown otherwise.

| File or directory | Intended change |
| --- | --- |
| `geometry/src/units.rs` | Only unit converter and length parser |
| `document/src/{typed_coordinate,core_projection,atom_mark_projection,presentation_polyline_projection_v1}.rs`, `document/src/projection_adapter/record_facts.rs` | Delete private factors and parsers |
| `document/src/typed_molecule_insertion/xml.rs` | Write points |
| `document-projection/src/{style,paper}.rs`, `document-projection/Cargo.toml` | Use the shared parser and mm conversion |
| `ferrum_qt/canvas/scene.py`, `devel/haworth_series.py`, `tests/e2e/stereo_geometry.py`, `tests/e2e/e2e_stereo_depiction.py` | Drop private conversions |
| `geometry/src/drawing_standard.rs`, `geometry/src/lib.rs` | New owner of the numbers |
| `render/src/atom_bond.rs`, `render/src/document/depiction_profile_resolution.rs` | Read the standard |
| `render/src/atom_bond/atom.rs`, `render/src/glyph_metrics.rs` | Minus glyph; charge candidate order |
| `render-contract/` | Admit U+2212 if the closed label repertoire lacks it |
| `document/src/interchange.rs`, `document/src/attached_cyclohexane_v1.rs`, `document/src/hydrogen_materialization_v1.rs`, `document/src/chemistry/molecule_coordinate_generation_v1.rs` | Read the standard; remove shrink-to-fit |
| `document-projection/src/presentation/text.rs`, `document/src/presentation_text_projection_v1.rs` | One text default |
| `api/src/document_interchange_import_v1.rs`, `api/src/coordination.rs`, `api/src/python_binding/direct_haworth_binding.rs` | Read the standard; drop the second `fit_factor`. The Haworth binding uses `HAWORTH_BOND` instead of its own 40 |
| `domain/src/linear_form/types.rs`, `domain/src/sugar_projection/{chair,fischer}.rs` | Express lengths through the standard |
| `document/src/typed_linear_form_metadata.rs`, `document/src/linear_form_convert_v1.rs` | Read and write the new linear-form token |
| `catalog-placement/src/molecule_placement.rs`, user-template normalization | Scale recipes from the standard |
| `document-render/src/render_interaction_v1.rs` | Hex grid pitch equals bond length |
| `render/src/reaction_scene.rs`, `render/src/reaction_scene/`, `api/src/reaction/{sources,frames,scene,types}.rs`, `api/src/reaction/trajectory/transfer.rs` | Explicit label size |
| `api/protocol/ferrum-operation-v1.schema.json` | Regenerate from the Rust types |
| `packages/ferrum-chem-qt.app/ferrum_qt/` : `config/geometry_units.py`, `config/preferences.py`, `ferrum/drawing_standard.py`, `ferrum/bond_properties.py` | Read values through PyO3 |
| `examples/reactions/**/*.cdml`, and waypoint or route values in the paired `.json` | Even bond lengths |
| `devel/fatty_acid_geometry.py`, `devel/beta_sheet_gallery.py`, `devel/gallery_ink.py` | Use and check the standard |
| `docs/`, `docs/screenshots/` | Decision, contracts, regenerated images |

Two more divergences M3 fixes in Qt: the drawing-defaults dialog shows multiple-bond spacing 6.0
while Rust draws 4.0, and the bond dialog shows line width 2.0 and wedge 9.2 while Rust draws 1.0
and 5.0.

## Milestone plan

| M | Title | Summary | Goal |
| --- | --- | --- | --- |
| M1 | Charge signs | True minus, corner positions | No more accented O |
| M2 | One unit | Points everywhere, one converter | No cm, px, pt, em mixture |
| M3 | One static standard | 24 pt bonds from one module | Steroids match the good galleries |
| M4 | Reaction label size | Set label size during preparation | Stable labels through motion |
| M5 | Reaction layouts | Improve authored poses | Clear labels and bonds during playback |
| M6 | Rerender and document | Galleries, GUI, docs | Published images prove the fix |

### Milestone: M1 charge signs

- Depends on: none; label layout is independent of bond length.
- Deliverables:
  - Emit U+2212 for negative charges. Keep `-` in CDML, SMILES, and protocol data.
  - Try positions in this order: upper right, upper left, lower right, lower left, the calculated
    slides of those corners, then above and below as a last resort for crowded atoms.
  - Give above and below a gap of at least 15 percent of label size so the sign cannot read as an accent.
  - With an attached H on the charge side, place the sign after the H group.
- Entry criteria: none.
- Exit criteria: for a terminal O- at each 30-degree bond direction, the sign is at a corner. Nitro,
  phosphate, ammonium, and ATP render without omissions. The existing corridor test that accepts
  "above" for nitro and phosphate is updated to require a corner.
- Parallel-plan ready: yes; it touches only label layout.

### Milestone: M2 one unit

- Depends on: none; no drawing should change.
- Deliverables:
  - Give `units.rs` one length parser and use it for every CDML coordinate and width.
  - Write bare points from every CDML writer.
  - Describe reaction canvases and coordinates as points, exported at 1 pixel per point. JSON fields
    and values do not change.
  - Rename gallery magnifications to `PIXELS_PER_POINT` and `em` variables to label size.
- Workstreams: Rust readers and writers; Qt, gallery, and test helpers; docs.
- Entry criteria: none.
- Exit criteria:
  - The same molecule written with bare, `pt`, `px`, `cm`, `mm`, and `in` lengths renders identically,
    for coordinates and for widths.
  - Newly written CDML has no unit suffix. Opening and saving a `cm` file leaves untouched values
    as authored.
  - A search finds one 72/2.54 factor and one 72/25.4 factor, both in `units.rs`.
  - Check representative gallery drawings for unintended changes in geometry or scale from unit
    conversion.
- Parallel-plan ready: yes, once the parser signature is fixed.

### Milestone: M3 one static standard

- Depends on: M2, so new constants land in one unit. Finish M1 first if one person does both.
- Deliverables:
  - Add the module, expose it through PyO3, and replace the listed constants.
  - Add the shared step that shortens covalent bonds to H. Use it for SMILES and file imports,
    hydrogen materialization, Clean Geometry, and `coords`. Leave out bonds to H when measuring an
    existing drawing's mean bond length.
  - Set the linear-form token to 24. This is a clean cutover: pre-production, no compatibility reader.
  - Keep `coords` preserving a document's own usable bond length. Set its minimum to 18 pt, the
    smallest size with a clean sweep, and use the standard below that.
  - Replace both shrink-to-fit routines with the grow-the-page behavior already in
    `document/src/interchange.rs`, extracted as one shared helper.
- Workstreams: Rust constants and imports; sugar, linear, and catalog layouts; PyO3 and Qt.
- Entry criteria: M2 exit criteria met.
- Exit criteria:
  - The 402-molecule sweep renders with no omissions, each mean bond length between
    non-hydrogen atoms is 24 pt, and explicit C-H, N-H, and O-H bonds are 18 pt.
  - Methane, water, ammonium, and an explicit-H alcohol render completely with 18 pt bonds to H.
  - Haworth output geometry is unchanged for a CLI sugar code.
  - Chair, Fischer, linear form, and compact-group drawings render completely at 24 pt. If one
    cannot, it gets a named multiple in `drawing_standard.rs`, not a local number.
  - A search finds no other bond-length or label-size default in Rust, Qt, or `devel/`.
- Parallel-plan ready: yes, once the module and its PyO3 names exist.

### Milestone: M4 reaction label size

- Depends on: M3, for `BOND_TO_LABEL_RATIO`.
- Deliverables:
  - During preparation, compute one label size: the median bond length between
    non-hydrogen atoms over the initial and target structures, divided by `BOND_TO_LABEL_RATIO`. Store it in `PreparedReaction` and carry it on
    `ReactionFrame` and `ReactionScene`.
  - Strokes, wedges, highlights, arrowheads, accents, and hydrogen-transfer clearance derive from
    that value. Remove `scene_scale` and the public `reaction_label_size(width, height)`.
  - Use canvas size only to place SMILES sources and to label a scene with no bonds.
- Entry criteria: M3 module merged.
- Exit criteria: canvas resizing leaves the label size unchanged for the same authored geometry.
  Every frame uses the prepared label size as bond lengths change during motion. The schema, Rust
  consumer, and Python consumer agree.
- Parallel-plan ready: no; one shared field crosses `render`, `api`, and the protocol.

### Milestone: M5 reaction layouts

- Depends on: M4, because collisions can only be judged at the final label size.
- Deliverables:
  - Improve authored CDML poses where bond proportions or clearance make the drawing hard to read.
    The 2:1 goal applies to static drawings, including authored poses reviewed as stills. Keep the
    Haworth ring silhouette and consistent poses for shared atoms between steps.
  - Start with the worst: `mutase_3_phosphoglycerate`, `pfk_fructose_6_phosphate_atp`, `02_g6p`,
    `02_f6p`, `gap`, `dhap`.
  - Adjust waypoints and crop canvases where shorter molecules leave empty space.
- Entry criteria: M4 exit criteria met.
- Exit criteria: atoms, charges, stereochemistry, and atom maps match the originals.
  Use `reaction_audit` to check the authored CDML stills. Use `measure_stack.reaction_playback`
  to check bond and label clearance at sampled playback poses, including the relevant split, join,
  and transfer transitions.
- Parallel-plan ready: yes; each reaction file is independent, except those shared by steps 4 and 5.

### Milestone: M6 rerender and document

- Depends on: M1 through M5.
- Deliverables:
  - Point the fatty acid chain at the standard; its bonds grow from 22 to 24 pt. Keep the beta
    sheet's strand shape, which you approved, and draw C=O at
    24 pt instead of 21. Reduce `PITCH` from 92 to 90 so its vertical hydrogen bonds go from 41 to
    36 pt. The slanted parallel ones become 42 pt.
  - Have `gallery_ink.verify` report the median bond-to-label ratio and reject a median outside
    1.6 to 2.4. For Haworth, measure side bonds and skip ring edges. On failure, fix the source geometry.
  - Rerun `devel/capture_biochemistry_galleries.py`, `capture_steroid_gallery.py`,
    `capture_haworth_gallery.py`, `capture_glycolysis_gallery.py`, `capture_gui_screenshots.py`,
    and the `reaction_gallery` example. Raise plate magnification where shorter bonds shrink art.
- Exit criteria: the decoded steroid, fatty acid, and SMILES-import plates share one median
    ratio, and the beta sheet and Haworth side bonds fall in the accepted range. An independent agent review of the final images finds no accent-like charges,
  crowded labels, or detached bonds.
- Parallel-plan ready: yes; each gallery has its own script.

## Test and verification strategy

- **One-time proof** in `tests/_temp/`: the 402-molecule sweep, the constant search, and the before
  and after table of static ratios. Remove at closeout.
- **Permanent Rust coverage**:
  - Every accepted unit parses to the same point value through the one parser.
  - SMILES import draws bonds between non-hydrogen atoms at `BOND_LENGTH_PT` on average, and explicit
    bonds to H at `COVALENT_H_BOND_LENGTH_PT`.
  - An unchanged authored drawing keeps its prepared label size when the canvas changes. A moving
    reaction keeps that label size as bond lengths change.
  - A terminal charge sits at a corner for each bond direction (extends the existing corridor test).
- **Existing tests:** about 69 test files mention 40. Import the standard where the test means "the
  native bond length"; leave literal coordinates that are only fixtures.
- **Commands:** `./check_rust.sh`, the M6 capture scripts, `tests/e2e/e2e_measure_haworth.py`, `e2e_sugar_projections.py`,
  `e2e_complex_depictions.py`, `e2e_reaction_workflow.py`, the native and Qt `measure_stack` gates,
  and finally `./all_test.sh`.

## Risk register

| Risk | Impact | Trigger | Owner | Mitigation |
| --- | --- | --- | --- | --- |
| Interactive editing feels cramped on a 24 pt grid | Harder clicking in Qt | Pointer E2E misses or crowded screenshots | Qt owner | Raise default view zoom; keep document geometry |
| Dense explicit-H poses collide | Frame refused | `AtomLabelOverlap` or split-bond error | Reaction owner | Adjust the affected pose for label and stroke clearance |
| A short bond to H has too little room to split | Frame refused | "cannot show two attached transition terminals" error | Reaction owner | Give the bond room to stretch before splitting so both attached strokes and the gap are visible |
| Ring-crossing bridges lose room | Crossing exception | Morphine or similar in the sweep | Render owner | Scale bridge gap from stroke; the sweep still passes at 20 pt |
| Uncommitted bond-accent work overlaps M4 | Lost or conflicting edits | Same `reaction_scene` and `api/src/reaction` files | Manager | Commit the accent work before M4 starts |
| `cm` widths start working after M2 | An imported file draws differently | Authored `cm`, `mm`, or `in` widths that were ignored | Document owner | Intended correction; note it in the changelog |
| A new private constant returns | Ratio drifts again | Gallery ratio check fails | Reviewer | Point the caller to `drawing_standard.rs` |

## Documentation close-out requirements

- Active plan / progress tracker: copy this file to `docs/active_plans/active/one_drawing_standard.md`
  as the first execution step; move it to `docs/archive/` with `git mv` at closure.
- `docs/DESIGN_DECISIONS.md`: replace the 40:12 decision, update the linear-form entry, and revise the
  charge order in "Semantic label registers". Record the measured table as the reason.
- Add the ratio definition, bond lengths by kind, and the unit policy as design decisions, and rewrite "Coordinate system and units" in
  `docs/CDML_FORMAT_SPEC.md`, which currently requires `cm` and calls bare points legacy.
- Update the 40 pt statements in `docs/CDML_FORMAT_SPEC.md`,
  `docs/CDML_BACKEND_TO_FRONTEND_CONTRACT.md`, `docs/QT_INTERACTION_CONTRACT.md`, and
  `docs/USAGE.md`. Update label sizing in `docs/REACTION_API.md`, `docs/REACTION_COOKBOOK.md`, and
  `docs/GLYPH_BOND_MEASUREMENT.md`.
- docs/CHANGELOG.md entry: one per milestone, including the failed 40 pt standard under
  "Decisions and Failures".
- Temporary verification closeout: remove the sweep and search scripts from `tests/_temp/`.

## Resolved decisions

- **Points everywhere.** SMILES import already writes them, the renderer already uses them, and label
  sizes are normally given in points. `cm` coordinates would keep a conversion in every reader.
- **Static ratio goal of 2:1 (24 pt bonds, 12 pt labels).** The beta sheet backbone is a reference
  for these proportions. Reaction motion keeps label size steady and lets bond lengths vary.
- **Bonds to H are shorter and hydrogen bonds longer.** Your rule, at 18 pt and 36 pt.
- **Double and triple bonds match single bonds.** Your call, and the usual drawing convention.
- **Name: bond-to-label ratio.** Defined once in "Name and owner of the ratio".
- **Haworth ring size is not evidence for the ratio.** Only its side bonds count.
- **Shorten bonds, keep 12 pt labels.** See Design philosophy.

## Open questions and decisions needed

- Non-blocking follow-up: consider a "normalize to standard" command for older 40 pt documents. Clean
  Geometry already redraws them at the current grid spacing.
