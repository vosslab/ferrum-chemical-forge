# Matched phosphoinositide cleavage views

This example supplies verified native SMILES for PI(4,5)P2, its DAG product,
and its IP3 product. Run the generator through Ferrum's selected local runtime.

```bash
source source_me.sh && python3 examples/structures/phosphoinositide/generate_matched_views.py \
  --output-dir /private/tmp/ferrum-phosphoinositide
build/bin/ferrum render /private/tmp/ferrum-phosphoinositide/pip2_18_0_20_4.cdml \
  --output /private/tmp/ferrum-phosphoinositide/pip2.svg
```

The generator uses a shared anchor, Ferrum's standard 24-point bonds and
12-point labels, and a 600 by 400 mm page. It confirms the expected atom, bond,
and tetrahedral-center counts, then copies every mapped PIP2 coordinate into
DAG or IP3. That includes the full DAG glycerol and acyl arms, and the complete
retained inositol-phosphate head group. The full map determines every final
product position.

Set `placement.bond_length` in [source.yaml](source.yaml) to override the default bond length in points.

The generator compares the full standard InChIKey with the PubChem record
for each participant. PubChem identifies the neutral PIP2 acid. The example
draws PIP2 with charge -5, DAG with charge 0 and IP3 with charge -6. It checks
the displayed species against its own isomeric SMILES before and after transfer.

Each product carries a wedge or hash that encodes the same retained
configuration as the parent. The generator checks that the coordinates match
across all 46 DAG atoms and all 24 IP3 atoms, verifies the configuration and
checks for crowding and clipping. Parent oxygen 23 aligns with neutral DAG
oxygen 23 and the negatively charged IP3 oxygen 10.

The [configuration tests](../../../tests/test_phosphoinositide_stereochemistry.py)
compare the neutral parent with [PubChem CID 5497157](https://pubchem.ncbi.nlm.nih.gov/compound/5497157).
They also check the four cis double bonds in [DAG](https://pubchem.ncbi.nlm.nih.gov/compound/6438587)
and all six ring centers in [IP3](https://pubchem.ncbi.nlm.nih.gov/compound/21761708).

## Mapped coordinate API

Start with the session and committed observation returned by
[`insert_smiles`](generate_matched_views.py). Match each product atom to one
distinct parent atom, then order the target points by the **product** atom
order. The example checks element identity and the retained bonds before
preparing the update. The caller supplies the chemical correspondence.

```python
product, = observation.projection.molecules
targets = mapped_points(product, parent, pairs)
prepared = ferrum_chem.prepare_mapped_coordinates_v1(
    observation, product.document_object_id, targets,
)
result = session.apply_molecule_coordinates_v1(observation.snapshot.revision, prepared)
placed = result.observation
```

Python accepts a built-in tuple of two-item tuples. Each component must be
a finite built-in integer or float. Supply all XY coordinates in scene points,
with positive Y down. The caller controls scale and placement. Check page fit
and label clearance in the destination drawing.

The [Rust builder](../../../packages/ferrum-rust/crates/document/src/chemistry/molecule_coordinate_generation_v1.rs)
takes a slice of `(f64, f64)` in that same order. Given the observed session,
a durable molecule ID and the mapped points, apply the prepared operation once.

```rust
use ferrum_document::{
    SessionOperation, SessionOperationV1, build_explicit_molecule_coordinate_update_v1,
};

let update = build_explicit_molecule_coordinate_update_v1(&observation, &molecule_id, &points)?;
let result = session.apply_document_operation_v1(
    observation.snapshot().revision(),
    SessionOperation::V1(SessionOperationV1::SetMoleculeAtomPositions { update }),
)?;
```

Both APIs retain the atom depths and recompute wedges, hashes and directional
carrier marks from the new positions. Incomplete coordinates, a collapsed
stereobond face or a conflicting E/Z placement fail during preparation. The
session checks the original revision and content digest when applying the
update. If another edit intervenes, get a new observation and rebuild the map.

The [CLI regression](../../../tests/e2e/e2e_phosphoinositide.py) exercises
direct conversion, `coords` and the mapped documents for all three participants.
It checks the published SVG and reimports both SMILES and V2000 exports.
