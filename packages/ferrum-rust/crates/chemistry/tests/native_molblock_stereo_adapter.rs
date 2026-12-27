//! Public Rust-boundary proof for V2000 configured and unknown double bonds.

use std::path::Path;

use ferrum_chemistry::{MolblockVersion, NativeChemEngine, NativeTextOutputLimit, SdfRecord};

const CID_12563285: &str = "CC1=CC=C(C=C1)C=N/C(=C(/C(=O)N)\\N=CC2=CC=CC=C2)/C#N";

#[test]
#[ignore = "requires FERRUM_CHEM_TEST_ADAPTER naming a sealed native adapter"]
fn sealed_adapter_preserves_assigned_and_unknown_imines_through_v2000() {
    let adapter = std::env::var("FERRUM_CHEM_TEST_ADAPTER")
        .expect("set FERRUM_CHEM_TEST_ADAPTER to the sealed adapter path");
    let engine = NativeChemEngine::load(Path::new(&adapter)).expect("load sealed adapter");
    let source = engine
        .smiles_to_molecule(CID_12563285)
        .expect("import CID 12563285");

    let molblock = engine
        .molecule_to_molblock(
            source.molecule(),
            MolblockVersion::V2000,
            NativeTextOutputLimit::ADAPTER_MAXIMUM,
        )
        .expect("export V2000 molblock");
    let reopened = engine
        .molblock_to_molecule(&molblock)
        .expect("reopen V2000 molblock");
    assert_eq!(reopened.canonical_smiles(), source.canonical_smiles());

    let record = SdfRecord::new(source.molecule().clone(), "12563285", Vec::new())
        .expect("create SDF record");
    let sdf = engine
        .records_to_sdf(
            &[record],
            MolblockVersion::V2000,
            NativeTextOutputLimit::ADAPTER_MAXIMUM,
        )
        .expect("export V2000 SDF");
    let records = engine.sdf_to_records(&sdf).expect("reopen V2000 SDF");
    let [reopened_record] = records.as_slice() else {
        panic!("CID fixture must reopen as one record");
    };
    assert_eq!(
        engine
            .molecule_to_smiles(
                reopened_record.molecule().molecule(),
                NativeTextOutputLimit::ADAPTER_MAXIMUM,
            )
            .expect("write reopened SDF molecule"),
        source.canonical_smiles()
    );
}
