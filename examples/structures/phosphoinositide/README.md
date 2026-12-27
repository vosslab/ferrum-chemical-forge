# Matched phosphoinositide cleavage views

This example supplies verified native SMILES for PI(4,5)P2, its DAG product,
and its IP3 product. Run the generator through Ferrum's selected local runtime.

```bash
source source_me.sh && python3 examples/structures/phosphoinositide/generate_matched_views.py \
  --output-dir /private/tmp/ferrum-phosphoinositide
build/bin/ferrum render /private/tmp/ferrum-phosphoinositide/pip2_18_0_20_4.cdml \
  --output /private/tmp/ferrum-phosphoinositide/pip2.svg
```

The generator uses a shared anchor, 36-point bond scale, and a 600 by 400 mm
page so the lecture-scale lipids do not crowd or clip. It confirms the
expected atom, bond, and tetrahedral-center counts, then copies every mapped
PIP2 coordinate into DAG or IP3. That includes the full DAG glycerol and acyl
arms, and the complete retained inositol-phosphate head group. The transient
two-point rotation only gives the native product an initial orientation; it is
not relied on for the final correspondence.

The reaction map copies each parent wedge/hash direction onto its equivalent
product bond and independently verifies it. The generator also verifies the
unchanged stereo-semantics records, exact mapped-coordinate equality,
nonbonded-center clearance, and page margins. Formal charge may change at the
cleavage oxygen, but its atom and coordinate remain mapped; the source CDML
retains the product's own charge and stereochemical semantics.

The structures come from PubChem CIDs 5497157, 6438587, and 21761708.
