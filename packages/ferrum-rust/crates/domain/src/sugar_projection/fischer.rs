//! Graph-derived Fischer projection planning for open-chain aldoses and 2-ketoses.

use ferrum_chemistry::{BondOrder, MolGraph};
use ferrum_geometry::drawing_standard::{BOND_LENGTH_PT, COVALENT_H_BOND_LENGTH_PT};

use super::{Layout, bond_order, clockwise, element, neighbors};

const CARBON: u8 = 6;
const OXYGEN: u8 = 8;

/// Return a conventional Fischer layout for one open-chain aldose or 2-ketose.
///
/// The carbonyl carbon is at the top of the vertical chain. Each interior
/// stereocenter receives an oxygen substituent on a horizontal arm and an
/// explicit virtual hydrogen on the opposing arm. Document construction and
/// label rendering remain separate from this graph-derived layout step.
///
/// # Errors
///
/// Returns an error when the graph has no unambiguous open carbon chain with a
/// terminal or second-carbon carbonyl oxygen, or when an interior carbon lacks
/// an oxygen arm.
pub fn fischer(graph: &MolGraph) -> Result<Layout, String> {
    let chain = carbon_chain(graph)?;
    let mut points = vec![[0.0, 0.0]; graph.atoms().len()];
    let mut placed = vec![false; graph.atoms().len()];
    let mut hydrogens = Vec::new();
    for (row, &carbon) in chain.iter().enumerate() {
        points[carbon] = [0.0, row as f64 * BOND_LENGTH_PT];
        placed[carbon] = true;
    }

    let carbonyl_row = chain
        .iter()
        .position(|&carbon| has_carbonyl(graph, carbon))
        .ok_or_else(|| "Fischer projection requires one carbonyl carbon".to_owned())?;
    let carbonyl = chain[carbonyl_row];
    let carbonyl_chain_neighbors = if carbonyl_row == 0 {
        vec![chain[1]]
    } else {
        vec![chain[0], chain[2]]
    };
    let carbonyl_oxygen = unique_external_oxygen(
        graph,
        carbonyl,
        &carbonyl_chain_neighbors,
        BondOrder::Double,
        "carbonyl carbon",
    )?;
    points[carbonyl_oxygen] = if carbonyl_row == 0 {
        [0.0, -BOND_LENGTH_PT]
    } else {
        [BOND_LENGTH_PT, BOND_LENGTH_PT]
    };
    placed[carbonyl_oxygen] = true;

    if carbonyl_row == 1 {
        let top = chain[0];
        let oxygen = unique_external_oxygen(
            graph,
            top,
            &chain[1..2],
            BondOrder::Single,
            "top primary alcohol carbon",
        )?;
        points[oxygen] = [BOND_LENGTH_PT, 0.0];
        placed[oxygen] = true;
    }

    for row in carbonyl_row + 1..chain.len() - 1 {
        let carbon = chain[row];
        let oxygen = unique_external_oxygen(
            graph,
            carbon,
            &[chain[row - 1], chain[row + 1]],
            BondOrder::Single,
            "Fischer stereocenter",
        )?;
        let right = oxygen_on_right(graph, carbon, chain[row - 1], chain[row + 1], oxygen)?;
        let direction = if right { 1.0 } else { -1.0 };
        let y = row as f64 * BOND_LENGTH_PT;
        points[oxygen] = [direction * BOND_LENGTH_PT, y];
        placed[oxygen] = true;
        hydrogens.push((carbon, [-direction * COVALENT_H_BOND_LENGTH_PT, y]));
    }

    let terminal = *chain.last().expect("carbon chain is nonempty");
    let terminal_oxygen = unique_external_oxygen(
        graph,
        terminal,
        &chain[chain.len() - 2..],
        BondOrder::Single,
        "terminal alcohol carbon",
    )?;
    points[terminal_oxygen] = [BOND_LENGTH_PT, (chain.len() - 1) as f64 * BOND_LENGTH_PT];
    placed[terminal_oxygen] = true;
    if placed.iter().any(|is_placed| !is_placed) {
        return Err("Fischer projection cannot place every source atom".to_owned());
    }
    Ok(Layout {
        points,
        rings: Vec::new(),
        wedges: Vec::new(),
        hydrogens,
    })
}

fn carbon_chain(graph: &MolGraph) -> Result<Vec<usize>, String> {
    let carbons = graph
        .atoms()
        .iter()
        .enumerate()
        .filter_map(|(index, _)| (element(graph, index) == Ok(CARBON)).then_some(index))
        .collect::<Vec<_>>();
    let mut endpoints = carbons
        .iter()
        .copied()
        .filter(|&atom| carbon_neighbors(graph, atom).is_ok_and(|neighbors| neighbors.len() == 1))
        .collect::<Vec<_>>();
    if endpoints.len() != 2 {
        return Err("Fischer projection requires one unbranched open carbon chain".to_owned());
    }
    endpoints.sort_unstable();
    let chains = endpoints
        .into_iter()
        .map(|endpoint| carbon_chain_from(graph, endpoint))
        .collect::<Result<Vec<_>, _>>()?;
    let candidates = chains
        .into_iter()
        .filter(|chain| {
            let carbonyl_rows = chain
                .iter()
                .enumerate()
                .filter_map(|(row, &carbon)| has_carbonyl(graph, carbon).then_some(row))
                .collect::<Vec<_>>();
            carbonyl_rows.len() == 1 && matches!(carbonyl_rows[0], 0 | 1)
        })
        .collect::<Vec<_>>();
    let chain = candidates.first().ok_or_else(|| {
        "Fischer projection requires one terminal aldose or second-carbon ketose carbonyl"
            .to_owned()
    })?;
    Ok(chain.clone())
}

fn carbon_chain_from(graph: &MolGraph, endpoint: usize) -> Result<Vec<usize>, String> {
    let mut result = vec![endpoint];
    let mut previous = None;
    loop {
        let current = *result.last().expect("chain has a first carbon");
        let next = carbon_neighbors(graph, current)?
            .into_iter()
            .find(|candidate| Some(*candidate) != previous);
        let Some(next) = next else { break };
        previous = Some(current);
        result.push(next);
    }
    Ok(result)
}

fn has_carbonyl(graph: &MolGraph, atom: usize) -> bool {
    neighbors(graph, atom).is_ok_and(|neighbors| {
        neighbors.into_iter().any(|neighbor| {
            element(graph, neighbor) == Ok(OXYGEN)
                && bond_order(graph, atom, neighbor) == Some(BondOrder::Double)
        })
    })
}

fn carbon_neighbors(graph: &MolGraph, atom: usize) -> Result<Vec<usize>, String> {
    Ok(neighbors(graph, atom)?
        .into_iter()
        .filter(|&neighbor| element(graph, neighbor) == Ok(CARBON))
        .collect())
}

fn unique_external_oxygen(
    graph: &MolGraph,
    atom: usize,
    chain_neighbors: &[usize],
    expected_order: BondOrder,
    role: &str,
) -> Result<usize, String> {
    let external = neighbors(graph, atom)?
        .into_iter()
        .filter(|neighbor| !chain_neighbors.contains(neighbor))
        .collect::<Vec<_>>();
    let [oxygen] = external.as_slice() else {
        return Err(format!(
            "{role} {atom} must have exactly one oxygen substituent"
        ));
    };
    if element(graph, *oxygen)? != OXYGEN
        || bond_order(graph, atom, *oxygen) != Some(expected_order)
    {
        return Err(format!("{role} {atom} has an unsupported substituent"));
    }
    Ok(*oxygen)
}

fn oxygen_on_right(
    graph: &MolGraph,
    center: usize,
    above: usize,
    below: usize,
    oxygen: usize,
) -> Result<bool, String> {
    // In a Fischer projection vertical bonds point away and horizontal bonds
    // point toward the reader. This ligand order has the carbonyl direction
    // above the center and the terminal alcohol direction below it. A clockwise
    // tetrahedron therefore puts oxygen on the right in Ferrum's y-down plane.
    clockwise(
        graph,
        center,
        [Some(above), Some(below), Some(oxygen), None],
    )
}

#[cfg(test)]
mod tests {
    use ferrum_chemistry::{AtomChirality, AtomicNumber, BondOrder, MolAtom, MolBond, MolGraph};

    use super::{carbon_chain, fischer};

    fn open_hexose_graph() -> MolGraph {
        let atom = |number| {
            MolAtom::new(
                AtomicNumber::try_from(number).expect("supported element"),
                None,
                None,
                None,
                false,
            )
            .expect("valid atom")
        };
        let atoms = [6, 6, 6, 6, 6, 6, 8, 8, 8, 8, 8, 8]
            .into_iter()
            .map(atom)
            .collect();
        let mut bonds = (0..5)
            .map(|index| MolBond::new(index, index + 1, BondOrder::Single, false))
            .collect::<Vec<_>>();
        bonds.push(MolBond::new(0, 6, BondOrder::Double, false));
        bonds.extend((1..6).map(|index| MolBond::new(index, index + 6, BondOrder::Single, false)));
        MolGraph::new(atoms, bonds, None).expect("valid open hexose topology")
    }

    fn atom(number: u8, chirality: AtomChirality) -> MolAtom {
        MolAtom::new(
            AtomicNumber::try_from(number).expect("supported element"),
            None,
            None,
            None,
            false,
        )
        .expect("valid atom")
        .with_chirality(chirality)
    }

    fn configured_glucose(invert: bool) -> MolGraph {
        let chirality = |right| match (right, invert) {
            (true, false) | (false, true) => AtomChirality::TetrahedralCw,
            (false, false) | (true, true) => AtomChirality::TetrahedralCcw,
        };
        MolGraph::new(
            vec![
                atom(6, AtomChirality::Unspecified),
                atom(6, chirality(true)),
                atom(6, chirality(false)),
                atom(6, chirality(true)),
                atom(6, chirality(true)),
                atom(6, AtomChirality::Unspecified),
                atom(8, AtomChirality::Unspecified),
                atom(8, AtomChirality::Unspecified),
                atom(8, AtomChirality::Unspecified),
                atom(8, AtomChirality::Unspecified),
                atom(8, AtomChirality::Unspecified),
                atom(8, AtomChirality::Unspecified),
            ],
            vec![
                MolBond::new(0, 1, BondOrder::Single, false),
                MolBond::new(1, 2, BondOrder::Single, false),
                MolBond::new(2, 3, BondOrder::Single, false),
                MolBond::new(3, 4, BondOrder::Single, false),
                MolBond::new(4, 5, BondOrder::Single, false),
                MolBond::new(0, 6, BondOrder::Double, false),
                MolBond::new(1, 7, BondOrder::Single, false),
                MolBond::new(2, 8, BondOrder::Single, false),
                MolBond::new(3, 9, BondOrder::Single, false),
                MolBond::new(4, 10, BondOrder::Single, false),
                MolBond::new(5, 11, BondOrder::Single, false),
            ],
            None,
        )
        .expect("configured open glucose graph")
    }

    fn configured_ketose(sides: [bool; 3]) -> MolGraph {
        let chirality = |right| {
            if right {
                AtomChirality::TetrahedralCw
            } else {
                AtomChirality::TetrahedralCcw
            }
        };
        MolGraph::new(
            vec![
                atom(6, AtomChirality::Unspecified),
                atom(6, AtomChirality::Unspecified),
                atom(6, chirality(sides[0])),
                atom(6, chirality(sides[1])),
                atom(6, chirality(sides[2])),
                atom(6, AtomChirality::Unspecified),
                atom(8, AtomChirality::Unspecified),
                atom(8, AtomChirality::Unspecified),
                atom(8, AtomChirality::Unspecified),
                atom(8, AtomChirality::Unspecified),
                atom(8, AtomChirality::Unspecified),
                atom(8, AtomChirality::Unspecified),
            ],
            vec![
                MolBond::new(0, 1, BondOrder::Single, false),
                MolBond::new(1, 2, BondOrder::Single, false),
                MolBond::new(2, 3, BondOrder::Single, false),
                MolBond::new(3, 4, BondOrder::Single, false),
                MolBond::new(4, 5, BondOrder::Single, false),
                MolBond::new(0, 6, BondOrder::Single, false),
                MolBond::new(1, 7, BondOrder::Double, false),
                MolBond::new(2, 8, BondOrder::Single, false),
                MolBond::new(3, 9, BondOrder::Single, false),
                MolBond::new(4, 10, BondOrder::Single, false),
                MolBond::new(5, 11, BondOrder::Single, false),
            ],
            None,
        )
        .expect("configured open ketose graph")
    }

    fn dihydroxyacetone() -> MolGraph {
        MolGraph::new(
            vec![
                atom(6, AtomChirality::Unspecified),
                atom(6, AtomChirality::Unspecified),
                atom(6, AtomChirality::Unspecified),
                atom(8, AtomChirality::Unspecified),
                atom(8, AtomChirality::Unspecified),
                atom(8, AtomChirality::Unspecified),
            ],
            vec![
                MolBond::new(0, 1, BondOrder::Single, false),
                MolBond::new(1, 2, BondOrder::Single, false),
                MolBond::new(0, 3, BondOrder::Single, false),
                MolBond::new(1, 4, BondOrder::Double, false),
                MolBond::new(2, 5, BondOrder::Single, false),
            ],
            None,
        )
        .expect("dihydroxyacetone graph")
    }

    #[test]
    fn carbonyl_orients_the_open_hexose_chain_top_to_bottom() {
        assert_eq!(
            carbon_chain(&open_hexose_graph()).unwrap(),
            [0, 1, 2, 3, 4, 5]
        );
    }

    #[test]
    fn configured_d_glucose_uses_right_left_right_right_hydroxyls() {
        let layout = fischer(&configured_glucose(false)).expect("D-glucose layout");
        assert_eq!(
            [7, 8, 9, 10].map(|oxygen| layout.points[oxygen][0] > 0.0),
            [true, false, true, true]
        );
        for &(carbon, [x, y]) in &layout.hydrogens {
            let [center_x, center_y] = layout.points[carbon];
            assert_eq!((x - center_x).hypot(y - center_y), 18.0);
        }
    }

    #[test]
    fn configured_l_glucose_inverts_every_hydroxyl_side() {
        let layout = fischer(&configured_glucose(true)).expect("L-glucose layout");
        assert_eq!(
            [7, 8, 9, 10].map(|oxygen| layout.points[oxygen][0] > 0.0),
            [false, true, false, false]
        );
    }

    #[test]
    fn configured_d_fructose_uses_left_right_right_hydroxyls() {
        let layout = fischer(&configured_ketose([false, true, true])).expect("D-fructose layout");
        assert_eq!(
            [8, 9, 10].map(|oxygen| layout.points[oxygen][0] > 0.0),
            [false, true, true]
        );
        assert_eq!(layout.points[7], [24.0, 24.0]);
    }

    #[test]
    fn dihydroxyacetone_places_both_terminal_alcohols_without_chiral_arms() {
        let layout = fischer(&dihydroxyacetone()).expect("dihydroxyacetone layout");
        assert_eq!(layout.hydrogens, []);
        assert_eq!(layout.points[3], [24.0, 0.0]);
        assert_eq!(layout.points[4], [24.0, 24.0]);
        assert_eq!(layout.points[5], [24.0, 48.0]);
    }

    #[test]
    fn fischer_rejects_an_extra_unplaced_substituent() {
        let mut graph = configured_glucose(false);
        let mut atoms = graph.atoms().to_vec();
        atoms.push(atom(7, AtomChirality::Unspecified));
        let mut bonds = graph.bonds().to_vec();
        bonds.push(MolBond::new(2, 12, BondOrder::Single, false));
        graph = MolGraph::new(atoms, bonds, None).expect("valid graph with an extra substituent");
        assert!(fischer(&graph).is_err());
    }
}
