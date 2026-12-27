use super::*;
use ferrum_document_projection::{
    DirectMoleculeGraphAtomFact, DirectMoleculeGraphAtomInput, DirectMoleculeGraphBondFact,
    NonAtomVertexFact, Point3V1,
};

fn atom(element: Option<&str>) -> DirectMoleculeGraphAtomFact {
    DirectMoleculeGraphAtomFact::new(DirectMoleculeGraphAtomInput {
        element: element.map(str::to_owned),
        position: Point3V1::new(2.0, 3.0, 0.0).expect("finite test point"),
        formal_charge: Some(1),
        isotope: Some(13),
        explicit_hydrogens: Some(1),
        valence: None,
        multiplicity: None,
        free_sites: None,
    })
}

fn facts(
    atoms: Vec<DirectMoleculeGraphAtomFact>,
    bonds: Vec<DirectMoleculeGraphBondFact>,
    non_atoms: Vec<NonAtomVertexFact>,
) -> DirectMoleculeGraphFacts {
    DirectMoleculeGraphFacts::new(atoms, bonds, non_atoms, true)
}

#[test]
fn lowers_supported_bond_orders_and_flips_document_y_coordinates() {
    for order in [BondOrder::Single, BondOrder::Double, BondOrder::Triple] {
        let lowered = lower_direct_molecule_graph(&facts(
            vec![atom(Some("C")), atom(Some("O"))],
            vec![DirectMoleculeGraphBondFact::new(
                DirectMoleculeGraphEndpoint::Atom(0),
                DirectMoleculeGraphEndpoint::Atom(1),
                Some(order),
                None,
            )],
            Vec::new(),
        ))
        .expect("supported bond lowers");
        let (graph, edges) = lowered.into_parts();
        assert_eq!(graph.atoms().len(), 2);
        assert_eq!(edges, vec![(0, 1)]);
        assert_eq!(
            graph.coordinates().expect("coordinates requested").points()[0].y(),
            -3.0
        );
    }
}

#[test]
fn refuses_every_non_atom_kind_and_closed_malformed_inputs() {
    for kind in [
        NonAtomVertexKindV1::CompactGroup,
        NonAtomVertexKindV1::MoleculeText,
        NonAtomVertexKindV1::Query,
    ] {
        assert!(matches!(
            lower_direct_molecule_graph(&facts(
                vec![atom(Some("C"))],
                Vec::new(),
                vec![NonAtomVertexFact::new(kind, 1)],
            )),
            Err(MoleculeGraphLoweringError::UnsupportedVertex { .. })
        ));
    }
    assert!(matches!(
        lower_direct_molecule_graph(&facts(Vec::new(), Vec::new(), Vec::new())),
        Err(MoleculeGraphLoweringError::EmptyMolecule)
    ));
    assert!(matches!(
        lower_direct_molecule_graph(&facts(vec![atom(None)], Vec::new(), Vec::new())),
        Err(MoleculeGraphLoweringError::MissingElement { .. })
    ));
    assert!(matches!(
        lower_direct_molecule_graph(&facts(vec![atom(Some("Nope"))], Vec::new(), Vec::new())),
        Err(MoleculeGraphLoweringError::InvalidElement { .. })
    ));
    for endpoint in [
        DirectMoleculeGraphEndpoint::NonAtom,
        DirectMoleculeGraphEndpoint::Unknown,
        DirectMoleculeGraphEndpoint::Missing,
        DirectMoleculeGraphEndpoint::Atom(9),
    ] {
        assert!(matches!(
            lower_direct_molecule_graph(&facts(
                vec![atom(Some("C"))],
                vec![DirectMoleculeGraphBondFact::new(
                    endpoint,
                    DirectMoleculeGraphEndpoint::Atom(0),
                    Some(BondOrder::Single),
                    None
                )],
                Vec::new(),
            )),
            Err(MoleculeGraphLoweringError::UnsupportedBondEndpoint { .. })
        ));
    }
    assert!(matches!(
        lower_direct_molecule_graph(&facts(
            vec![atom(Some("C"))],
            vec![DirectMoleculeGraphBondFact::new(
                DirectMoleculeGraphEndpoint::Atom(0),
                DirectMoleculeGraphEndpoint::Atom(0),
                Some(BondOrder::Single),
                Some(BondStyle::Wedge)
            )],
            Vec::new(),
        )),
        Err(MoleculeGraphLoweringError::UnsupportedBondStyle { .. })
    ));
    assert!(matches!(
        lower_direct_molecule_graph(&facts(
            vec![atom(Some("C"))],
            vec![DirectMoleculeGraphBondFact::new(
                DirectMoleculeGraphEndpoint::Atom(0),
                DirectMoleculeGraphEndpoint::Atom(0),
                None,
                None
            )],
            Vec::new(),
        )),
        Err(MoleculeGraphLoweringError::UnsupportedBondOrder { .. })
    ));
}

#[test]
fn chooses_closed_non_atom_category_precedence_regardless_of_source_order() {
    let refusal = lower_direct_molecule_graph(&facts(
        vec![atom(Some("C"))],
        Vec::new(),
        vec![
            NonAtomVertexFact::new(NonAtomVertexKindV1::Query, 1),
            NonAtomVertexFact::new(NonAtomVertexKindV1::MoleculeText, 2),
            NonAtomVertexFact::new(NonAtomVertexKindV1::CompactGroup, 3),
            NonAtomVertexFact::new(NonAtomVertexKindV1::CompactGroup, 4),
        ],
    ));
    assert!(matches!(
        refusal,
        Err(MoleculeGraphLoweringError::UnsupportedVertex {
            kind: "group",
            count: 2
        })
    ));
}

#[test]
fn validates_atom_facts_before_observer_and_coordinates_or_bonds() {
    let invalid_atom = atom(None);
    let malformed_bond = DirectMoleculeGraphBondFact::new(
        DirectMoleculeGraphEndpoint::Missing,
        DirectMoleculeGraphEndpoint::Atom(0),
        Some(BondOrder::Aromatic),
        Some(BondStyle::Wedge),
    );
    let mut observed = false;
    let result = lower_direct_molecule_graph_with_validated_atom(
        &facts(vec![invalid_atom], vec![malformed_bond], Vec::new()),
        |_| {
            observed = true;
            Ok::<(), ()>(())
        },
    );
    assert!(matches!(
        result,
        Err(MoleculeGraphLoweringWithAtomError::Lowering(
            MoleculeGraphLoweringError::MissingElement { atom_index: 0 }
        ))
    ));
    assert!(!observed);

    let mut callbacks = Vec::new();
    let result = lower_direct_molecule_graph_with_validated_atom(
        &facts(
            vec![atom(Some("C"))],
            vec![DirectMoleculeGraphBondFact::new(
                DirectMoleculeGraphEndpoint::Missing,
                DirectMoleculeGraphEndpoint::Atom(0),
                Some(BondOrder::Single),
                None,
            )],
            Vec::new(),
        ),
        |atom_index| {
            callbacks.push(atom_index);
            Ok::<(), ()>(())
        },
    );
    assert!(matches!(
        result,
        Err(MoleculeGraphLoweringWithAtomError::Lowering(
            MoleculeGraphLoweringError::UnsupportedBondEndpoint { bond_index: 0 }
        ))
    ));
    assert_eq!(callbacks, vec![0]);
}

#[test]
fn lowers_multiplicity_to_exact_radical_electron_count() {
    for (multiplicity, radical_electrons) in [
        (None, 0),
        (Some(1), 0),
        (Some(2), 1),
        (Some(4), 3),
        (Some(256), 255),
    ] {
        let input = DirectMoleculeGraphAtomInput {
            element: Some("C".to_owned()),
            position: Point3V1::new(0.0, 0.0, 0.0).expect("finite point"),
            formal_charge: None,
            isotope: None,
            explicit_hydrogens: Some(0),
            valence: None,
            multiplicity,
            free_sites: None,
        };
        let graph = lower_direct_molecule_graph(&facts(
            vec![DirectMoleculeGraphAtomFact::new(input)],
            Vec::new(),
            Vec::new(),
        ))
        .expect("representable multiplicity lowers");
        let (graph, _) = graph.into_parts();
        assert_eq!(graph.atoms()[0].radical_electrons(), radical_electrons);
        assert_eq!(graph.atoms()[0].explicit_hydrogens(), Some(0));
    }
    for multiplicity in [0, 257] {
        let input = DirectMoleculeGraphAtomInput {
            element: Some("C".to_owned()),
            position: Point3V1::new(0.0, 0.0, 0.0).expect("finite point"),
            formal_charge: None,
            isotope: None,
            explicit_hydrogens: None,
            valence: None,
            multiplicity: Some(multiplicity),
            free_sites: None,
        };
        assert!(matches!(
            lower_direct_molecule_graph(&facts(
                vec![DirectMoleculeGraphAtomFact::new(input)],
                Vec::new(),
                Vec::new(),
            )),
            Err(MoleculeGraphLoweringError::UnsupportedAtomFact { .. })
        ));
    }
}

#[test]
fn refuses_other_authored_atom_fields_and_unsupported_bond_orders() {
    for field in ["valence", "free_sites"] {
        let mut input = DirectMoleculeGraphAtomInput {
            element: Some("C".to_owned()),
            position: Point3V1::new(0.0, 0.0, 0.0).expect("finite point"),
            formal_charge: None,
            isotope: None,
            explicit_hydrogens: None,
            valence: None,
            multiplicity: None,
            free_sites: None,
        };
        match field {
            "valence" => input.valence = Some(4),
            "free_sites" => input.free_sites = Some(1),
            _ => unreachable!(),
        }
        assert!(matches!(
            lower_direct_molecule_graph(&facts(
                vec![DirectMoleculeGraphAtomFact::new(input)],
                Vec::new(),
                Vec::new(),
            )),
            Err(MoleculeGraphLoweringError::UnsupportedAtomFact { .. })
        ));
    }
    for order in [BondOrder::Aromatic, BondOrder::Other(7)] {
        assert!(matches!(
            lower_direct_molecule_graph(&facts(
                vec![atom(Some("C")), atom(Some("O"))],
                vec![DirectMoleculeGraphBondFact::new(
                    DirectMoleculeGraphEndpoint::Atom(0),
                    DirectMoleculeGraphEndpoint::Atom(1),
                    Some(order),
                    None,
                )],
                Vec::new(),
            )),
            Err(MoleculeGraphLoweringError::UnsupportedBondOrder { bond_index: 0 })
        ));
    }
}
