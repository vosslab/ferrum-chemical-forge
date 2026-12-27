//! Public Rust-boundary proof for V2000 tetrahedral import.

use std::path::Path;

use ferrum_chemistry::{AtomChirality, BondDirection, NativeChemEngine};

const FORWARD_WEDGE: &str = r#"
     RDKit          2D

  4  3  0  0  0  0  0  0  0  0999 V2000
   -1.2990   -0.7500    0.0000 C   0  0  0  0  0  0  0  0  0  0  0  0
    0.0000    0.0000    0.0000 C   0  0  0  0  0  0  0  0  0  0  0  0
    1.2990   -0.7500    0.0000 O   0  0  0  0  0  0  0  0  0  0  0  0
    0.0000    1.5000    0.0000 F   0  0  0  0  0  0  0  0  0  0  0  0
  2  1  1  1
  2  3  1  0
  2  4  1  0
M  END
$$$$
"#;

const HASHED_WEDGE: &str = r#"
     RDKit          2D

  4  3  0  0  0  0  0  0  0  0999 V2000
   -1.2990   -0.7500    0.0000 C   0  0  0  0  0  0  0  0  0  0  0  0
    0.0000    0.0000    0.0000 C   0  0  0  0  0  0  0  0  0  0  0  0
    1.2990   -0.7500    0.0000 O   0  0  0  0  0  0  0  0  0  0  0  0
    0.0000    1.5000    0.0000 F   0  0  0  0  0  0  0  0  0  0  0  0
  2  1  1  6
  2  3  1  0
  2  4  1  0
M  END
$$$$
"#;

#[test]
#[ignore = "requires FERRUM_CHEM_SDF_READ_ADAPTER naming a sealed native adapter"]
fn sealed_adapter_retains_v2000_wedge_and_hash_directions() {
    let adapter = std::env::var("FERRUM_CHEM_SDF_READ_ADAPTER")
        .expect("set FERRUM_CHEM_SDF_READ_ADAPTER to the sealed adapter path");
    let engine = NativeChemEngine::load(Path::new(&adapter)).expect("load sealed adapter");

    assert_imported_direction(&engine, FORWARD_WEDGE, BondDirection::BeginWedge);
    assert_imported_direction(&engine, HASHED_WEDGE, BondDirection::BeginDash);
}

fn assert_imported_direction(engine: &NativeChemEngine, source: &str, expected: BondDirection) {
    let records = engine.sdf_to_records(source).expect("import V2000 SDF");
    let [record] = records.as_slice() else {
        panic!("fixture must contain one record");
    };
    let graph = record.molecule().molecule();
    assert!(matches!(
        graph.atoms()[1].chirality(),
        AtomChirality::TetrahedralCw | AtomChirality::TetrahedralCcw
    ));
    assert_eq!(graph.bonds()[0].start(), 1);
    assert_eq!(graph.bonds()[0].end(), 0);
    assert_eq!(graph.bonds()[0].direction(), expected);
}
