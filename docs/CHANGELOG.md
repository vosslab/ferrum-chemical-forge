# Changelog

Earlier history begins in [CHANGELOG-2026-09a.md](CHANGELOG-2026-09a.md), whose
archive navigation continues chronologically back through 2026-08-11.

## 2026-12-26

### Additions and New Features

- Restored the sugar-code path in Rust. `ferrum haworth --sugar-code ALRLM
  --ring furanose --anomer beta` builds a configured graph for beta-L-xylofuranose.
  The CLI and Rust API share the editable CDML projection and SVG renderer.
- Added [HAWORTH_GALLERY.md](HAWORTH_GALLERY.md) and a linked glucopyranose plate in
  the README. The 24 comparison plates cover all 96 D/L and alpha/beta projections
  with at most one carbon outside the ring. The capture tool checks the Fischer
  configuration and rendered ink in temporary files. Only plates and short codes
  appear in the gallery.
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
