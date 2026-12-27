//! Public Rust-boundary proof for configured alkene layout.

use std::path::Path;

use ferrum_chemistry::{
    AtomicNumber, BondDirection, BondOrder, BondStereo, ChemEngine, MolAtom, MolBond, MolGraph,
    NativeChemEngine, Point2,
};

fn configured_butene(stereo: BondStereo) -> MolGraph {
    let carbon = AtomicNumber::from_symbol("C").expect("carbon");
    let atom = MolAtom::new(carbon, None, None, None, false).expect("valid carbon");
    MolGraph::new(
        vec![atom; 4],
        vec![
            MolBond::new(0, 1, BondOrder::Double, false).with_stereo_facts(
                stereo,
                BondDirection::None,
                Some((2, 3)),
            ),
            MolBond::new(0, 2, BondOrder::Single, false),
            MolBond::new(1, 3, BondOrder::Single, false),
        ],
        None,
    )
    .expect("configured butene graph")
}

fn ligands_share_double_bond_side(points: &[Point2]) -> bool {
    let axis_start = points[0];
    let axis_end = points[1];
    let side = |point: Point2| {
        (axis_end.x() - axis_start.x()) * (point.y() - axis_start.y())
            - (axis_end.y() - axis_start.y()) * (point.x() - axis_start.x())
    };
    let first_ligand_side = side(points[2]);
    let second_ligand_side = side(points[3]);
    assert!(
        first_ligand_side.abs() > f64::EPSILON && second_ligand_side.abs() > f64::EPSILON,
        "configured ligands must not lie on their double-bond axis"
    );
    first_ligand_side.is_sign_positive() == second_ligand_side.is_sign_positive()
}

#[test]
#[ignore = "requires FERRUM_CHEM_TEST_ADAPTER naming a sealed native adapter"]
fn native_layout_respects_the_reference_ligands_without_directional_marks() {
    let adapter = std::env::var("FERRUM_CHEM_TEST_ADAPTER")
        .expect("set FERRUM_CHEM_TEST_ADAPTER to the sealed adapter path");
    let engine = NativeChemEngine::load(Path::new(&adapter)).expect("load sealed adapter");

    for (stereo, together) in [
        (BondStereo::Z, true),
        (BondStereo::E, false),
        (BondStereo::Cis, true),
        (BondStereo::Trans, false),
    ] {
        let drawing = engine
            .generate_2d_coordinates(&configured_butene(stereo))
            .expect("native coordinates");
        assert_eq!(
            ligands_share_double_bond_side(drawing.points()),
            together,
            "{stereo:?}"
        );
    }
}
