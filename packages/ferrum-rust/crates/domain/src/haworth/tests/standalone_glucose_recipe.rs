use std::collections::BTreeMap;

use crate::haworth::{
    StandaloneDGlucoseHaworthRecipeV1, StandaloneHaworthBondTokenV1, StandaloneHaworthPositionV1,
    standalone_d_glucose_haworth_recipe_v1,
};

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
                        == StandaloneHaworthBondTokenV1::N1)
                && bond_for_roles(&receipt, &roles, "C6", "O6").token()
                    == StandaloneHaworthBondTokenV1::N1
                && receipt
                    .bonds()
                    .iter()
                    .all(|bond| bond.start() != bond.end())
        );
        assert_eq!(o1.y < c1.y, beta);
        assert!(c6.y < side_chain.y);
        if pyranose {
            let c2 = receipt.atoms()[roles["C2"]].local();
            let c3 = receipt.atoms()[roles["C3"]].local();
            let c4 = receipt.atoms()[roles["C4"]].local();
            let c5 = receipt.atoms()[roles["C5"]].local();
            let o2 = receipt.atoms()[roles["O2"]].local();
            let o3 = receipt.atoms()[roles["O3"]].local();
            let o4 = receipt.atoms()[roles["O4"]].local();
            assert!(o1.y > c1.y || beta);
            assert!(
                [c2, c3, c4, c5]
                    .into_iter()
                    .all(|ring_carbon| c1.x > ring_carbon.x),
                "C1 remains the rightmost pyranose ring carbon"
            );
            assert!(o2.y > c2.y);
            assert!(o3.y < c3.y);
            assert!(o4.y > c4.y);
            assert!(c6.y < c5.y);
            let front = bond_for_roles(&receipt, &roles, "C2", "C3");
            assert_eq!(front.token(), StandaloneHaworthBondTokenV1::Q1);
            assert_eq!(front.position(), Some(StandaloneHaworthPositionV1::Front));
            for (start, end) in [("C1", "C2"), ("C4", "C3")] {
                let shoulder = bond_for_roles(&receipt, &roles, start, end);
                assert_eq!(shoulder.token(), StandaloneHaworthBondTokenV1::Q1);
                assert_eq!(
                    shoulder.position(),
                    Some(StandaloneHaworthPositionV1::Front)
                );
            }
            assert_pyranose_substituents_clear_ring_edges(&receipt, &roles);
        }
    }
}

fn assert_pyranose_substituents_clear_ring_edges(
    receipt: &crate::haworth::StandaloneDGlucoseHaworthReceiptV1,
    roles: &BTreeMap<&str, usize>,
) {
    let ring = [
        ("O5", "C1"),
        ("C1", "C2"),
        ("C2", "C3"),
        ("C3", "C4"),
        ("C4", "C5"),
        ("C5", "O5"),
    ];
    let substituents = [
        ("C1", "O1"),
        ("C2", "O2"),
        ("C3", "O3"),
        ("C4", "O4"),
        ("C5", "C6"),
    ];
    for (substituent_start, substituent_end) in substituents {
        let first = receipt.atoms()[roles[substituent_start]].local();
        let second = receipt.atoms()[roles[substituent_end]].local();
        for (ring_start, ring_end) in ring {
            if substituent_start == ring_start || substituent_start == ring_end {
                continue;
            }
            let third = receipt.atoms()[roles[ring_start]].local();
            let fourth = receipt.atoms()[roles[ring_end]].local();
            assert!(
                !segments_cross(first, second, third, fourth),
                "{substituent_start}-{substituent_end} crosses {ring_start}-{ring_end}"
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
