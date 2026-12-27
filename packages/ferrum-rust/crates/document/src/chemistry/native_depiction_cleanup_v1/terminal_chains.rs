//! Open the tight curls made by consecutive cis bends in regenerated side chains.

use ferrum_chemistry::{BondOrder, BondStereo, Coordinates, MolGraph, Point2};

use super::{
    bonded_pairs, crossings::crossing_bond_count, distance, reflect_across_axis, requires_repair,
};

/// Keep every bond length, valence angle and E/Z pair. Only reflect the free
/// end about single bonds. A junction or ring is never part of the moving end.
/// An imported drawing can have intentional folds, so only use this on generated XY.
pub(super) fn open_terminal_chains(graph: &MolGraph, coordinates: Coordinates) -> Coordinates {
    let mut remaining = super::conformation_budget(graph.atoms().len(), graph.bonds().len());
    if remaining == 0 {
        return coordinates;
    }
    let cis = |index: usize| {
        matches!(
            graph.bonds()[index].stereo(),
            BondStereo::Z | BondStereo::Cis
        )
    };
    // One cis bend cannot accumulate turns. Skip building the neighbor index
    // for the usual small molecule or isolated double bond.
    if (0..graph.bonds().len())
        .filter(|&index| cis(index))
        .nth(1)
        .is_none()
    {
        return coordinates;
    }
    let neighbors = super::neighbor_index(graph);
    let pairs = bonded_pairs(graph);
    let mut layout = coordinates;
    for (tip, adjacent) in neighbors.iter().enumerate() {
        if adjacent.len() != 1 {
            continue;
        }
        let (mut current, mut bond) = adjacent[0];
        let mut path = vec![tip, current];
        let mut bonds = vec![bond];
        while let [first, second] = neighbors[current].as_slice() {
            (current, bond) = if first.1 == bond { *second } else { *first };
            path.push(current);
            bonds.push(bond);
        }
        // Visit a completely unbranched molecule just once.
        if neighbors[current].len() == 1 && tip > current {
            continue;
        }
        if bonds.iter().filter(|&&index| cis(index)).nth(1).is_none() {
            continue;
        }
        if remaining == 0 {
            break;
        }
        remaining -= 1;
        path.reverse();
        bonds.reverse();
        let mut candidate = layout.points().to_vec();
        extend_from_junction(graph, &mut candidate, &path, &bonds);
        let span = |xy: &[Point2]| distance(xy[current], xy[tip]);
        if span(&candidate) > span(layout.points())
            && !requires_repair(&candidate, graph, &pairs)
            && crossing_bond_count(&candidate, graph) == 0
        {
            layout = Coordinates::new(candidate);
        }
    }
    layout
}

fn extend_from_junction(graph: &MolGraph, points: &mut [Point2], path: &[usize], bonds: &[usize]) {
    // Choose the next turn that takes its endpoint farther from the junction.
    // Reflecting the entire suffix retains both ligand sides at a double bond.
    let root = path[0];
    for (index, turn) in path.windows(3).enumerate().skip(1) {
        if graph.bonds()[bonds[index]].order() != BondOrder::Single {
            continue;
        }
        let (a, b, tip) = (turn[0], turn[1], turn[2]);
        let mut trial = [points[a], points[b], points[tip]];
        reflect_across_axis(&mut trial, &[2], 0, 1);
        if distance(trial[2], points[root]) > distance(points[tip], points[root]) {
            reflect_across_axis(points, &path[index + 2..], a, b);
        }
    }
}
