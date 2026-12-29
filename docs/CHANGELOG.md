# Changelog

Earlier history begins in [CHANGELOG-2026-09a.md](CHANGELOG-2026-09a.md), whose
archive navigation continues chronologically back through 2026-08-11.

## 2026-12-28

### Additions and New Features

- Added opt-in lightning and TNT [reaction cues](REACTION_API.md#bond-accents).
  The cue starts at the first visible gap, reaches full strength when the bond
  stroke disappears, and fades into the configured background color. Each
  energetic step can emphasize one break and one join. The original burst stays
  the default on the 0 to 1 intensity scale described in the
  [revised animation plan](active_plans/better-animations-plan.md).
  [Glycolysis](galleries/GLYCOLYSIS_GALLERY.md) uses lightning in steps 1, 3 and 10
  and TNT at the C3-C4 split in step 4.
- Added a [native Rust reaction layout tool](../devel/DEVEL_README.md#refine-a-reaction-layout)
  that uses seeded simulated annealing to make room for a break cue. It scores
  clearance at earlier authored poses as well as along the final motion, then
  previews or writes layouts that improve the score and pass native validation.
  The PFK example test checks that seeded searches reproduce the improved score
  and preserve the lengths of ring, phosphate and landing bonds.
- Added native [reaction pose placement](REACTION_API.md#standardize-cdml-poses)
  and a developer tool to preview or write CDML coordinates before choreography
  refinement. The tool places marked Haworth rings on shared templates and scales
  pendant branches and free acyclic components in points. It checks the saved
  coordinates for newly coincident atoms and changes to authored stereo marks.
- Added native [molecule names](REACTION_API.md#molecule-names) to reaction scripts,
  sampled frames and all ten [glycolysis animations](galleries/GLYCOLYSIS_GALLERY.md).
  The document sets the initial `molecule_names` array. Step arrays replace
  the names at the chemistry commit, persist until changed and accept `[]` to clear them.
  SVG, PNG, RGBA and WebP share bold Atkinson Hyperlegible Next lettering and placement.
- Started [aldolase](galleries/GLYCOLYSIS_GALLERY.md#4-aldolase) in the Haworth view.
  The ring opens smoothly, returning the surviving ring edges to ordinary
  strokes. A TNT blast marks the later C3-C4 cleavage.
  Gold follows C1-C3 into DHAP and teal follows C4-C6 into GAP.
- Added [moving color regions](REACTION_API.md#moving-color-regions) to
  reaction highlights. Each polygon follows an atom behind the molecular ink.
- Added [bold labels for reaction entities](REACTION_API.md#labeled-entities).
  In the [glycolysis gallery](galleries/GLYCOLYSIS_GALLERY.md), **AMP** leaves the
  transferring phosphate visible and **NAD** leaves the nicotinamide ring
  and its changing bonds in view.
- Added [animated bond accents](REACTION_COOKBOOK.md#inspect-a-split-and-join).
  A breaking bond bursts outward. A pale blue ice helix draws the approaching
  atoms together, tightens into the new stroke and glints once at contact.
  The cues clear before the final hold.

### Behavior or Interface Changes

- Unified document edits under `SessionOperation` in Rust and Python. Python
  callers read the single typed outcome from `result.outcome` or receive
  `None` for ordinary edits. Updated Qt, examples, and tests together.
- Shared one authored text model and CDML encoder between placement and
  editing. Electron, retro, and normal curved arrows now share a gesture
  API with the kind chosen at the start. Existing file and protocol
  identifiers stay intact. Updated the [naming conventions](NAMING_CONVENTIONS.md).
- Leveled the ATP and ADP chains and made the P=O bonds vertical in
  [glycolysis steps 1, 3, 7 and 10](galleries/GLYCOLYSIS_GALLERY.md).
  Hexokinase uses a smaller glucose ring and a longer C5-C6 arm to clear
  the incoming phosphate. The shared Haworth templates are unchanged.
- Placed the thick edge of standardized Haworth rings at the bottom. The
  ring and its branches turn together to preserve the sugar's relative faces.
- Gave [transferring hydrogens](REACTION_API.md#route-a-moving-hydrogen)
  a faster mid-flight motion and room to arc around the skeleton. The Rust
  layout search can place a lone H on either side of its new partner.
- Adapted the lecture [enolase animation](galleries/GLYCOLYSIS_GALLERY.md#9-enolase)
  for the gallery. The 6.28-second loop tracks both hydrogens and the oxygen
  into water, shows the C2-C3 bond changing from single to double, and names
  phosphoenolpyruvate and water separately.
- Recolored [bond accents](REACTION_API.md#bond-accents) across the renderer.
  Breaks use red and orange fire or yellow lightning. Forming bonds wind
  together in an ice-blue helix with a white glint at contact. Refreshed the
  [split and join example](REACTION_COOKBOOK.md#inspect-a-split-and-join)
  and the [glycolysis gallery](galleries/GLYCOLYSIS_GALLERY.md).
- Standardized the editable source poses for all ten
  [glycolysis reactions](galleries/GLYCOLYSIS_GALLERY.md) and the
  [15-second aldolase and triose isomerase example](REACTION_COOKBOOK.md#follow-glycolysis-steps-4-and-5).
  Phosphoglucose isomerase uses two standard Haworth endpoints, and aldolase
  uses a separate mapped open-chain pose before C3-C4 cleavage.
- Made [phosphoglucose isomerase](galleries/GLYCOLYSIS_GALLERY.md#2-phosphoglucose-isomerase)
  continuously open the glucose ring, swing the open chain, shift the
  carbonyl from C1 to C2 and close the fructose ring. Both Haworth poses put
  the near edge at the bottom and hold the C6 phosphate on the right to help
  readers track the highlighted carbons.
- Trimmed all ten [glycolysis loops](galleries/GLYCOLYSIS_GALLERY.md) to the
  area used across each reaction, with a fixed 12-pixel margin on every side.
- Redrew the 20 [steroids](galleries/STEROID_GALLERY.md) with continuous ring
  outlines, ring D at the upper right and wedges on substituents and junction
  hydrogens. The gallery now checks stereochemistry from the drawn wedges.
- Made skeletal carbon vertices the default for [Ferrum Qt](GUI_TOUR.md#show-carbon-labels),
  its figure exports, and all 14 GUI screenshots. Use `--explicit-carbons`
  to show ordinary carbon labels. Unlabeled carbons remain selectable and
  searchable. Glycolysis keeps its carbon tracking labels.
- Clarified that the 2:1 bond-to-label ratio is a goal for static drawings,
  including authored reaction poses reviewed as stills. The drawing-standard
  plan checks stable labels, clearance, and chemistry through motion.
- Prioritized exact step boundaries, chemistry commits, and authored waypoints
  in reaction schedules. Explicitly authored short intervals and holds remain
  intact. Regular cadence and generated cues are added only when at least
  11 ms from selected samples, addressing Chromium's expansion of intervals at
  or below 10 ms during animated image decoding.
- Refreshed all ten glycolysis clips, retimed the two-row bond accent demo, and
  updated the HCl and association proof timestamps.
- Rendered reaction atom highlights as rounded rectangles throughout playback.
- Made US Letter portrait (612 by 792 points) the default for new Ferrum Qt
  documents at startup and through **File > New**. Existing CDML uses saved
  paper or drawing-standard settings, with A4 portrait as the built-in
  fallback. See [USAGE.md](USAGE.md#quick-start).
- Unified [CDML lengths](CDML_FORMAT_SPEC.md#coordinate-system-and-units)
  in points. Generated and changed values use bare points, and untouched
  values retain their authored spelling. Widths with `cm`, `mm`, or `in`
  now convert to points. Reaction and PNG output use one pixel per point.
- Sized [reaction labels](REACTION_API.md#bond-to-label-ratio) from the
  median eligible bond length in the initial and explicit target drawings.
  Sampled frames report one `label_size` in points throughout playback. Short
  bonds to routed hydrogen atoms finish stretching before splitting, leaving
  room for both attached strokes and their center gap.
- Corrected 59 distinct bond-length outliers across 19 authored reaction
  sources while preserving charges, stereochemistry, atom maps and the
  Haworth ring silhouettes. Rotated the `h2c` endpoint in `02_f6p.cdml` by
  13 degrees to clear the C1-H label in the isomerase animation, preserving
  the timing and chemistry. Lowered the accent intensity in the
  [HCl example](REACTION_COOKBOOK.md#start-with-a-target-transition) to make
  the split visible at its existing timing.
- The [gather phase](REACTION_API.md#bond-accents) can start before a direct
  join commits. Steps that also break a bond wait until the graph changes.
  The existing `intensity` control sets the size and color strength of the helix.
- The glycolysis gallery now reads a [standalone step 4](../examples/reactions/glycolysis/04_aldolase.json).
  Haworth front strokes can split and rejoin. Multiple bonds at Haworth
  vertices now show an explicit carbon for the parallel strokes to meet.
- Reaction scripts and sampled frames accept an optional `entities` array.
  Existing JSON keeps its original drawing. Rust struct literals for
  `ReactionDocument` and `ReactionFrame` need `entities: Vec::new()` for an
  unabridged drawing. Use `entity: None` on ordinary `ReactionSceneAtom` values.
- Energetic formation now closes early enough for the connected bond to settle.
  [Sampled frames](REACTION_API.md#bond-accents) report optional `accents`
  separately from the chemical graph. The existing `intensity` controls their
  size. Smooth and instant steps stay unaccented.

### Fixes and Maintenance

- Gave CML, CDXML and SDF descriptors stable addresses across File/Open
  catalog lookups. Optimized builds could give the same route two addresses,
  causing its identity check to fail.
- Spread the oxygens of phosphate groups along separate bearings in generated
  Haworth sugar projections. The native regression checks glucose 6-phosphate.
- Sampled generated hydrogen transfer routes against the retimed fragments,
  including their recoil. Exchanging hydrogens follow their attachment partners
  at departure and arrival. When a single bend gives too little clearance,
  the shared router can curve the departure and arrival around intervening
  branches. Short hydrogen bonds finish stretching before the first split
  stroke, including during authored moves.
- Anchored side-connected terminal reaction abbreviations at the letter
  facing the bond throughout playback. AMP and NAD read in their ordinary
  order along the baseline. Sampled anchor atoms report the chosen attachment.
  Use `entity_attachment: None` in Rust `FrameAtom` and `ReactionSceneAtom`
  literals where a fixed attachment is unnecessary.
- Made PDF export count glyph paths from the same font face it draws, so bold
  labels use the correct path limit.
- Collected the five [figure galleries](galleries/README.md) under
  `docs/galleries/` and organized their images, editor screenshots, and
  reaction loops by subject under `docs/screenshots/`.
- Refreshed all 125 documentation images and animations. The Qt bond and
  ring examples now use the shared drawing scale. Added a repeatable
  [split and join capture](USAGE.md#refresh-the-biochemistry-galleries).
- Reorganized the [README](../README.md) around making chemistry figures
  for slides and handouts. Compact previews link to full gallery plates and
  [editor scenes](GUI_TOUR.md). Added a [CLI and API guide for AI agents](AGENT_GUIDE.md)
  and a first export in the [installation guide](INSTALL.md).
- Pruned temporary Qt, Python binding, and Rust checks that pinned source
  spelling, palette values, and animation timestamps. Reused the CLI suite's
  matched phosphoinositide drawings to check bond scale, so pytest can verify
  the shared oxygen and its charge without generating all three layouts again.
- Generated matched PIP2, DAG, and IP3 views at the shared 24-point bond scale
  by default. An explicit placement length still takes precedence.
- Rescaled the neutral ATP example to a 24-point median heavy-atom bond length
  while preserving its bond types and stereochemistry.
- Snapped new bond endpoints to a 24-point hex grid anchored at the fixed
  endpoint when grid snapping is enabled. An explicit angle sets the bearing,
  and an explicit fixed distance sets the length. The compact-group recovery test now selects the
  snapped bond endpoint.
- Made Qt Atom Properties show inherited label size and color, including
  fractional font sizes. Label settings become atom overrides when edited.
- Used the document label size and line width when placing and rendering
  attached compact groups.
- Placed newly materialized hydrogen atoms at 75 percent of the retained
  drawing bond scale, with an 18-point bond length at the default scale.
- Normalized solid-wedge endpoint gaps against the median pixel-derived width
  of distinct, topology-valid incident normal bonds. Reports retain the raw
  wedge footprint width and add the reference width and its source. The same
  gap limits apply to the new reference.
- Rendered negative atomic charges with the true minus glyph using the ASCII
  Rust escape `\u{2212}`. Charge layout tries the four label corners first
  and leaves more clearance when a crowded atom needs a centered sign. The
  solver rejects shifts that would place a sign as far from its label as the
  element's ink height.

### Decisions and Failures

- Replaced the 40-point bond default with the
  [shared drawing standard](DESIGN_DECISIONS.md#generated-chemistry-uses-one-bond-to-label-ratio).
  The old 3.33 bond-to-label ratio left too much space between 12-point labels.
  The compact reference drawings measured 1.78 to 2.00. All 402 feasibility
  inputs rendered at the new 24-point target. At that scale, terminal H bonds
  are 18 points and hydrogen-bond contacts target 36 points. Imports and
  `coords` can grow the page at the selected scale.
  Repeated `coords` runs retain an 18-point bond scale on large pages. Qt uses
  a 24-point grid and shows exact inherited bond widths separately from overrides.

### Developer Tests and Notes

- Moved reaction trajectory tests into their own Rust module alongside
  regression coverage for sampling hydrogen routes during recoil.
- Measured solid wedge terminal widths across short bands of visible ink.
  The audit avoids pixel-grid jumps as wedges rotate and still requires a
  connected footprint. The wide end must be at least three pixels across and
  at least twice as wide as the tip.
- Applied the shared authored-pose bond-to-label checks to every standalone
  CDML reaction study before rendering the gallery. See
  [REACTION_COOKBOOK.md](REACTION_COOKBOOK.md#check-a-full-animation).
- Documented [direct Rust scene rendering](REACTION_API.md#direct-rust-scene-rendering)
  for callers that construct the visible atoms, highlights and bond transitions themselves.
- Expanded the [reaction API reference](REACTION_API.md#choosing-a-visual-cue),
  Rust docs and schema descriptions for cofactor labels, bond accents, moving
  color regions and Haworth edges. Added [CLI recipes](REACTION_COOKBOOK.md#label-a-cofactor)
  and a Rust example that reads an accent after bond cleavage.
- Extended the playback checks to measure all letters in a bold label together,
  excluding the superscript charge from the bond attachment calculation.
- Added [shared bond-to-label checks](GLYPH_BOND_MEASUREMENT.md#regression-checks-for-default-drawings)
  to gallery capture and authored reaction endpoints. Refreshed the static
  galleries, 14 Qt tour scenes, the reaction accent proof sheet and all
  [ten glycolysis loops](galleries/GLYCOLYSIS_GALLERY.md). The generated adenine-thymine
  document places donors and acceptors 54 points apart when hydrogen is
  implicit. `measure_stack.reaction_playback` verified 1,485 scheduled samples
  and 805 encoded frames, including 202 samples for the updated isomerase loop.
- Updated the reaction gallery proof frames and added checks for impact
  timing at low frame rates and for rays clearing neighboring atom labels.

## 2026-12-27

### Additions and New Features

- Added the [steroid gallery](galleries/STEROID_GALLERY.md) for side-by-side comparisons
  of cholesterol, hormones and anabolic steroids at a shared bond scale.
- Animated [all ten glycolysis reactions](galleries/GLYCOLYSIS_GALLERY.md) with separate
  loops and a carbon tracing guide. The capture command checks decoded WebP
  against Ferrum's SVG samples. The enolase example now specifies the D
  configuration of 2-phosphoglycerate.
- Added [glycolysis steps 4 and 5](REACTION_COOKBOOK.md#follow-glycolysis-steps-4-and-5).
  The 15-second example follows 30 atoms through cleavage, hydrogen transfer
  and rotation of the two products. The CLI and Rust API can move a conserved
  fragment by naming one atom and route a transferring H around crowded bonds.
- Preserved tetrahedral and alkene configurations in
  [reaction frames](REACTION_API.md#stereochemistry). The native renderer draws
  solid and hashed wedges from the current geometry and clips highlights to match.
  The [estradiol example](REACTION_COOKBOOK.md#rotate-a-steroid) highlights both
  hydroxyl oxygens while all four rings turn together.

### Behavior or Interface Changes

- Drew the opening [glycolysis reactions](galleries/GLYCOLYSIS_GALLERY.md) with
  Haworth rings and explicit open-chain states. Reaction frames retain ring
  depth separately from chemical parity. The renderer uses one
  `ReactionBondStyle` for stereochemical wedges and Haworth foreground edges.
- Kept skeletal double bonds connected at substituted ring junctions and
  exocyclic alkenes. The [steroid plates](galleries/STEROID_GALLERY.md) exposed gaps
  where both strokes missed the carbon vertices. Gallery measurements now
  also check solid and hashed wedges.
- Rust group motions take `MotionAtoms`. Existing lists convert with `.into()`.
  A function can resolve CDML on demand. SMILES poses scale with the canvas and
  use the document chemistry engine for configured centers and aromatic rings.
- Complete SVG, PDF and PNG exports now report omitted molecule members and
  unrenderable targets. The editor still exposes partial observations.
  `DocumentNativeArtifactErrorV1::Incomplete` covers root and member failures.
  This shared check also replaces the sugar-specific `IncompleteRender` error.
- [Reaction frames](REACTION_API.md#strict-bond-glyph-alignment) can report
  `above` or `below` for `hydrogen_side` when neither baseline position fits
  throughout playback. Updated the Rust types, operation schema and ink checks.

### Fixes and Maintenance

- Preserved [solid and hashed wedges during compression](active_plans/audits/ferrum_26_12_handoff.md#wedge-during-compression)
  when an adjacent bond changes order. Updated the playback audit and
  rerendered the enolase loop in the glycolysis gallery.
- Replaced oscillating recoil with [compression, release and follow-through](active_plans/audits/ferrum_26_12_handoff.md#bond-anticipation-and-release)
  on conserved fragments. Recorded enolase and HCl measurements and
  [visual examples alongside Lasseter's paper](active_plans/audits/ferrum_26_12_handoff.md#animation-reference-for-ferrum).
- Separated authored motion, chemical changes and scene conversion in the
  [reaction API](CODE_ARCHITECTURE.md#reaction-flow). Playback and inspection
  now reuse the bond and charge differences computed during step preparation.
- Made the glycolysis and steroid capture scripts executable and removed the
  script header from the imported steroid gallery module.
- Counted automatic tension and recoil frames against the same playback
  limits as explicitly energetic animations.
- Unified step highlight validation for explicit edits and target structures.
  Both can now highlight a forming bond from the chemical commit onward
  [within that step](REACTION_API.md#chemical-profile-arrows-and-highlights).
- Kept parallel bond ends clear of ring labels in small reaction frames
  without changing the gap in full-size drawings. Diagonal splits leave
  room for antialiasing between the round caps.
- Aligned generated poses before interpolation so reordered cis and trans
  SMILES keep their geometry. Equivalent aromatic ring drawings no longer
  generate spurious bond changes. Free protons use the same routing as H
  exchanged between two partners with extra room for the charge mark.
  Inspection, motion and recoil now share bond identity and fragment traversal.
- Checked the local width of tapered bonds during label placement and allowed
  neighboring H labels to use different axes when a shared baseline overlaps.
  The playback audit measures hash widths across the bond and uses the exact
  distance to the core glyph hull. Isolated parallel reaction CLI test files.
- Fixed a [Qt import test race](FERRUM_E2E_TESTS.md#suite-ownership).
  SDF and peptide checks wait for the Import action to become available
  before closing the tab. A refusal now fails the check without a modal wait.
  Updated the [E2E guide](FERRUM_E2E_TESTS.md#running-ferrum-e2es) and
  [CDXML checks](FERRUM_E2E.md) to point to the workflow manifest.
- Corrected `ferrum convert --help` to direct CDXML inputs to `ferrum open`.
  CLI usage now names the public launcher. The [reaction cookbook](REACTION_COOKBOOK.md)
  uses the shipped HCl drawings and a mapped H path that leaves room for the O-H bond.
  The [Rust quick start](REACTION_API.md#rust-quick-start) loads both structures.
- Derived the Python wheel version from the Rust workspace through Maturin.
  The Qt client now requires `ferrum-chem>=26.12`.
- Refreshed the [README](../README.md), [architecture](CODE_ARCHITECTURE.md),
  file map, [format guide](FILE_FORMATS.md), API and usage references,
  developer guides, project status, news and related projects. Added
  [steps to locate an omitted bond](TROUBLESHOOTING.md#a-partial-render-blocks-publication)
  in a working copy with stable IDs.
- Regenerated all 14 [GUI tour](GUI_TOUR.md) scenes as quality-90 WebP.
  The capture command now checks all encoded images before replacing any.
- Kept both bonds visible at [internal NH and CH groups](USAGE.md#place-attached-hydrogen-labels).
  Centered full-size H on the element when both sides are blocked and removed
  false collisions with the backward extension of a bond.
- Ordered the bonds of the [RDKit layout copy](active_plans/decisions/chemistry_engine_boundary.md)
  consistently across SMILES traversals while retaining tetrahedral configuration.
  Reordered morphine now passes without a crossing exception. At remaining
  [ring crossings](GLYPH_BOND_MEASUREMENT.md#stereochemistry-in-the-published-svg),
  Ferrum separates the strokes where a single bond has room for a bridge.
- Recorded the [three-atom NH reproduction](active_plans/audits/ferrum_26_12_handoff.md#internal-hydrogen-labels-can-hide-bonds),
  its [rotation and publication checks](active_plans/audits/ferrum_26_12_handoff.md#internal-hydrogen-recheck),
  the BIOL 301 editable sugar results and the ring crossing recheck.
- Protected [Haworth, Fischer and chair layouts](USAGE.md#carbohydrate-projections)
  during coordinate editing. CDML records the projection once per molecule.
  `coords` and Clean Geometry explain why a generic layout would lose it.
  Explicitly mapped edits remain available. This prevents a xylose ring
  from flipping while the original front edge stays marked.
- Fixed stereo loss in [editable carbohydrate projections](USAGE.md#carbohydrate-projections).
  Sugar codes, configured SMILES and catalog glucose share one CDML writer.
  The catalog retains its authored geometry. The [Haworth checks](../tests/e2e/e2e_measure_haworth.py)
  compare SMILES and V2000 exports for both glucose anomers in both ring forms.
  See the [export results](active_plans/audits/ferrum_26_12_handoff.md#editable-sugar-exports).
- Simplified the Rust sugar API. `StandaloneDGlucoseHaworthRecipeV1::projection()`
  returns a graph and layout in place of the separate glucose receipt types.
  Sugar-code indices now follow Fischer carbon numbers. A side-chain wedge's
  `ligand` replaces `oxygen` because the wide end can also be a carbon.
  `sugar_projection_graph_cdml_v1` returns `SugarProjectionCdmlErrorV1` on failure.
- Recorded [independent slide checks](active_plans/audits/ferrum_26_12_handoff.md#independent-slide-checks)
  on 128 additional PubChem CIDs and the limits of exporting Haworth drawings.
- Restored aligned rows and columns in the [Haworth pyranoses](galleries/HAWORTH_GALLERY.md).
  Inward two-carbon arms use staggered OH and CH2OH bonds and 75% interior
  labels. The ring oxygen stays full size. Refreshed all 84 plates and
  regenerated the fatty acid and beta sheet illustrations.
- Unified SMILES and InChI layout and sent the complete stereo graph to
  RDKit for coordinate regeneration. The adapter recovers aromatic rings
  from alternating bonds on a working copy and returns points in source
  atom order. V2000 export keeps configured bonds distinct from unspecified
  bonds. The native ABI is now 7.
- Unified direct CDML placement, kept bonds at drawing scale and sized the
  page around the finished molecule. Regeneration fits the existing page.
  Bond rotations separate crossed branches, and crowded rings retain their
  bends as atoms move apart.
- Preserved radical electron counts, explicit zero hydrogens and automatic
  marks through CDML and coordinate changes. Skeletal methane now has a
  visible label. Unbonded ions use the requested drawing spacing.
- Added reordered rifampicin and alpha-amanitin, including a standard InChI
  round trip for alpha-amanitin, to the
  [CLI checks](../tests/e2e/e2e_complex_depictions.py). Reusing the source
  InChIs for traversal comparisons removed four duplicate conversions. The
  [Rust adapter checks](FERRUM_E2E_TESTS.md#running-ferrum-e2es) now use
  one staged library path.
- Corrected the [stroke estimate](GLYPH_BOND_MEASUREMENT.md#regression-checks-for-default-drawings)
  for short hatches and thin bonds. Underestimating their width inflated
  the measured gaps in PIP2 and four methanol frames. The gap and
  alignment limits are unchanged.
- Kept charge signs close to the atom on angled nitro and phosphate bonds.
  Placement and final ink checks share the same half-gap clearance for
  decorations. The element stays centered on the bond axis.
- Recorded the [December 27 recheck](active_plans/audits/ferrum_26_12_handoff.md#december-27-recheck)
  of the lecture inputs, reordered structures and PubChem sample.

### Removals and Deprecations

- Retired two redundant root scripts to clear the root script budget warning.
  Use `./devel/update_rust.sh` for toolchain updates and
  `source source_me.sh && python3 devel/capture_gui_screenshots.py` for the
  [GUI tour](GUI_TOUR.md). The shared shell setup checks the staged extension.

## 2026-12-26

### Additions and New Features

- Added [mapped coordinates](USAGE.md#matched-and-slide-scale-structures) to the Rust and Python document APIs.
  The PIP2 cleavage example now places DAG and IP3 through the same revision
  and stereochemistry checks as regenerated coordinates.
- Added a [CLI check](../tests/e2e/e2e_phosphoinositide.py) for the three
  phosphoinositide structures. It reimports SMILES and V2000 from direct,
  regenerated and matched drawings. Lipid checks now include EPA and DHA.
- Added a [beta-sheet gallery](galleries/BETA_SHEET_GALLERY.md) with two mixed sheets,
  parallel and antiparallel pairs, and a close-up of hydrogen-bond partners.
  Each amide H has a covalent bond to N. Dashed contacts stay outside the graph.
- Added a [fatty acid gallery](galleries/FATTY_ACID_GALLERY.md) with 23 neutral acids,
  a cis/trans comparison and a searchable index of double-bond positions.
  Linked both galleries from the README and added an
  [offline capture command](USAGE.md#refresh-the-biochemistry-galleries).
- Restored the sugar-code path in Rust. `ferrum haworth --sugar-code ALRLM
  --ring furanose --anomer beta` builds a configured graph for beta-L-xylofuranose.
  The CLI and Rust API share the editable CDML projection and SVG renderer.
- Removed the separate C/O-only SMILES parser and fixed-viewport CLI rendering
  path. Haworth SVG and CDML now reject the same unconfigured sugar bridges.
- Added [HAWORTH_GALLERY.md](galleries/HAWORTH_GALLERY.md) and a linked glucopyranose plate in
  the README. The 84 plates cover 336 projections, including 192 seven-carbon
  sugars. The capture tool checks the Fischer configuration and rendered ink
  before publishing WebP plates with short codes.
- Corrected the 16 swapped aldoheptose names, the eight 3-hexulose descriptors
  and two spellings in [sugar_codes.yaml](../data/sugar_codes.yaml). Verified
  all 106 open-chain structures against PubChem and recorded the
  [comparison with OASA](active_plans/audits/haworth_oasa_comparison.md).
- Used the ring closure to orient the side chain and C5 to assign aldoheptose
  anomers. Crowded interior groups use 90% label size. Both atoms of a condensed
  CH2OH scale together, with the bond still aimed at carbon.
- Preserved E/Z through mixed stereo SMILES export. Generated drawings fit
  the page and use the final ligand positions to orient wedges and hashes.
  Added checks for POPC, eicosanoids and rifampicin through both layout routes.
- Corrected four PIP2 ring centers and synchronized the DAG and IP3 bond
  drawings with their directed stereo records. The cleavage example checks
  the neutral parent identity, mapped oxygen charge and cis double bonds.
- Restored round molecular bond ends across native exports, the Qt canvas and reaction
  frames. The render plan carries the cap shape. Clipping accounts for its radius.
  Haworth ring oxygens default to dark red while hydroxyl and bridge oxygens retain
  the ordinary label color.
- Rechecked the [slide-builder handoff](active_plans/audits/ferrum_26_12_handoff.md)
  and added a [six-residue glycogen branch](../examples/structures/glycogen_branch.smi).
  The audit traces all five linkages and checks the stereochemistry of each glucose.
- Added seeded simulated annealing for attached hydrogen placement. Ferrum chooses HO or OH
  across a molecule and keeps one choice per mapped atom throughout a reaction.
- Added a neutral ATP drawing and tests for outward ribose hydroxyls, unchanged oxygen
  attachment, nearby bond and electron-pair obstacles, and incompatible animation poses.
- Replaced the pre-production reaction animation contract with `ferrum-reaction-v2`. Scripts now
  reference bounded external CDML drawings or trusted inline SMILES, derive target-keyframe
  chemistry, support mapped multistep mechanisms, and expose deterministic sampling through Rust,
  CLI, and protocol interfaces.
- Added energetic break, formation, and order-change choreography with tension, recoil, approach,
  connection, settling, highlights, and electron arrows.
- Added five focused reaction studies, including a three-keyframe mapped proton transfer, to the
  eight migrated CDML studies. The generated gallery contains 12 CDML-backed studies, and the
  separate SMILES pose is a staged native-adapter smoke.
- Added the `ferrum_api::reaction` facade and `ferrum reaction` commands for schema export,
  validation, inspection, still rendering, and looping WebP export.
- Added the active Ferrum reaction choreography blueprint and factual execution ledger for the
  source-referenced v2 animation system.
- Replaced the reaction example's HTML gallery with `summary.json`. The report names
  all 12 validated studies, their SVG and WebP paths, sample times and decoded frame counts.
- Added the `ferrum_api::coordination` API for temporary, author-declared Mg--N coordination
  depiction. It preserves the supplied graph and renders renderer-clipped dashed links without
  converting coordination into covalent chemistry.
- Added public graph-derived Haworth, Fischer, and chair projection APIs and the `ferrum haworth`,
  `ferrum fischer`, and `ferrum chair` commands for configured carbohydrate SMILES.
- Added ordinary-document static atom and bond highlights for SVG, PDF, and transparent PNG
  artifacts. Highlights are typed presentation underlays and leave CDML chemistry unchanged.

### Behavior or Interface Changes

- Made `animation.style: "auto"` the public default. It resolves to energetic chemistry or smooth
  position-only motion. `instant` now represents only an endpoint cut and refuses motion, paths,
  and early commits.
- Replaced protocol reaction operations with `reaction.validate.v2` and `reaction.inspect.v2`.
  Their generated schema accepts logical source references and retains the resolver boundary.
- Updated the 15-member Rust workspace to Rust 1.101.0 and edition 2024, with wildcard direct
  dependency requirements and a reproducible Cargo lockfile.
- Routed reaction CLI commands through the shared Rust facade and retained staged CLI, GUI, and
  CPython-extension consumers.
- Kept the shipped template catalog optional and Rust-owned.
- Made native SMILES and imported record conversion lower through prepared documents, retaining
  stereo semantics, wedge/hash depictions, atom identities, and graph bonds. Direct conversion,
  selected-root document export, and batch SDF export reconstruct admitted tetrahedral and E/Z
  facts for native writers.
- Added `--skeletal`, `--highlight-atom ID=RRGGBB`, and `--highlight-bond ID=RRGGBB` to
  `ferrum render`. Eligible carbon labels become bare bond vertices, while visible hydrogen,
  charge, isotope, and stereobond facts retain their ordinary safeguards.

### Fixes and Maintenance

- Shared native layout cleanup between initial drawing and `coords`. Bounded
  rigid moves open folded polyunsaturated tails and separate crossing branches
  while preserving bond lengths and configured alkene geometry.
- Checked visible ligand sides, wedge direction, label collisions, exposed carbon
  vertices and page edges in [skeletal SVGs](GLYPH_BOND_MEASUREMENT.md#stereochemistry-in-the-published-svg).
  Added a POPC control that reflects just the ligand stroke. Corrected the
  morphine fixture to the complete 21-atom, 25-bond structure.
- Joined skeletal alkene strokes at the carbon vertices and shortened the
  second stroke toward same-side substituents. Kept symmetric carbonyls,
  explicit centering and the original E/Z records.
- Corrected the EPA entry to all-cis PubChem CID 446284, added elaidic acid
  and distinguished palmitate (504166) from neutral palmitic acid (985).
- Placed inward CH2OH labels between the pyranose back edge and side vertices.
  Alpha-L-allopyranose exercises this placement against two inward hydroxyls.
- Corrected the C3 hydroxyl face in both D-glucofuranose catalog recipes. All four
  catalog glucose drawings now show five hydroxyl groups and the methylene hydrogens.
- Restored terminal neutral amino labels in skeletal drawings, including ATP. Coordinate
  regeneration now uses chemical stereo facts and shares the native clearance repair
  with import, preserving authored wedge and hash bonds on bridged morphine.
- Measured endpoint connectivity against the core glyph's convex hull at openings such as C.
  Gap, centering and collision checks still use ink and retain their existing limits.
- Removed the collision exemption between isotope numbers and attached hydrogen groups.
  Raised overlapping mass numbers above the left-facing H while keeping the atom fixed.
- Increased the default bond-to-label gap to 0.10 em. Angled single bonds account for
  recessed ink while preserving the core axis, terminal clearance and decoration checks.
- Matched reaction stroke proportions to native drawings. Order changes now retain one
  centered stroke until parallel lanes have room for a visible channel.
- Added optical regression checks for static native and Qt fixtures, reaction SVG, PNG,
  RGBA and decoded WebP. The animation audits now check the expected lane count in each
  direction as well as the spacing and alignment of the tips.
- Indexed the static and animated measurement tools in `measure_stack/README.md`.
- Completed 21 cohesive splits across Rust rendering, session, API, Qt interaction, capture, and
  contract modules. Cleared all source-limit advisories with the existing gate unchanged.
  Screenshot capture now verifies actual fit when zoom rounds to 100%.
- Preserved mapped explicit hydrogens through the native SMILES adapter and added strict sampled
  checks for hydrogen count, cap height, baseline, and side stability.
- Kept changing bond-order lanes connected through their transition while increasing their optical
  terminal clearance. Break and formation fragments keep glyph-clipped attached ends, each at
  least 2.5 stroke widths long, with a visible center gap.
- Strengthened independent reaction evidence. The audits distinguish intentional split strokes
  from connected order changes, inspect source-order molecular ink separately from presentation
  overlays, verify capture receipts, and compare decoded WebP frames with their full presentation.
- Hardened SVG evidence parsing with a DTD-safe parser. The reaction example validates generated
  SVG output without parsing untrusted XML.
- Restored local Qt and native imports after the shell template sync. Repeated sourcing
  preserves caller paths without duplicating Ferrum entries. Moved Python checks out of
  Bash scripts and into the runtime receipt and wheel helpers.
- Synchronized shared style guides, tests, and repository support files from the starter template.
- Updated PyO3 declarations to remove deprecated options, documented Rust public APIs, and
  refreshed native SMARTS target properties before matching chiral hydrogen fixtures.
- Stabilized Atkinson Hyperlegible Next H placement and final-ink collision checks.
- Preserved both pinned OFL licenses byte for byte by exempting just those files from whitespace
  cleanup. Added the direct RDKit CMake `<vector>` include required by LLVM 23.
- Hardened named CLI input and output handling: inputs require a regular `NOFOLLOW` and
  `NONBLOCK` file, and outputs use atomic create-new publication.
- Added the reaction-scene per-run collision sweep and its step-1, 500 ms regression coverage.
- Recorded the Ferrum Rust reaction animation blueprint and progress ledger covering the
  versioned JSON contract, native renderer, public Rust and CLI operations, and independent
  verification.
- Split local-build lifecycle code into focused shell helpers, and moved the E2E command list into
  a checked manifest. Rewrapped affected Python files to meet the repository line-length policy.
- Normalized the archived ribbon-density diagram to ASCII source text.
- Rotated the eight oldest date blocks into [CHANGELOG-2026-09a.md](CHANGELOG-2026-09a.md).
- Preserved stereo facts through aromatic kekulization and mixed tetrahedral/E/Z preparation.
  Neutral stereogenic sulfoxides carry an explicit lone-pair ligand in the document schema.
- Regenerated V2000 wedge/hash directions at SDF import and restored them to CDML stereo
  depictions. One RDKit `wedgeMolBonds` pass creates the native import directions. Direct
  conversion, SDF opening, coordinate regeneration, selected-root export, and batch SDF export
  retain accepted configuration rather than silently emitting an achiral molecule.
- Made coordinate regeneration center tiny imported depictions at normal bond scale, fit large
  depictions inside the page margin, preserve visible wedge/hash ink, and repair severely crowded
  native coordinate sets before document admission.
- Corrected the C3 hydroxyl and alpha C1 crossing in the glucopyranose catalog. Restored
  the [Haworth front](CDML_FORMAT_SPEC.md#haworth-sugar-drawings) with a rounded heavy
  center and two tapered shoulders. Catalog and graph drawings share the ring template.
  Terminal CH2OH labels keep both atoms and the bond in CDML and use measured font spacing.
- Corrected beta-D-fructofuranose reference data and L-ketohexose sugar-code names.
- Added graph-layout foundations and regression fixtures for configured glucose, ribose,
  deoxyribose, linked sugars, Fischer D-glucose, and glucopyranose chair forms. The furanose
  foreground edges rotate with the sucrose ring. Added C2 ketose Fischer projections,
  maltotriose and branched glycosides, fitted SVG output and `haworth --cdml`.
  Authored sugar positions use portable CDML centimeter coordinates.
- Added a phosphoinositide source set and matched-layout generator for PIP2, DAG, and IP3. It
  maps all 46 DAG atoms and all 24 IP3 atoms from PIP2, including the charge-changing cleavage
  oxygen, while preserving native graph and stereo records.
- Added bounded native coordinate repair for non-endpoint atom-to-bond clearance while retaining
  source graph metadata and stereochemical facts. Alpha-amanitin and rifampicin now convert and
  render through the public CLI with complete source-bond SVG ink.
- Added a slide-scale POPC contract with `line_width="2"`, `bond_width="8"`, and
  `wedge_width="12"`. It preserves the Z double-bond carrier marks, visibly separated double
  lanes, and the hashed glycerol stereobond at a 680-pixel panel width.
- Added chlorophyll a and b coordination examples with four glyph-clipped dashed Mg-N links
  inside the ordinary document page.

### Developer Tests and Notes

- Verified all 23 fatty acids and tetraglycine against PubChem standard InChIs.
  The [gallery checks](GLYPH_BOND_MEASUREMENT.md#skeletal-gallery-checks)
  measure native glyphs and bonds, then count hydrogen-bond dashes in the
  decoded WebP plates. Moved endpoint clipping into its own Rust module.
- Track the original H01-H15 work and related chemistry checks in the
  [Ferrum 26.12 handoff checklist](active_plans/audits/ferrum_26_12_handoff_checklist.md).
- Record [BIOL 301 acceptance failures](active_plans/audits/ferrum_26_12_handoff.md#biol-301-acceptance-recheck)
  for mixed stereo export, drawn bond geometry, clipped tails and the PIP2 reference structure.
- The Atkinson comparison tool uses the same Cargo source fingerprint as the
  local runtime. It runs in a source tree without repository history.
- Retired the obsolete structural parser tests. The public CLI check exercises
  short-code xylose and rejects an unconfigured bridge in both output formats.

- Consolidated Qt group materialization into one workflow for Me, NO2 and OMe.
  Whole-field comparisons distinguish C3H8 from C3H8O in the molecule report.
- The Haworth audit rerenders 16 graph projections and four catalog sugars. It checks
  stereochemistry, front profiles, carbon junctions, stroke widths and glyph clearance.
  It writes vector SVGs and JSON measurements under `output/haworth/`. Removed redundant
  line-intersection checks and replaced an SVG inequality check with catalog face checks.
  Local 16x captures resolve the shoulder taper. Out-of-bounds cross-section samples now
  produce native booleans so all measurement results serialize to JSON.
- Pruned duplicate Rust, PyO3, Qt and measurement tests, the old Qt documentation
  ordering check and hard-coded glyph snapshots. Kept the live Atkinson metric
  exporter for comparison with Qt and the final SVG and WebP measurements.
- Made the native Rust and Qt measurement runners locate Ferrum from their script paths
  so they also run in a standalone source tree.
- Replaced the BIOL 301 checklist with [autonomous acceptance checks](active_plans/audits/ferrum_26_12_handoff.md#autonomous-acceptance-checks)
  for sugar projections, ATP, morphine and POPC. Documented the charged ATP reproduction
  and the preference for direct artifacts without HTML galleries or embedded Base64.
- Added an external Rust consumer and decoded SVG, PNG, RGBA, and WebP checks for label and bond
  geometry, reaction timing, and looping playback.
- Added staged consumer, materialized-fixture, strict Qt, font-catalog, and decoded-gallery
  checks. Final acceptance remains recorded in the reaction choreography progress ledger.
- Added Rust native-adapter, public CLI, and protocol regressions for direct and SDF stereo,
  coordinate stereo retention, selected-root and batch V2000 export reopen, skeletal OH output,
  static underlays, carbohydrate projections, slide-scale POPC, complex molecular depictions,
  mixed eicosanoid stereo, and sulfoxide lone-pair semantics.

## 2026-10-11

### Fixes and Maintenance

- Synchronized shared style guides, tests, and repository support files from the starter template.
