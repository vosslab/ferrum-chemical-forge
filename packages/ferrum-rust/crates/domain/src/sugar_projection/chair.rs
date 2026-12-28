//! Graph-derived 4C1 pyranose chair projection planning.

use std::collections::{BTreeSet, VecDeque};

use ferrum_chemistry::MolGraph;
use ferrum_geometry::drawing_standard::{BOND_LENGTH_PT, COVALENT_H_BOND_LENGTH_PT};

use super::{Layout, clockwise, element, neighbors};

const HYDROGEN: u8 = 1;
const CARBON: u8 = 6;
const OXYGEN: u8 = 8;

/// Return a conventional 4C1 chair layout for one stereospecified pyranose.
///
/// The result retains graph atom indices, so a renderer does not need another
/// atom-order mapping. Alpha anomeric oxygen is axial; beta is equatorial.
///
/// # Errors
///
/// Returns an explanation when the source is not one unambiguous,
/// stereospecified oxygen-carbon six-membered ring.
pub fn chair(graph: &MolGraph) -> Result<Layout, String> {
    let ring = pyranose_ring(graph)?;
    let mut points = vec![[0.0, 0.0]; graph.atoms().len()];
    let mut placed = BTreeSet::new();
    for (point, atom) in chair_points().into_iter().zip(ring) {
        points[atom] = point;
        placed.insert(atom);
    }
    let configurations = glucopyranose_configurations(graph, &ring)?;
    for position in 1..ring.len() {
        let center = ring[position];
        let external = external_neighbors(graph, center, &ring)?;
        if external.len() > 1 {
            return Err(format!(
                "pyranose ring atom {center} has multiple external attachments"
            ));
        }
        let direction = if configurations[position - 1] {
            equatorial_direction(position)
        } else {
            axial_direction(position)
        };
        if let Some(&attachment) = external.first() {
            place_branch(
                graph,
                attachment,
                center,
                direction,
                &mut points,
                &mut placed,
            )?;
        }
    }
    if placed.len() != graph.atoms().len() {
        let missing = (0..graph.atoms().len())
            .filter(|atom| !placed.contains(atom))
            .collect::<Vec<_>>();
        return Err(format!(
            "chair projection requires every source atom to connect to the pyranose ring; unplaced atoms: {missing:?}"
        ));
    }
    Ok(Layout {
        points,
        // A chair conveys conformation through its contour and axial or
        // equatorial attachments. Haworth front strokes would falsely add a
        // second perspective convention and obscure the central bonds.
        rings: Vec::new(),
        wedges: Vec::new(),
        hydrogens: Vec::new(),
    })
}

fn glucopyranose_configurations(graph: &MolGraph, ring: &[usize; 6]) -> Result<[bool; 5], String> {
    let external = (1..6)
        .map(|position| {
            external_neighbors(graph, ring[position], ring)?
                .into_iter()
                .next()
                .ok_or_else(|| {
                    format!(
                        "pyranose ring atom {} has no external substituent",
                        ring[position]
                    )
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let parity = (0..5)
        .map(|index| {
            let position = index + 1;
            clockwise(
                graph,
                ring[position],
                [
                    Some(ring[(position + 5) % 6]),
                    Some(ring[(position + 1) % 6]),
                    Some(external[index]),
                    None,
                ],
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    let configuration: [bool; 5] = parity.try_into().expect("five ring carbons");
    // `clockwise` uses a stable source-ligand order. Around the canonical
    // O5-C1-C2-C3-C4-C5 ring, beta-D-glucose resolves to this alternating
    // sequence. Alpha changes only C1. These facts choose the 4C1 axial or
    // equatorial ray. They are not a generic same-parity test because the
    // ring-neighbor order alternates as the traversal turns around the chair.
    let beta_configuration = [false, true, false, true, false];
    let alpha_configuration = [true, true, false, true, false];
    let directions = if configuration == beta_configuration {
        [true; 5]
    } else if configuration == alpha_configuration {
        [false, true, true, true, true]
    } else {
        return Err(
            "chair projection currently supports alpha- and beta-D-glucopyranose stereochemistry"
                .to_owned(),
        );
    };
    Ok(directions)
}

fn pyranose_ring(graph: &MolGraph) -> Result<[usize; 6], String> {
    let candidates = super::cyclic::oxygen_carbon_cycles(graph)
        .into_iter()
        .filter(|cycle| cycle.len() == 6)
        .filter_map(|cycle| orient_pyranose_cycle(graph, &cycle).ok())
        .collect::<Vec<_>>();
    match candidates.as_slice() {
        [ring] => Ok(*ring),
        [] => Err("chair projection requires one oxygen-carbon six-membered ring".to_owned()),
        _ => Err("chair projection requires one unambiguous pyranose ring".to_owned()),
    }
}

fn orient_pyranose_cycle(graph: &MolGraph, cycle: &[usize]) -> Result<[usize; 6], String> {
    let oxygens = cycle
        .iter()
        .copied()
        .filter(|&atom| element(graph, atom).ok() == Some(OXYGEN))
        .collect::<Vec<_>>();
    let [oxygen] = oxygens.as_slice() else {
        return Err("pyranose ring must contain exactly one oxygen".to_owned());
    };
    if cycle
        .iter()
        .any(|&atom| element(graph, atom).ok() != Some(CARBON) && atom != *oxygen)
    {
        return Err("pyranose ring must otherwise contain carbon atoms".to_owned());
    }
    let oxygen_index = cycle
        .iter()
        .position(|&atom| atom == *oxygen)
        .expect("ring oxygen is present");
    let forward = rotate(cycle, oxygen_index, false)?;
    let reverse = rotate(cycle, oxygen_index, true)?;
    let select = |order: [usize; 6]| external_oxygen(graph, order[1], &order).is_some();
    match (select(forward), select(reverse)) {
        (true, false) => Ok(forward),
        (false, true) => Ok(reverse),
        _ => Err("could not identify pyranose anomeric carbon from an external oxygen".to_owned()),
    }
}

fn rotate(cycle: &[usize], oxygen_index: usize, reverse: bool) -> Result<[usize; 6], String> {
    (0..6)
        .map(|offset| {
            cycle[if reverse {
                (oxygen_index + 6 - offset) % 6
            } else {
                (oxygen_index + offset) % 6
            }]
        })
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "pyranose cycle must have six atoms".to_owned())
}

fn external_neighbors(
    graph: &MolGraph,
    atom: usize,
    ring: &[usize; 6],
) -> Result<Vec<usize>, String> {
    Ok(neighbors(graph, atom)?
        .into_iter()
        .filter(|candidate| !ring.contains(candidate))
        .collect())
}

fn external_oxygen(graph: &MolGraph, atom: usize, ring: &[usize; 6]) -> Option<usize> {
    external_neighbors(graph, atom, ring)
        .ok()?
        .into_iter()
        .find(|&neighbor| element(graph, neighbor).ok() == Some(OXYGEN))
}

fn place_branch(
    graph: &MolGraph,
    attachment: usize,
    center: usize,
    direction: [f64; 2],
    points: &mut [[f64; 2]],
    placed: &mut BTreeSet<usize>,
) -> Result<(), String> {
    let mut queue = VecDeque::from([(attachment, center, direction)]);
    while let Some((atom, parent, ray)) = queue.pop_front() {
        if !placed.insert(atom) {
            continue;
        }
        let adjacent = neighbors(graph, atom)?;
        let length = if adjacent.len() == 1 && element(graph, atom)? == HYDROGEN {
            COVALENT_H_BOND_LENGTH_PT
        } else {
            BOND_LENGTH_PT
        };
        points[atom] = offset(points[parent], ray, length);
        for neighbor in adjacent {
            if neighbor != parent && !placed.contains(&neighbor) {
                queue.push_back((neighbor, atom, ray));
            }
        }
    }
    Ok(())
}

fn chair_points() -> [[f64; 2]; 6] {
    // The two paths from C4 to C1 take the same three steps in reverse
    // order. Each step preserves the conventional chair edge angle.
    let c4 = [0.0, 0.0];
    let c5 = offset(c4, [35.0, 19.0], BOND_LENGTH_PT);
    let o5 = offset(c5, [55.0, -13.0], BOND_LENGTH_PT);
    let c1 = offset(o5, [22.0, 55.0], BOND_LENGTH_PT);
    let c3 = offset(c4, [22.0, 55.0], BOND_LENGTH_PT);
    let c2 = offset(c3, [55.0, -13.0], BOND_LENGTH_PT);
    [
        // O5, C1, C2, C3, C4, C5.  C2-C3 forms the foreground edge,
        // while C5-O5 is the rear edge.  The alternating raised and lowered
        // vertices are the conventional 4C1 chair viewed with C1 at right.
        o5, c1, c2, c3, c4, c5,
    ]
}

fn axial_direction(position: usize) -> [f64; 2] {
    if position % 2 == 0 {
        [0.0, -1.0]
    } else {
        [0.0, 1.0]
    }
}

fn equatorial_direction(position: usize) -> [f64; 2] {
    match position {
        // Every equatorial ray is oblique to its axial vertical.  Their
        // outward directions keep the beta-D-glucose substituents in separate
        // label fields while preserving the usual up/down sequence.
        1 => [0.90, -0.435],
        2 => [0.45, 0.89],
        3 => [-0.97, -0.24],
        4 => [-0.96, 0.27],
        5 => [0.45, -0.89],
        _ => unreachable!("a pyranose ring has five carbon vertices"),
    }
}

fn offset(point: [f64; 2], direction: [f64; 2], length: f64) -> [f64; 2] {
    let scale = length / direction[0].hypot(direction[1]);
    [
        point[0] + scale * direction[0],
        point[1] + scale * direction[1],
    ]
}

#[cfg(test)]
#[path = "chair_tests.rs"]
mod tests;
