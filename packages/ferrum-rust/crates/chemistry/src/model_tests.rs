//! Structure and validation tests for owned chemistry graphs.

use super::*;

fn carbon(aromatic: bool) -> MolAtom {
    MolAtom::new(
        AtomicNumber::try_from(6).expect("carbon is supported"),
        Some(0),
        None,
        None,
        aromatic,
    )
    .expect("valid atom")
}

#[test]
fn rejects_unsupported_atom_and_bond_values() {
    assert_eq!(
        AtomicNumber::try_from(0),
        Err(MolGraphError::UnsupportedAtomicNumber { value: 0 })
    );
    assert_eq!(
        AtomicNumber::try_from(119),
        Err(MolGraphError::UnsupportedAtomicNumber { value: 119 })
    );
    assert_eq!(
        BondOrder::try_from(5),
        Err(MolGraphError::UnsupportedBondOrder { value: 5 })
    );
}

#[test]
fn rejects_invalid_bond_endpoints_and_duplicate_edges() {
    let atom = carbon(false);
    assert_eq!(
        MolGraph::new(
            vec![atom.clone()],
            vec![MolBond::new(0, 1, BondOrder::Single, false)],
            None,
        ),
        Err(MolGraphError::EndpointOutOfRange {
            start: 0,
            end: 1,
            atom_count: 1,
        })
    );
    assert_eq!(
        MolGraph::new(
            vec![atom.clone(), atom.clone()],
            vec![
                MolBond::new(0, 1, BondOrder::Single, false),
                MolBond::new(1, 0, BondOrder::Double, false),
            ],
            None,
        ),
        Err(MolGraphError::DuplicateBond { start: 0, end: 1 })
    );
    assert_eq!(
        MolGraph::new(
            vec![atom],
            vec![MolBond::new(0, 0, BondOrder::Single, false)],
            None,
        ),
        Err(MolGraphError::SelfBond { atom: 0 })
    );
}

#[test]
fn stereo_references_follow_endpoint_connectivity_in_any_record_order() {
    let butene = |pair| {
        MolGraph::new(
            vec![carbon(false); 4],
            vec![
                MolBond::new(0, 1, BondOrder::Double, false).with_stereo_facts(
                    BondStereo::Z,
                    BondDirection::None,
                    Some(pair),
                ),
                MolBond::new(2, 0, BondOrder::Single, false),
                MolBond::new(1, 3, BondOrder::Single, false),
            ],
            None,
        )
    };
    assert!(butene((2, 3)).is_ok());
    assert_eq!(butene((3, 2)), Err(MolGraphError::InvalidStereoReferences));
}

#[test]
fn public_directed_bonds_preserve_each_supported_direction() {
    for direction in [
        BondDirection::BeginWedge,
        BondDirection::BeginDash,
        BondDirection::EndUpRight,
        BondDirection::EndDownRight,
    ] {
        let bond = MolBond::directed(2, 0, BondOrder::Single, false, direction)
            .expect("supported directional single bond");
        assert_eq!((bond.start(), bond.end()), (2, 0));
        assert_eq!(bond.order(), BondOrder::Single);
        assert!(!bond.is_aromatic());
        assert_eq!(bond.direction(), direction);
    }
}

#[test]
fn public_ez_carriers_accept_an_aromatic_neighbor() {
    let bond = MolBond::directed(2, 0, BondOrder::Aromatic, true, BondDirection::EndUpRight)
        .expect("an aromatic E/Z carrier is valid");

    assert_eq!(bond.order(), BondOrder::Aromatic);
    assert!(bond.is_aromatic());
    assert_eq!(bond.direction(), BondDirection::EndUpRight);
}

#[test]
fn public_directed_bonds_refuse_unmodeled_or_invalid_requests() {
    assert_eq!(
        MolBond::directed(0, 1, BondOrder::Single, false, BondDirection::None),
        Err(MolBondDirectionError::DirectionRequired)
    );
    assert_eq!(
        MolBond::directed(0, 1, BondOrder::Single, false, BondDirection::Other),
        Err(MolBondDirectionError::UnsupportedDirection {
            direction: BondDirection::Other,
        })
    );
    assert_eq!(
        MolBond::directed(0, 1, BondOrder::Double, false, BondDirection::BeginWedge),
        Err(MolBondDirectionError::InvalidCarrier {
            direction: BondDirection::BeginWedge,
            order: BondOrder::Double,
            aromatic: false,
        })
    );
    assert_eq!(
        MolBond::directed(0, 1, BondOrder::Single, true, BondDirection::BeginDash),
        Err(MolBondDirectionError::InvalidCarrier {
            direction: BondDirection::BeginDash,
            order: BondOrder::Single,
            aromatic: true,
        })
    );
}

#[test]
fn graph_rejects_invalid_native_modeled_directions_but_accepts_other() {
    let plain = carbon(false);
    let wedge = MolBond::from_native(
        0,
        1,
        BondOrder::Double,
        false,
        BondStereo::None,
        BondDirection::BeginWedge,
        None,
    );
    assert_eq!(
        MolGraph::new(vec![plain.clone(), plain.clone()], vec![wedge], None),
        Err(MolGraphError::InvalidDirectionCarrier {
            bond_index: 0,
            direction: BondDirection::BeginWedge,
            order: BondOrder::Double,
            aromatic: false,
        })
    );

    let other = MolBond::from_native(
        0,
        1,
        BondOrder::Double,
        false,
        BondStereo::None,
        BondDirection::Other,
        None,
    );
    assert!(MolGraph::new(vec![plain.clone(), plain], vec![other], None).is_ok());
}

#[test]
fn aromaticity_is_independent_but_structurally_constrained() {
    let aromatic = carbon(true);
    let plain = carbon(false);
    let pre_kekulize = MolGraph::new(
        vec![aromatic.clone(), aromatic.clone()],
        vec![MolBond::new(0, 1, BondOrder::Aromatic, true)],
        None,
    )
    .expect("pre-kekulized aromatic graph is valid");
    assert!(pre_kekulize.bonds()[0].is_aromatic());
    assert_eq!(pre_kekulize.bonds()[0].order(), BondOrder::Aromatic);
    assert_eq!(pre_kekulize.validate_kekulize_input(), Ok(()));
    let post_kekulize = MolGraph::new(
        vec![aromatic.clone(), aromatic.clone()],
        vec![MolBond::new(0, 1, BondOrder::Double, true)],
        None,
    )
    .expect("post-kekulize order retains aromaticity");
    assert_eq!(post_kekulize.bonds()[0].order(), BondOrder::Double);
    assert_eq!(
        post_kekulize.validate_kekulize_input(),
        Err(MolGraphError::KekulizeInputNeedsAromaticOrder {
            start: 0,
            end: 1,
            order: BondOrder::Double,
        })
    );
    assert_eq!(
        MolGraph::new(
            vec![aromatic.clone(), plain],
            vec![MolBond::new(0, 1, BondOrder::Single, true)],
            None,
        ),
        Err(MolGraphError::AromaticBondNeedsAromaticAtoms { start: 0, end: 1 })
    );
    assert_eq!(
        MolGraph::new(
            vec![aromatic.clone(), aromatic.clone()],
            vec![MolBond::new(0, 1, BondOrder::Triple, true)],
            None,
        ),
        Err(MolGraphError::InvalidAromaticBondOrder {
            order: BondOrder::Triple,
        })
    );
    assert_eq!(
        MolGraph::new(
            vec![aromatic.clone(), aromatic],
            vec![MolBond::new(0, 1, BondOrder::Aromatic, false)],
            None,
        ),
        Err(MolGraphError::AromaticOrderNeedsAromaticBond { start: 0, end: 1 })
    );
}

#[test]
fn coordinates_are_finite_and_all_or_none() {
    assert_eq!(
        Point2::new(f64::NAN, 0.0),
        Err(MolGraphError::NonFiniteCoordinate)
    );
    let coordinate = Point2::new(1.0, -2.0).expect("finite coordinate");
    assert_eq!(
        MolGraph::new(
            vec![carbon(false), carbon(false)],
            Vec::new(),
            Some(Coordinates::new(vec![coordinate])),
        ),
        Err(MolGraphError::IncompleteCoordinates {
            atom_count: 2,
            coordinate_count: 1,
        })
    );
}

#[test]
fn atom_facts_preserve_absent_and_present_values() {
    let absent = MolAtom::new(
        AtomicNumber::try_from(6).expect("carbon is supported"),
        None,
        None,
        None,
        false,
    )
    .expect("valid atom");
    let present = MolAtom::new(
        AtomicNumber::try_from(7).expect("nitrogen is supported"),
        Some(-3),
        Some(15),
        Some(2),
        true,
    )
    .expect("valid atom");
    assert_eq!(absent.formal_charge(), None);
    assert_eq!(absent.isotope(), None);
    assert_eq!(absent.explicit_hydrogens(), None);
    assert_eq!(present.formal_charge(), Some(-3));
    assert_eq!(present.isotope(), Some(15));
    assert_eq!(present.explicit_hydrogens(), Some(2));
}
