//! Deterministic C/O ring discovery for cyclic carbohydrate depictions.

use ferrum_chemistry::MolGraph;

use super::super::{element, neighbors};

/// Return five- or six-membered C/O rings in a canonical traversal order.
///
/// Each returned cycle starts at its only oxygen. This graph-only helper is
/// shared by Haworth and chair planners, keeping their ring identities equal.
pub fn oxygen_carbon_cycles(graph: &MolGraph) -> Vec<Vec<usize>> {
    let mut found = Vec::new();
    for start in 0..graph.atoms().len() {
        let mut path = vec![start];
        extend(graph, start, start, &mut path, &mut found);
    }
    found.sort();
    found.dedup();
    found
}

fn extend(
    graph: &MolGraph,
    start: usize,
    current: usize,
    path: &mut Vec<usize>,
    found: &mut Vec<Vec<usize>>,
) {
    if path.len() > 6 {
        return;
    }
    for next in neighbors(graph, current).expect("current graph atom is valid") {
        if next == start && path.len() >= 5 {
            if let Some(cycle) = normalized_cycle(graph, path) {
                found.push(cycle);
            }
        } else if !path.contains(&next) {
            path.push(next);
            extend(graph, start, next, path, found);
            path.pop();
        }
    }
}

fn normalized_cycle(graph: &MolGraph, cycle: &[usize]) -> Option<Vec<usize>> {
    if cycle
        .iter()
        .any(|&atom| !matches!(element(graph, atom).ok(), Some(6 | 8)))
    {
        return None;
    }
    let oxygen = cycle
        .iter()
        .copied()
        .filter(|&atom| element(graph, atom).ok() == Some(8))
        .collect::<Vec<_>>();
    if oxygen.len() != 1 {
        return None;
    }
    let index = cycle.iter().position(|&atom| atom == oxygen[0])?;
    let forward = rotate(cycle, index);
    let mut reversed = cycle.to_vec();
    reversed.reverse();
    let reverse_index = reversed.iter().position(|&atom| atom == oxygen[0])?;
    Some(forward.min(rotate(&reversed, reverse_index)))
}

fn rotate(values: &[usize], index: usize) -> Vec<usize> {
    values[index..]
        .iter()
        .chain(values[..index].iter())
        .copied()
        .collect()
}
