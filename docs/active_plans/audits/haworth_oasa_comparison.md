# Haworth comparison with OASA

The December 26 comparison used the same 336 code, ring and anomer combinations
in [Ferrum's gallery](../../galleries/HAWORTH_GALLERY.md) and in the local BKChem-OASA
checkout. Both produced every case. We compared attachment sites, substituent
faces and the order of letters in each group. Ferrum's [ink checks](../../GLYPH_BOND_MEASUREMENT.md#haworth-projections)
measure the finished vectors. They run without the OASA checkout.

## Space inside the ring

OASA's `haworth/renderer_layout.py` contains a 90% size rule for two or more
interior groups. Its active `renderer.render_from_code` path with optional H
hidden emitted 2,152 text operations at size 12. The earlier rule survived
in the source but did not run on any of these sugars.

We measured the closest approach between each inward group and unrelated
ink, excluding the group's own connector and including all its letters.
The test isolated the rendered layers at four samples per drawing point.
Of the initial 96 projections, 32 had multiple interior groups. Their closest
clearance improved in all 32 when the groups used 90% size.

| Ferrum trial on those 32 | Smallest clearance in points | Median in points |
| --- | ---: | ---: |
| Full size | 2.36 | 2.83 |
| Interior groups at 90% | 3.72 | 3.89 |
| 90% with side-aware hydrogen placement | 4.25 | 5.59 |

In that trial, the nearest unrelated ink to C5's CH2OH in alpha-L-allopyranose
moved from 2.48 to 4.25 points away. A condensed CH2OH counts once and both
atoms scale together. The connector targets the carbon.

The December 27 gallery has 92 drawings with 90% interior labels and 32
with 75% interior labels. The latter all have a CHOH-CH2OH arm inside a
pyranose. The original placement only examined immediate ring neighbors,
missing the labels beyond the CHOH junction. The renderer now follows that
branch. The ring grows uniformly and the OH and CH2OH separate vertically.
In both anomers of L-glycero-L-allo and D-glycero-L-manno, the interior
letters measured 25 or 26 samples high against 34 for the ring oxygen.

Across all 32 inward arms, the center of the hydroxyl O sat 7.38 drawing
points below the C of CH2OH. The closest unrelated ink was 5.30 points
from the hydroxyl and 12.25 points from CH2OH, using the same four samples
per point. One shared placement worked for both wedge directions.

Exterior hydroxyls prefer the hydrogen farther from the ring center. Interior
hydroxyls prefer it away from the shoulder. The joint label solver can reverse
either choice for clearance. This keeps OASA's paired OH and HO typography
without a list of exceptions for particular sugars or fixed slot offsets.

## Seven-carbon configurations

The OASA tests `test_heptose_pyranose` and `test_heptose_furanose` both use
`ARLRRDM` and count 14 heavy atoms. Ferrum also verifies the faces at the
ring, then walks every external CHOH to its terminal CH2OH. The orientation
of the three visible ligands together with the solid or hashed bond must
recover the Fischer configuration at each center.

The two renderers agree on all ring substituent faces for 256 drawings. All
80 differences involve aldoheptoses. OASA uses the final D/L marker for the
anomer and for some chain directions. In Ferrum, C2-C5 give the inner
configurational prefix and C6 supplies the glycero prefix. C5 therefore
determines alpha or beta. The actual ring-closing carbon determines the
tail face. See [IUPAC 2-Carb-4](https://iupac.qmul.ac.uk/2carb/03n04.html)
and [2-Carb-6](https://iupac.qmul.ac.uk/2carb/06n07.html).

The [local data](../../../data/sugar_codes.yaml) used the D-series order
of names for both L-configured C2-C5 blocks. This mismatched 16 names to
codes. For example, [CID 129824786](https://pubchem.ncbi.nlm.nih.gov/compound/129824786)
has 2S,3S,4R,5S,6R and corresponds to `ALLRLDM`. The old row had
`ARRLLDM`, which describes [CID 71355983](https://pubchem.ncbi.nlm.nih.gov/compound/71355983).

All 32 aldoses and 16 2-ketoses were looked up by configured open-chain SMILES
through [PubChem PUG REST](https://pubchem.ncbi.nlm.nih.gov/docs/pug-rest).
A second lookup by CID returned matching InChIs and systematic configurations
for all 48. The corresponding alpha and beta drawings share one open-chain
identifier. The gallery excludes 3-ketoses and deoxy variants.

## Full sugar table check

On December 26, all 106 [Fischer codes](../../../data/sugar_codes.yaml) were
checked against the open-chain records in PubChem. The check built a chain
in carbon order from each code and compared its standard InChI with the one
returned by CID. All 106 matched, including both natural 3-heptuloses. This
also agreed with the updated biology-problems sugar table.

Relative to the BKChem-OASA table, 28 names changed across the same 106
codes. The configuration errors account for 18 of them. The other ten
changes correct nomenclature and spelling.

| Group | Rows | Correction |
| --- | ---: | --- |
| Aldoheptoses | 16 | Derive the inner prefix from C2-C5 for both glycero series. |
| L-ketohexoses | 2 | Assign `MKLLLM` to L-psicose and `MKRRLM` to L-tagatose. |
| 3-ketohexoses | 8 | Use ribo, arabino, xylo or lyxo from C2, C4 and C5. |
| Spelling | 2 | Use dihydroxyacetone and D-manno-2-heptulose. |

For example, `MLKRDM` has a left, right, right Fischer pattern, matching
D-arabinose. It denotes [D-arabino-3-hexulose](https://pubchem.ncbi.nlm.nih.gov/compound/53650133).
The oxygen at C3 is part of the ketone. C2's absolute descriptor is R here
because the carbonyl lies below C2. The [reference tests](../../../tests/test_biomolecule_reference_data.py)
derive the 3-ketose prefixes from the aldose series to catch transpositions.

## Comparison by code and ring

Each row records both anomers from the December 26 comparison. Numbers
are **carbon positions** and a dash means none. The face column lists
sites where OASA and Ferrum depict opposite directions. The two lettering
columns list changes in reading order alone
(OH versus HO or CH2OH versus HOH2C), indexed by the labeled carbon or the
carbon carrying the hydroxyl. There were 416 such differences among 1,816
groups. Compact lists the ring positions that used 90% labels in that trial.
See [space inside the ring](#space-inside-the-ring) for the current sizes.

| Code | Ring | Different face | Alpha lettering | Beta lettering | Compact |
| --- | --- | --- | --- | --- | --- |
| `ALDM` | furanose | - | - | - | - |
| `ALLM` | furanose | - | - | - | 2, 3 |
| `ARDM` | furanose | - | - | - | - |
| `ARLM` | furanose | - | - | - | - |
| `ALLDM` | furanose | - | - | - | 2, 3 |
| `ALLDM` | pyranose | - | 2, 3 | 2, 3 | 2, 3 |
| `ALLLM` | furanose | - | 4 | 4 | 2, 3 |
| `ALLLM` | pyranose | - | 2, 3 | 2, 3 | 2, 3 |
| `ALRDM` | furanose | - | - | - | - |
| `ALRDM` | pyranose | - | 2 | 2 | - |
| `ALRLM` | furanose | - | 4 | 4 | - |
| `ALRLM` | pyranose | - | 2 | 2 | - |
| `ARLDM` | furanose | - | - | - | - |
| `ARLDM` | pyranose | - | 3 | 3 | - |
| `ARLLM` | furanose | - | 4 | 4 | - |
| `ARLLM` | pyranose | - | 3 | 3 | - |
| `ARRDM` | furanose | - | - | - | - |
| `ARRDM` | pyranose | - | - | - | - |
| `ARRLM` | furanose | - | 4 | 4 | - |
| `ARRLM` | pyranose | - | - | - | - |
| `MKLDM` | furanose | - | - | - | - |
| `MKLLM` | furanose | - | - | - | 3, 4 |
| `MKRDM` | furanose | - | - | - | - |
| `MKRLM` | furanose | - | - | - | - |
| `ALLLDM` | furanose | - | 5 | 5 | 2, 3 |
| `ALLLDM` | pyranose | - | 2, 3 | 2, 3 | 2, 3 |
| `ALLLLM` | furanose | - | 5 | 5 | 2, 3 |
| `ALLLLM` | pyranose | - | 2, 3 | 2, 3 | 2, 3, 5 |
| `ALLRDM` | furanose | - | 6 | 6 | 2, 3 |
| `ALLRDM` | pyranose | - | 2, 3 | 2, 3 | 2, 3 |
| `ALLRLM` | furanose | - | 6 | 6 | 2, 3 |
| `ALLRLM` | pyranose | - | 2, 3 | 2, 3 | 2, 3, 5 |
| `ALRLDM` | furanose | - | 3, 5 | 3, 5 | - |
| `ALRLDM` | pyranose | - | 2 | 2 | - |
| `ALRLLM` | furanose | - | 3, 5 | 3, 5 | - |
| `ALRLLM` | pyranose | - | 2 | 2 | 2, 5 |
| `ALRRDM` | furanose | - | 6 | 6 | - |
| `ALRRDM` | pyranose | - | 2 | 2 | - |
| `ALRRLM` | furanose | - | 6 | 6 | - |
| `ALRRLM` | pyranose | - | 2 | 2 | 2, 5 |
| `ARLLDM` | furanose | - | 5 | 5 | - |
| `ARLLDM` | pyranose | - | 3 | 3 | - |
| `ARLLLM` | furanose | - | 5 | 5 | - |
| `ARLLLM` | pyranose | - | 3 | 3 | 3, 5 |
| `ARLRDM` | furanose | - | 6 | 6 | - |
| `ARLRDM` | pyranose | - | 3 | 3 | - |
| `ARLRLM` | furanose | - | 6 | 6 | - |
| `ARLRLM` | pyranose | - | 3 | 3 | 3, 5 |
| `ARRLDM` | furanose | - | 3, 5 | 3, 5 | - |
| `ARRLDM` | pyranose | - | - | - | - |
| `ARRLLM` | furanose | - | 3, 5 | 3, 5 | - |
| `ARRLLM` | pyranose | - | - | - | - |
| `ARRRDM` | furanose | - | 6 | 6 | - |
| `ARRRDM` | pyranose | - | - | - | - |
| `ARRRLM` | furanose | - | 6 | 6 | - |
| `ARRRLM` | pyranose | - | - | - | - |
| `MKLLDM` | furanose | - | - | - | 3, 4 |
| `MKLLDM` | pyranose | - | 3, 4 | 3, 4 | 3, 4 |
| `MKLLLM` | furanose | - | 5 | 5 | 3, 4 |
| `MKLLLM` | pyranose | - | 3, 4 | 3, 4 | 3, 4 |
| `MKLRDM` | furanose | - | - | - | - |
| `MKLRDM` | pyranose | - | 3 | 3 | - |
| `MKLRLM` | furanose | - | 5 | 5 | - |
| `MKLRLM` | pyranose | - | 3 | 3 | - |
| `MKRLDM` | furanose | - | - | - | - |
| `MKRLDM` | pyranose | - | 4 | 4 | - |
| `MKRLLM` | furanose | - | 5 | 5 | - |
| `MKRLLM` | pyranose | - | 4 | 4 | - |
| `MKRRDM` | furanose | - | - | - | - |
| `MKRRDM` | pyranose | - | - | - | - |
| `MKRRLM` | furanose | - | 5 | 5 | - |
| `MKRRLM` | pyranose | - | - | - | - |
| `ALLLLDM` | furanose | 1, 4 | 5, 7 | 5, 7 | 2, 3 |
| `ALLLLDM` | pyranose | 1, 5 | 2, 3 | 2, 3 | 2, 3 |
| `ALLLLLM` | furanose | - | - | - | 2, 3 |
| `ALLLLLM` | pyranose | - | 2, 3, 7 | 2, 3, 7 | 2, 3 |
| `ALLLRDM` | furanose | 4 | 5, 7 | 5, 7 | 2, 3 |
| `ALLLRDM` | pyranose | - | 2, 3, 6, 7 | 2, 3, 6, 7 | 2, 3 |
| `ALLLRLM` | furanose | 1 | - | - | 2, 3 |
| `ALLLRLM` | pyranose | 1, 5 | 2, 3, 6 | 2, 3, 6 | 2, 3 |
| `ALLRLDM` | furanose | 1 | 5, 6 | 5, 6 | 2, 3 |
| `ALLRLDM` | pyranose | 1, 5 | 2, 3 | 2, 3 | 2, 3 |
| `ALLRLLM` | furanose | 4 | 6, 7 | 6, 7 | 2, 3 |
| `ALLRLLM` | pyranose | - | 2, 3, 7 | 2, 3, 7 | 2, 3 |
| `ALLRRDM` | furanose | - | 5, 6 | 5, 6 | 2, 3 |
| `ALLRRDM` | pyranose | - | 2, 3, 6, 7 | 2, 3, 6, 7 | 2, 3 |
| `ALLRRLM` | furanose | 1, 4 | 6, 7 | 6, 7 | 2, 3 |
| `ALLRRLM` | pyranose | 1, 5 | 2, 3, 6 | 2, 3, 6 | 2, 3 |
| `ALRLLDM` | furanose | 1, 4 | 5, 7 | 5, 7 | - |
| `ALRLLDM` | pyranose | 1, 5 | 2 | 2 | - |
| `ALRLLLM` | furanose | - | - | - | - |
| `ALRLLLM` | pyranose | - | 2, 7 | 2, 7 | - |
| `ALRLRDM` | furanose | 4 | 5, 7 | 5, 7 | - |
| `ALRLRDM` | pyranose | - | 2, 6, 7 | 2, 6, 7 | - |
| `ALRLRLM` | furanose | 1 | - | - | - |
| `ALRLRLM` | pyranose | 1, 5 | 2, 6 | 2, 6 | - |
| `ALRRLDM` | furanose | 1 | 5, 6 | 5, 6 | - |
| `ALRRLDM` | pyranose | 1, 5 | 2 | 2 | - |
| `ALRRLLM` | furanose | 4 | 6, 7 | 6, 7 | - |
| `ALRRLLM` | pyranose | - | 2, 7 | 2, 7 | - |
| `ALRRRDM` | furanose | - | 5, 6 | 5, 6 | - |
| `ALRRRDM` | pyranose | - | 2, 6, 7 | 2, 6, 7 | - |
| `ALRRRLM` | furanose | 1, 4 | 6, 7 | 6, 7 | - |
| `ALRRRLM` | pyranose | 1, 5 | 2, 6 | 2, 6 | - |
| `ARLLLDM` | furanose | 1, 4 | 5, 7 | 5, 7 | - |
| `ARLLLDM` | pyranose | 1, 5 | 3 | 3 | - |
| `ARLLLLM` | furanose | - | - | - | - |
| `ARLLLLM` | pyranose | - | 3, 7 | 3, 7 | - |
| `ARLLRDM` | furanose | 4 | 5, 7 | 5, 7 | - |
| `ARLLRDM` | pyranose | - | 3, 6, 7 | 3, 6, 7 | - |
| `ARLLRLM` | furanose | 1 | - | - | - |
| `ARLLRLM` | pyranose | 1, 5 | 3, 6 | 3, 6 | - |
| `ARLRLDM` | furanose | 1 | 5, 6 | 5, 6 | - |
| `ARLRLDM` | pyranose | 1, 5 | 3 | 3 | - |
| `ARLRLLM` | furanose | 4 | 6, 7 | 6, 7 | - |
| `ARLRLLM` | pyranose | - | 3, 7 | 3, 7 | - |
| `ARLRRDM` | furanose | - | 5, 6 | 5, 6 | - |
| `ARLRRDM` | pyranose | - | 3, 6, 7 | 3, 6, 7 | - |
| `ARLRRLM` | furanose | 1, 4 | 6, 7 | 6, 7 | - |
| `ARLRRLM` | pyranose | 1, 5 | 3, 6 | 3, 6 | - |
| `ARRLLDM` | furanose | 1, 4 | 5, 7 | 5, 7 | - |
| `ARRLLDM` | pyranose | 1, 5 | - | - | - |
| `ARRLLLM` | furanose | - | - | - | - |
| `ARRLLLM` | pyranose | - | 7 | 7 | - |
| `ARRLRDM` | furanose | 4 | 5, 7 | 5, 7 | - |
| `ARRLRDM` | pyranose | - | 6, 7 | 6, 7 | - |
| `ARRLRLM` | furanose | 1 | - | - | - |
| `ARRLRLM` | pyranose | 1, 5 | 6 | 6 | - |
| `ARRRLDM` | furanose | 1 | 5, 6 | 5, 6 | - |
| `ARRRLDM` | pyranose | 1, 5 | - | - | - |
| `ARRRLLM` | furanose | 4 | 6, 7 | 6, 7 | - |
| `ARRRLLM` | pyranose | - | 7 | 7 | - |
| `ARRRRDM` | furanose | - | 5, 6 | 5, 6 | - |
| `ARRRRDM` | pyranose | - | 6, 7 | 6, 7 | - |
| `ARRRRLM` | furanose | 1, 4 | 6, 7 | 6, 7 | - |
| `ARRRRLM` | pyranose | 1, 5 | 6 | 6 | - |
| `MKLLLDM` | furanose | - | 6 | 6 | 3, 4 |
| `MKLLLDM` | pyranose | - | 3, 4 | 3, 4 | 3, 4 |
| `MKLLLLM` | furanose | - | 6 | 6 | 3, 4 |
| `MKLLLLM` | pyranose | - | 3, 4 | 3, 4 | 3, 4, 6 |
| `MKLLRDM` | furanose | - | 7 | 7 | 3, 4 |
| `MKLLRDM` | pyranose | - | 3, 4 | 3, 4 | 3, 4 |
| `MKLLRLM` | furanose | - | 7 | 7 | 3, 4 |
| `MKLLRLM` | pyranose | - | 3, 4 | 3, 4 | 3, 4, 6 |
| `MKLRLDM` | furanose | - | 4, 6 | 4, 6 | - |
| `MKLRLDM` | pyranose | - | 3 | 3 | - |
| `MKLRLLM` | furanose | - | 4, 6 | 4, 6 | - |
| `MKLRLLM` | pyranose | - | 3 | 3 | 3, 6 |
| `MKLRRDM` | furanose | - | 7 | 7 | - |
| `MKLRRDM` | pyranose | - | 3 | 3 | - |
| `MKLRRLM` | furanose | - | 7 | 7 | - |
| `MKLRRLM` | pyranose | - | 3 | 3 | 3, 6 |
| `MKRLLDM` | furanose | - | 6 | 6 | - |
| `MKRLLDM` | pyranose | - | 4 | 4 | - |
| `MKRLLLM` | furanose | - | 6 | 6 | - |
| `MKRLLLM` | pyranose | - | 4 | 4 | 4, 6 |
| `MKRLRDM` | furanose | - | 7 | 7 | - |
| `MKRLRDM` | pyranose | - | 4 | 4 | - |
| `MKRLRLM` | furanose | - | 7 | 7 | - |
| `MKRLRLM` | pyranose | - | 4 | 4 | 4, 6 |
| `MKRRLDM` | furanose | - | 4, 6 | 4, 6 | - |
| `MKRRLDM` | pyranose | - | - | - | - |
| `MKRRLLM` | furanose | - | 4, 6 | 4, 6 | - |
| `MKRRLLM` | pyranose | - | - | - | - |
| `MKRRRDM` | furanose | - | 7 | 7 | - |
| `MKRRRDM` | pyranose | - | - | - | - |
| `MKRRRLM` | furanose | - | 7 | 7 | - |
| `MKRRRLM` | pyranose | - | - | - | - |
