# Ferrum 26.12 handoff checklist

The [internal hydrogen](ferrum_26_12_handoff.md#internal-hydrogen-recheck)
and [ring crossing](ferrum_26_12_handoff.md#ring-crossing-recheck) checks
passed on CLI payload `43521feb5940`. The
[editable sugar export fix](ferrum_26_12_handoff.md#editable-sugar-exports)
used `56a6f1b2dbb6` after the independent review of `416fbee48903`.
The [handoff](ferrum_26_12_handoff.md#biol-301-acceptance-recheck)
records the original failures. H01-H15 refer to its [execution ledger](ferrum_26_12_handoff.md#execution-ledger).

## Bond anticipation and release

See the [motion brief, commands and measurements](ferrum_26_12_handoff.md#bond-anticipation-and-release).

- [x] Preserve the [wedge during compression](ferrum_26_12_handoff.md#wedge-during-compression)
  while the breaking stroke is intact. Check a hashed and a solid wedge.
- [x] Show a readable inward wind-up with the breaking bond still connected. Follow
  with one quicker outward release. Keep the scaffold steady and avoid repeated recoil.
- [x] Sample the endpoint distances and visible stroke through compression and release.
  Check enolase and an unrelated cleavage in another orientation. Preserve the chemical
  commit, authored paths, stereochemistry, and final products.
- [x] Have an independent agent review the exported loops at lecture speed. Check that
  the wind-up and snap read clearly without frame stepping, label collisions, or shake.
  Record the example commands and findings here.

An independent agent played enolase, HCl cleavage, proton transfer and the
combined glycolysis example at their encoded WebP durations and reviewed
the captured frames. The agent found a clear release without repeated shake
or label collisions. The long highlighted lead-in in enolase precedes the
93 ms compressed hold. The headless player used wall-clock timing after
QMovie failed to start. This check covers WebP playback only.

The [glycolysis gallery](../../galleries/GLYCOLYSIS_GALLERY.md) passed the decoded
WebP and SVG ink checks at 1,387 sample times across all ten reactions.
An independent review of the first four loops at encoded timing found
the Haworth projections clear and the departing H easy to track during
phosphate transfer. The kinase pause reads more subtly than the aldolase
break. Steps 2 and 4 cut between ring and open-chain drawings.

```bash
cd packages/ferrum-rust
cargo run --release --locked -p ferrum-api --example reaction_gallery -- ../../examples/reactions ../../output_reactions
```

## Internal hydrogen labels

- [x] Render the [three-atom NH example](ferrum_26_12_handoff.md#internal-hydrogen-labels-can-hide-bonds).
  Keep both C-N strokes and the nitrogen label legible in ordinary and skeletal views.
- [x] Exercise internal NH and CH labels in other orientations and independent inputs.
  Include a ring and a branched chain. Check the visible bonds and the exported graph.

## Configuration and export

Use the [reproduction commands](ferrum_26_12_handoff.md#reproduce-the-drawing-failures)
on each input. Compare the source, direct CDML, regenerated CDML and reimported
SMILES and V2000 by chemical identity. Atom order and the choice of slash notation can change.

- [x] **H02, prostaglandin E1.** Recover the E configuration at bond 6 from both
  SMILES exports. Preserve the adjacent tetrahedral centers.
- [x] **H02, thromboxane A2.** Recover both E at bond 6 and Z at bond 16 from both exports.
- [x] **H02, prostacyclin.** Recover both E at bond 6 and Z at bond 14 from both exports.
- [x] **H02, simple controls.** Round-trip `C/C=C/C` and `C/C=C\C`. Confirm the first
  stays trans and the second stays cis. Leave `CC=CC` unspecified.
- [x] **H14, mixed input.** The [binding cases](../../../packages/ferrum-rust/crates/api/python/tests/test_eicosanoid_stereo_binding.py)
  retain the configured centers and E/Z records for all three eicosanoids on insertion.
- [x] **H01, aromatic input.** R/S ibuprofen retains opposite configurations and distinct
  stereobonds. ATP retains all four ribose centers after aromatic normalization.
- [x] **H02, tetrahedral input.** The [stereo suite](../../../tests/e2e/e2e_stereo_depiction.py)
  distinguishes the R/S fluorohydrins and glucose anomers through conversion.
- [x] **H03, SDF import.** Reopened glucose anomers retain five centers. Only C1 changes,
  and the wedge or hash makes the distinction visible.
- [x] **H03, SDF export.** [Selected and batch V2000 exports](../../../tests/e2e/e2e_document_export_sdf_cli.py)
  preserve the two enantiomers when reopened.

## Geometry on the page

Inspect the SVG as published, with its original viewport. Match each double bond to its
two named ligands using the [signed-distance check](ferrum_26_12_handoff.md#reproduce-the-drawing-failures).
For tetrahedral centers, interpret the wedge or hash together with the drawn neighbor order.
Indices below apply to these fixtures only.

- [x] **H04, POPC cis bend.** Ligands 41 and 44 stay on the same side of bond 42
  before and after `coords`. Both strokes of that specific double bond remain distinct.
- [x] **H04, POPC fit.** Show both tails through their terminal carbons in both SVGs.
  Recheck atoms 49-51 at the right edge after `coords`.
- [x] **H04, glycerol.** POPC center 19 depicts the same configuration after layout,
  even when the three visible neighbors reverse their order on the page.
- [x] **H04, thromboxane A2.** After `coords`, ligands 15 and 18 stay on the same side
  of bond 16 and center 5 retains its configuration.
- [x] **H04, prostacyclin.** Include atom 0 in the direct rendering and preserve the
  configuration at center 5 after `coords`.
- [x] **H04, rifampicin.** In [the complex molecule fixture](../../../tests/e2e/e2e_complex_depictions.py),
  bonds 2, 25 and 49 each show opposite-side ligands in both drawings. Bond 4 stays Z.
- [x] **H04, equivalent inputs.** A second traversal of both rifampicin
  and alpha-amanitin keeps the same identity and draws clear chains before
  and after coordinate regeneration. The same checks cover alpha-amanitin
  imported from its standard InChI.
- [x] **H04, terminal chains.** EPA retains five Z bonds and DHA retains six.
  Both layouts keep the full chain on the page without crossing bonds.
- [x] **H04, glucose.** Regenerating direct and SDF coordinates keeps the labeled
  molecule on the page at normal bond scale and preserves the anomer distinction.
- [x] **H07, ethanol.** Hiding carbon labels leaves C-C and C-O connected and the
  terminal hydroxyl visible.
- [x] **H07, morphine.** Both layouts retain 21 atoms, 25 bonds and five directed
  stereobonds. The reordered input must also clear every bond crossing.
- [x] **H07, alpha-amanitin.** Skeletal rendering retains all 68 bonds and the
  sulfoxide record includes the lone pair.

## Highlights and matched structures

- [x] **PIP2 identity.** Correct centers 30-33 in [source.yaml](../../../examples/structures/phosphoinositide/source.yaml).
  Compare the neutral acid with [PubChem CID 5497157](https://pubchem.ncbi.nlm.nih.gov/compound/5497157)
  using the InChIKey in the handoff.
- [x] **IP3 configuration.** Run the [matched-view generator](../../../examples/structures/phosphoinositide/README.md).
  Read the final wedges at product centers 1-4 and verify agreement with
  [PubChem CID 21761708](https://pubchem.ncbi.nlm.nih.gov/compound/21761708).
- [x] **H02, cleavage exports.** The [CLI workflow](../../../tests/e2e/e2e_phosphoinositide.py)
  compares the reimported SMILES and V2000 identities for all three participants
  in direct, regenerated and matched drawings.
- [x] **Cleavage alignment.** After the parent correction, verify all 46 DAG and 24 IP3
  atom mappings, the cleavage oxygen charge, the retained cis bonds and page fit.
- [x] **H08, ATP highlights.** [Charged ATP](ferrum_26_12_handoff.md#charged-atp-reproduction)
  and neutral ATP retain the molecular strokes with three phosphorus colors and a bond highlight.
- [x] **H08, ATP labels.** The charged drawing separates all 39 labeled bond ends from
  the glyphs. Both terminal N and explicit NH2 give the adenine amino group.
- [x] **Chlorophyll a and b.** The [coordination example](../../../packages/ferrum-rust/crates/api/examples/coordination_chlorophyll.rs)
  places Mg inside the ring, with four dashed Mg-N links and all atoms on the page.

## Sugar identity and projections

Use the [projection suite](../../../tests/e2e/e2e_sugar_projections.py) and
[Haworth measurements](../../GLYPH_BOND_MEASUREMENT.md#haworth-projections).

- [x] **H09, new sugar cases.** C5 determines aldoheptose anomers. Deoxy ring
  sites are supported. A deoxy position beyond the ring closure fails explicitly.
- [x] **H13, Rust API.** The native adapter projected configured and linked
  sugars. Fischer drawing hydrogens and chair projections retained their stereochemistry.
- [x] **H05, glucose.** For `ARLRDM` in pyranose form, C2/C3/C4 OH point down/up/down
  and C5-CH2OH points up. C1 OH points down for alpha and up for beta.
- [x] **H06, reference data.** [Reference tests](../../../tests/test_biomolecule_reference_data.py)
  verify beta-D-fructofuranose and distinguish L-psicose `MKLLLM` from L-tagatose `MKRRLM`.
- [x] **H09, missing configuration.** Unspecified cellotetraose C1 is rejected.
  Configured beta-cellotetraose renders with four rings.
- [x] **H10, pentoses.** Beta-D-ribofuranose has OH down at C2 and C3. The deoxy
  form lacks C2 OH and retains C3 OH.
- [x] **H10, linked sugars.** Maltose and lactose retain the reducing-end configuration.
  Sucrose retains the fructose ring face when that ring rotates.
- [x] **H10, glycogen.** Trace all six rings and five bridges of the
  [branch fixture](../../../examples/structures/glycogen_branch.smi), including C1 to C6.
- [x] **H11, Fischer.** Glucose runs from CHO to CH2OH with OH right, left, right, right.
  Fructose and dihydroxyacetone place the carbonyl at C2.
- [x] **H12, chair.** Beta-D-glucopyranose has equatorial nonhydrogen substituents
  in the 4C1 chair. The alpha form has axial C1 OH.
- [x] **H13, Haworth output.** The [short-code gallery](../../galleries/HAWORTH_GALLERY.md)
  and graph/catalog runs passed 336 and 20 drawings respectively, including checks
  for label clearance, ring junctions and crossings.
- [x] **H13, editable exports.** [SMILES and V2000 readback](ferrum_26_12_handoff.md#editable-sugar-exports)
  preserves both glucose anomers and both ring forms through the catalog and sugar codes.

## Regression checks and closure

- [x] **H15, regression tests.** Extend the [lipid](../../../tests/e2e/e2e_lipid_strokes.py),
  complex molecule and stereo checks to catch wrong ligand sides, clipped tails and
  dropped configurations. Demonstrate that each check detects its original failure.
- [x] **H15, visible ink.** Reject each of the 20 [altered drawings](ferrum_26_12_handoff.md#drawn-configuration)
  while leaving the source chemistry intact. Check each projected bond on the page.
- [x] **H15, independent review.** Independent checks of the V2000 bond
  directions and reimported identity confirmed thromboxane centers 5, 10
  and 12 and rifampicin center 28. See the [build evidence](ferrum_26_12_handoff.md#repaired-build).
