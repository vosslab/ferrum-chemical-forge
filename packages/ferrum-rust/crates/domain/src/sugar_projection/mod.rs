//! Shared graph facts for stereochemistry-aware carbohydrate projections.

pub mod chair;
mod code;
pub mod cyclic;
pub mod fischer;

pub use code::{AnomerV1, SugarCodeErrorV1, sugar_code_graph_v1};

use ferrum_chemistry::{AtomChirality, BondOrder, MolGraph};

/// One authored projection before document placement.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    /// One y-down point for each source graph atom, in graph order.
    pub points: Vec<[f64; 2]>,
    /// Haworth cycles in oxygen-first order, followed by the anomeric carbon.
    /// Other projection styles have no ring-depth presentation.
    pub rings: Vec<Vec<usize>>,
    /// Directed stereo bonds at skeletal side-chain centers.
    pub wedges: Vec<SideChainWedge>,
    /// Implicit-hydrogen endpoints keyed by their source atom index.
    pub hydrogens: Vec<(usize, [f64; 2])>,
}

/// A directed bond from a CHOH stereocenter to a side-chain ligand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SideChainWedge {
    /// Narrow, skeletal end.
    pub center: usize,
    /// Wide end at the hydroxyl or the next carbon.
    pub ligand: usize,
    /// Solid when the ligand projects toward the viewer, hashed otherwise.
    pub toward: bool,
}

/// Return graph neighbors in stable source-bond order.
///
/// # Errors
///
/// Returns an explanation when `index` is not a source atom.
pub fn neighbors(graph: &MolGraph, index: usize) -> Result<Vec<usize>, String> {
    if index >= graph.atoms().len() {
        return Err(format!("atom index {index} is outside the molecular graph"));
    }
    Ok(graph
        .bonds()
        .iter()
        .filter_map(|bond| {
            if bond.start() == index {
                Some(bond.end())
            } else if bond.end() == index {
                Some(bond.start())
            } else {
                None
            }
        })
        .collect())
}

/// Return one undirected graph edge's bond order.
#[must_use]
pub fn bond_order(graph: &MolGraph, first: usize, second: usize) -> Option<BondOrder> {
    graph.bonds().iter().find_map(|bond| {
        ((bond.start() == first && bond.end() == second)
            || (bond.start() == second && bond.end() == first))
            .then_some(bond.order())
    })
}

/// Return the atomic number for one source atom.
///
/// # Errors
///
/// Returns an explanation when `index` is not a source atom.
pub fn element(graph: &MolGraph, index: usize) -> Result<u8, String> {
    graph
        .atoms()
        .get(index)
        .map(|atom| atom.atomic_number().get())
        .ok_or_else(|| format!("atom index {index} is outside the molecular graph"))
}

/// Resolve a tetrahedral center in one declared ligand order.
///
/// The order contains its three or four bonded atom indices and `None` for
/// one implicit hydrogen. Source-bond order provides the reference order.
///
/// # Errors
///
/// Returns an explanation for an absent center, unsupported chirality, or
/// ligands that do not exactly match the graph.
pub fn clockwise(
    graph: &MolGraph,
    center: usize,
    ligands: [Option<usize>; 4],
) -> Result<bool, String> {
    let atom = graph
        .atoms()
        .get(center)
        .ok_or_else(|| format!("atom index {center} is outside the molecular graph"))?;
    let reference = reference_ligands(graph, center)?;
    let mut expected = reference;
    let mut supplied = ligands;
    expected.sort_unstable();
    supplied.sort_unstable();
    if expected != supplied {
        return Err(format!("ligands do not match tetrahedral center {center}"));
    }
    let positions = ligands.map(|ligand| {
        reference
            .iter()
            .position(|candidate| *candidate == ligand)
            .expect("validated ligand is in reference order")
    });
    clockwise_from(atom.chirality(), inversion_parity(&positions), center)
}

fn clockwise_from(
    chirality: AtomChirality,
    odd_permutation: bool,
    center: usize,
) -> Result<bool, String> {
    match chirality {
        AtomChirality::TetrahedralCw => Ok(!odd_permutation),
        AtomChirality::TetrahedralCcw => Ok(odd_permutation),
        AtomChirality::Unspecified | AtomChirality::Other => Err(format!(
            "atom index {center} has no supported tetrahedral configuration"
        )),
    }
}

fn reference_ligands(graph: &MolGraph, center: usize) -> Result<[Option<usize>; 4], String> {
    let native = neighbors(graph, center)?;
    match native.as_slice() {
        [a, b, c] => Ok([Some(*a), Some(*b), Some(*c), None]),
        [a, b, c, d] => Ok([Some(*a), Some(*b), Some(*c), Some(*d)]),
        _ => Err(format!(
            "atom index {center} does not have four tetrahedral ligand positions"
        )),
    }
}

fn inversion_parity(order: &[usize; 4]) -> bool {
    let mut inversions = 0;
    for first in 0..order.len() {
        for second in first + 1..order.len() {
            inversions += usize::from(order[first] > order[second]);
        }
    }
    inversions % 2 == 1
}

#[cfg(test)]
mod tests {
    use ferrum_chemistry::{AtomChirality, AtomicNumber, BondOrder, MolAtom, MolBond, MolGraph};

    use super::{bond_order, element, neighbors};

    fn graph() -> MolGraph {
        let carbon = || {
            MolAtom::new(
                AtomicNumber::try_from(6).expect("carbon is a supported element"),
                None,
                None,
                None,
                false,
            )
            .expect("a carbon atom is valid")
        };
        MolGraph::new(
            vec![carbon(), carbon(), carbon(), carbon()],
            vec![
                MolBond::new(0, 1, BondOrder::Single, false),
                MolBond::new(0, 2, BondOrder::Double, false),
                MolBond::new(0, 3, BondOrder::Single, false),
            ],
            None,
        )
        .expect("a valid molecular graph")
    }

    #[test]
    fn helpers_keep_source_bond_order_and_reject_unknown_atoms() {
        let graph = graph();
        assert_eq!(neighbors(&graph, 0).unwrap(), [1, 2, 3]);
        assert_eq!(bond_order(&graph, 0, 2), Some(BondOrder::Double));
        assert_eq!(element(&graph, 0).unwrap(), 6);
        assert!(neighbors(&graph, 4).is_err());
        assert!(element(&graph, 4).is_err());
    }

    #[test]
    fn tetrahedral_parity_flips_when_ligand_order_is_odd() {
        assert!(
            super::clockwise_from(AtomChirality::TetrahedralCw, false, 0)
                .expect("clockwise tetrahedron is supported")
        );
        assert!(
            !super::clockwise_from(AtomChirality::TetrahedralCw, true, 0)
                .expect("clockwise tetrahedron is supported")
        );
        assert!(
            !super::clockwise_from(AtomChirality::TetrahedralCcw, false, 0)
                .expect("counter-clockwise tetrahedron is supported")
        );
        assert!(
            super::clockwise_from(AtomChirality::TetrahedralCcw, true, 0)
                .expect("counter-clockwise tetrahedron is supported")
        );
    }
}
