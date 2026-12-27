use std::collections::BTreeMap;

use crate::haworth::{
    StandaloneDGlucoseHaworthRecipeV1, StandaloneHaworthBondTokenV1, StandaloneHaworthPositionV1,
    ring_bonds, standalone_d_glucose_haworth_recipe_v1,
};

#[test]
fn shared_ring_edge_contract_is_q_w_w_for_both_ring_forms() {
    for form in [
        crate::haworth::RingForm::Pyranose,
        crate::haworth::RingForm::Furanose,
    ] {
        let bonds = ring_bonds(form);
        assert_eq!(bonds[1].token(), StandaloneHaworthBondTokenV1::W1);
        assert_eq!(
            bonds[1].position(),
            Some(StandaloneHaworthPositionV1::Front)
        );
        assert_eq!(bonds[2].token(), StandaloneHaworthBondTokenV1::Q1);
        assert_eq!(
            bonds[2].position(),
            Some(StandaloneHaworthPositionV1::Front)
        );
        assert_eq!(bonds[3].start(), 4);
        assert_eq!(bonds[3].end(), 3);
        assert_eq!(bonds[3].token(), StandaloneHaworthBondTokenV1::W1);
        assert_eq!(
            bonds[3].position(),
            Some(StandaloneHaworthPositionV1::Front)
        );
        assert!(
            bonds
                .iter()
                .enumerate()
                .filter(|(index, _)| !matches!(*index, 1..=3))
                .all(|(_, bond)| bond.token() == StandaloneHaworthBondTokenV1::N1
                    && bond.position() == Some(StandaloneHaworthPositionV1::Back))
        );
    }
}

fn bond_for_roles(
    receipt: &crate::haworth::StandaloneDGlucoseHaworthReceiptV1,
    roles: &BTreeMap<&str, usize>,
    start: &str,
    end: &str,
) -> crate::haworth::StandaloneHaworthBondV1 {
    *receipt
        .bonds()
        .iter()
        .find(|bond| bond.start() == roles[start] && bond.end() == roles[end])
        .expect("closed recipe contains its declared directed edge")
}

#[test]
fn standalone_d_glucose_recipes_preserve_graph_faces_and_haworth_presentation() {
    for (recipe, closure_oxygen, side_chain_carbon, chain_carbon, beta) in [
        (
            StandaloneDGlucoseHaworthRecipeV1::AlphaDGlucopyranose,
            "O5",
            "C5",
            "C6",
            false,
        ),
        (
            StandaloneDGlucoseHaworthRecipeV1::BetaDGlucopyranose,
            "O5",
            "C5",
            "C6",
            true,
        ),
        (
            StandaloneDGlucoseHaworthRecipeV1::AlphaDGlucofuranose,
            "O4",
            "C4",
            "C5",
            false,
        ),
        (
            StandaloneDGlucoseHaworthRecipeV1::BetaDGlucofuranose,
            "O4",
            "C4",
            "C5",
            true,
        ),
    ] {
        let pyranose = matches!(
            recipe,
            StandaloneDGlucoseHaworthRecipeV1::AlphaDGlucopyranose
                | StandaloneDGlucoseHaworthRecipeV1::BetaDGlucopyranose
        );
        let receipt = standalone_d_glucose_haworth_recipe_v1(recipe).expect("closed recipe");
        let roles = receipt
            .atoms()
            .iter()
            .enumerate()
            .map(|(index, atom)| (atom.role(), index))
            .collect::<BTreeMap<_, _>>();
        let c1 = receipt.atoms()[roles["C1"]].local();
        let o1 = receipt.atoms()[roles["O1"]].local();
        let side_chain = receipt.atoms()[roles[side_chain_carbon]].local();
        let c6 = receipt.atoms()[roles["C6"]].local();

        assert!(
            receipt
                .atoms()
                .iter()
                .all(|atom| atom.local().x.is_finite() && atom.local().y.is_finite())
                && receipt
                    .atoms()
                    .iter()
                    .filter(|atom| atom.element() == "C")
                    .count()
                    == 6
                && receipt
                    .atoms()
                    .iter()
                    .filter(|atom| atom.element() == "O")
                    .count()
                    == 6
                && receipt.bonds().len() == 12
                && bond_for_roles(&receipt, &roles, closure_oxygen, "C1").token()
                    == StandaloneHaworthBondTokenV1::N1
                && bond_for_roles(&receipt, &roles, side_chain_carbon, chain_carbon).token()
                    == StandaloneHaworthBondTokenV1::N1
                && (chain_carbon == "C6"
                    || bond_for_roles(&receipt, &roles, chain_carbon, "C6").token()
                        == StandaloneHaworthBondTokenV1::H1)
                && bond_for_roles(&receipt, &roles, "C6", "O6").token()
                    == StandaloneHaworthBondTokenV1::N1
                && receipt
                    .bonds()
                    .iter()
                    .all(|bond| bond.start() != bond.end())
        );
        assert_eq!(o1.y < c1.y, beta);
        assert!(c6.y < side_chain.y);
        let c2 = receipt.atoms()[roles["C2"]].local();
        let c3 = receipt.atoms()[roles["C3"]].local();
        let c4 = receipt.atoms()[roles["C4"]].local();
        let c5 = receipt.atoms()[roles["C5"]].local();
        let o2 = receipt.atoms()[roles["O2"]].local();
        let o3 = receipt.atoms()[roles["O3"]].local();
        assert!(o2.y > c2.y, "D-glucose C2 hydroxyl is down");
        assert!(o3.y < c3.y, "D-glucose C3 hydroxyl is up");
        assert!(c5.y < c4.y, "C5 lies above C4 in both D-glucose ring forms");
        assert_no_bond_crossings(&receipt);
        if pyranose {
            let o4 = receipt.atoms()[roles["O4"]].local();
            assert!(
                [c2, c3, c4, c5]
                    .into_iter()
                    .all(|ring_carbon| c1.x > ring_carbon.x),
                "C1 remains the rightmost pyranose ring carbon"
            );
            assert!(o4.y > c4.y);
            assert!(c6.y < c5.y);
            let front = bond_for_roles(&receipt, &roles, "C2", "C3");
            assert_eq!(front.token(), StandaloneHaworthBondTokenV1::Q1);
            assert_eq!(front.position(), Some(StandaloneHaworthPositionV1::Front));
            for (start, end) in [("C1", "C2"), ("C4", "C3")] {
                let shoulder = bond_for_roles(&receipt, &roles, start, end);
                assert_eq!(shoulder.token(), StandaloneHaworthBondTokenV1::W1);
                assert_eq!(
                    shoulder.position(),
                    Some(StandaloneHaworthPositionV1::Front)
                );
            }
        }
    }
}

fn assert_no_bond_crossings(receipt: &crate::haworth::StandaloneDGlucoseHaworthReceiptV1) {
    let atoms = receipt.atoms();
    for (index, first) in receipt.bonds().iter().enumerate() {
        for second in &receipt.bonds()[index + 1..] {
            let endpoints = [first.start(), first.end()];
            if endpoints.contains(&second.start()) || endpoints.contains(&second.end()) {
                continue;
            }
            assert!(
                !segments_cross(
                    atoms[first.start()].local(),
                    atoms[first.end()].local(),
                    atoms[second.start()].local(),
                    atoms[second.end()].local(),
                ),
                "{:?} has crossing bonds {first:?} and {second:?}",
                receipt.recipe(),
            );
        }
    }
}

fn segments_cross(
    first: crate::haworth::HaworthPoint,
    second: crate::haworth::HaworthPoint,
    third: crate::haworth::HaworthPoint,
    fourth: crate::haworth::HaworthPoint,
) -> bool {
    let side = |a: crate::haworth::HaworthPoint,
                b: crate::haworth::HaworthPoint,
                c: crate::haworth::HaworthPoint| {
        (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
    };
    let first_side = side(first, second, third);
    let second_side = side(first, second, fourth);
    let third_side = side(third, fourth, first);
    let fourth_side = side(third, fourth, second);
    first_side * second_side < 0.0 && third_side * fourth_side < 0.0
}
