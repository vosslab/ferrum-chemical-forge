//! Tests for skeletal atom-label resolution.

use super::*;
use ferrum_document_projection::{BondEndpointV1, Point3V1, ProjectionLocalObjectKeyV1};

fn atom(element: &str, charge: Option<i32>, show: Option<VisibilityV1>) -> AtomProjectionV1 {
    atom_with_hydrogens(element, charge, None, None, show, None)
}

fn atom_with_hydrogens(
    element: &str,
    charge: Option<i32>,
    isotope: Option<u16>,
    explicit_hydrogens: Option<u16>,
    show: Option<VisibilityV1>,
    hydrogens: Option<VisibilityV1>,
) -> AtomProjectionV1 {
    AtomProjectionV1::new(
        DocumentObjectIdV1::from_entropy_bytes([6; 16]),
        ProjectionLocalObjectKeyV1::from_path_components(&[1]).expect("atom projection path"),
        Some("atom".to_owned()),
        1,
        Some(element.to_owned()),
        Point3V1::new(20.0, 30.0, 0.0).expect("finite atom point"),
        charge,
        isotope,
        explicit_hydrogens,
        None,
        None,
        None,
        None,
        None,
        Vec::new(),
        None,
        None,
        show,
        hydrogens,
        None,
    )
}

fn bond_to(atom: &AtomProjectionV1, order: BondOrder) -> BondProjectionV1 {
    bond_to_style(atom, order, DocumentBondStyle::Normal)
}

fn bond_to_style(
    atom: &AtomProjectionV1,
    order: BondOrder,
    style: DocumentBondStyle,
) -> BondProjectionV1 {
    BondProjectionV1::new(
        DocumentObjectIdV1::from_entropy_bytes([8; 16]),
        ProjectionLocalObjectKeyV1::from_path_components(&[2]).expect("bond projection path"),
        Some("bond".to_owned()),
        2,
        BondEndpointV1::resolved(
            "atom".to_owned(),
            atom.document_object_id().clone(),
            BondEndpointKindV1::Atom,
        )
        .expect("atom is a supported bond endpoint"),
        BondEndpointV1::resolved(
            "neighbor".to_owned(),
            DocumentObjectIdV1::from_entropy_bytes([7; 16]),
            BondEndpointKindV1::Atom,
        )
        .expect("atom is a supported bond endpoint"),
        Some("n1".to_owned()),
        Some(order),
        Some(style),
        None,
        false,
        None,
        None,
        None,
        None,
        None,
    )
}

#[test]
fn skeletal_profile_keeps_only_connected_plain_carbon_as_a_bond_vertex() {
    let profile = DepictionProfileV1::ferrum_default().with_skeletal_carbons();
    let carbon = atom("C", None, None);
    assert!(matches!(
        resolved_atom_visibility(&carbon, &[bond_to(&carbon, BondOrder::Single)], &profile),
        TargetVisibility::SkeletalCarbon
    ));
    let carbon_with_bookkeeping_hydrogen =
        atom_with_hydrogens("C", None, None, Some(1), None, None);
    assert!(matches!(
        resolved_atom_visibility(
            &carbon_with_bookkeeping_hydrogen,
            &[bond_to(
                &carbon_with_bookkeeping_hydrogen,
                BondOrder::Single
            )],
            &profile,
        ),
        TargetVisibility::SkeletalCarbon
    ));
    assert!(matches!(
        resolved_atom_visibility(&carbon, &[], &profile),
        TargetVisibility::Visible
    ));
}

#[test]
fn authored_hidden_plain_carbon_keeps_its_bond_vertex() {
    let carbon = atom("C", None, Some(VisibilityV1::Disabled));
    assert!(matches!(
        resolved_atom_visibility(
            &carbon,
            &[bond_to(&carbon, BondOrder::Single)],
            &DepictionProfileV1::ferrum_default(),
        ),
        TargetVisibility::SkeletalCarbon
    ));
}

#[test]
fn decorated_carbon_and_hidden_heteroatom_remain_explicitly_hidden() {
    let profile = DepictionProfileV1::ferrum_default().with_skeletal_carbons();
    assert!(matches!(
        resolved_atom_visibility(
            &atom("C", Some(1), Some(VisibilityV1::Disabled)),
            &[],
            &profile,
        ),
        TargetVisibility::Hidden { .. }
    ));
    assert!(matches!(
        resolved_atom_visibility(
            &atom("O", None, Some(VisibilityV1::Disabled)),
            &[],
            &profile,
        ),
        TargetVisibility::Hidden { .. }
    ));
}

#[test]
fn skeletal_isolated_atoms_keep_authored_hydrogens_and_infer_ordinary_neutral_counts() {
    let profile = DepictionProfileV1::ferrum_default().with_skeletal_carbons();
    let methane = atom("C", None, None);
    let ammonia = atom("N", None, None);
    let water = atom("O", None, None);
    let isotope = atom_with_hydrogens("C", None, Some(13), Some(4), None, None);
    let ammonium = atom_with_hydrogens("N", Some(1), None, Some(4), None, None);
    let explicit_zero = atom_with_hydrogens("C", None, None, Some(0), None, None);
    for (atom, expected) in [
        (&methane, 4),
        (&ammonia, 3),
        (&water, 2),
        (&isotope, 4),
        (&ammonium, 4),
        (&explicit_zero, 0),
    ] {
        assert_eq!(skeletal_terminal_hydrogens(atom, &[], &profile), expected);
    }
}

#[test]
fn skeletal_profile_shows_one_hydrogen_on_a_terminal_neutral_hydroxyl() {
    let oxygen = atom_with_hydrogens("O", None, None, Some(1), None, None);
    let profile = DepictionProfileV1::ferrum_default().with_skeletal_carbons();
    assert_eq!(
        skeletal_terminal_hydrogens(&oxygen, &[bond_to(&oxygen, BondOrder::Single)], &profile),
        1
    );
    let implicit_hydroxyl = atom_with_hydrogens("O", None, None, None, None, None);
    assert_eq!(
        skeletal_terminal_hydrogens(
            &implicit_hydroxyl,
            &[bond_to_style(
                &implicit_hydroxyl,
                BondOrder::Single,
                DocumentBondStyle::Wedge,
            )],
            &profile,
        ),
        1
    );
}

#[test]
fn skeletal_terminal_amine_shows_authored_or_inferred_hydrogens() {
    let profile = DepictionProfileV1::ferrum_default().with_skeletal_carbons();
    let inferred = atom_with_hydrogens("N", None, None, None, None, None);
    let authored = atom_with_hydrogens("N", None, None, Some(2), None, None);
    let unusual_authored = atom_with_hydrogens("N", None, None, Some(1), None, None);
    for (atom, expected) in [(&inferred, 2), (&authored, 2), (&unusual_authored, 1)] {
        assert_eq!(
            skeletal_terminal_hydrogens(atom, &[bond_to(atom, BondOrder::Single)], &profile),
            expected,
        );
    }
}

#[test]
fn skeletal_terminal_hydrogen_labels_respect_chemical_and_authored_exceptions() {
    let profile = DepictionProfileV1::ferrum_default().with_skeletal_carbons();
    let disabled =
        atom_with_hydrogens("O", None, None, Some(1), None, Some(VisibilityV1::Disabled));
    let charged = atom_with_hydrogens("O", Some(-1), None, Some(1), None, None);
    let isotope = atom_with_hydrogens("O", None, Some(18), Some(1), None, None);
    let explicit_zero = atom_with_hydrogens("O", None, None, Some(0), None, None);
    for atom in [&disabled, &charged, &isotope, &explicit_zero] {
        assert_eq!(
            skeletal_terminal_hydrogens(atom, &[bond_to(atom, BondOrder::Single)], &profile),
            0
        );
    }
    let hydroxyl = atom_with_hydrogens("O", None, None, Some(1), None, None);
    assert_eq!(
        skeletal_terminal_hydrogens(
            &hydroxyl,
            &[bond_to(&hydroxyl, BondOrder::Double)],
            &profile
        ),
        0
    );
    assert_eq!(skeletal_terminal_hydrogens(&hydroxyl, &[], &profile), 1);

    let charged_amine = atom_with_hydrogens("N", Some(1), None, Some(2), None, None);
    let hidden_amine =
        atom_with_hydrogens("N", None, None, Some(2), Some(VisibilityV1::Disabled), None);
    let unsaturated_amine = atom_with_hydrogens("N", None, None, Some(2), None, None);
    let no_hydrogen_amine = atom_with_hydrogens("N", None, None, Some(0), None, None);
    for (atom, bonds) in [
        (
            &charged_amine,
            vec![bond_to(&charged_amine, BondOrder::Single)],
        ),
        (
            &hidden_amine,
            vec![bond_to(&hidden_amine, BondOrder::Single)],
        ),
        (
            &unsaturated_amine,
            vec![bond_to(&unsaturated_amine, BondOrder::Double)],
        ),
        (
            &no_hydrogen_amine,
            vec![bond_to(&no_hydrogen_amine, BondOrder::Single)],
        ),
    ] {
        assert_eq!(skeletal_terminal_hydrogens(atom, &bonds, &profile), 0);
    }
}
