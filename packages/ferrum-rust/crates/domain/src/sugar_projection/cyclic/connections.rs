//! Geometry of glycosidic connections between canonical Haworth rings.

use std::collections::{BTreeSet, VecDeque};

use ferrum_chemistry::MolGraph;

use super::{
    BOND, HAWORTH_ARM, RingPose, add, element, needs_sucrose_half_turn, neighbors,
    posed_ring_point, substituent_sign, subtract,
};

/// Relative geometry in the donor's frame. Traversal can start at either
/// end without swapping the chemical roles of the oxygen and methylene.
pub(super) struct RingConnection {
    donor: usize,
    acceptor: usize,
    translation: [f64; 2],
    bridge: Vec<(usize, [f64; 2])>,
}

pub(super) fn connections(
    graph: &MolGraph,
    cycles: &[Vec<usize>],
) -> Result<(Vec<RingPose>, Vec<RingConnection>), String> {
    let ring_atoms: BTreeSet<_> = cycles.iter().flatten().copied().collect();
    let mut links = Vec::new();
    let mut turned = vec![false; cycles.len()];
    for first in 0..cycles.len() {
        for second in first + 1..cycles.len() {
            let Some(mut path) =
                ring_path_between(graph, &cycles[first], &cycles[second], &ring_atoms)
            else {
                continue;
            };
            let (donor, acceptor) = if path[0] == cycles[first][1] {
                (first, second)
            } else {
                path.reverse();
                (second, first)
            };
            if path[0] != cycles[donor][1]
                || !matches!(path.len(), 3 | 4)
                || element(graph, path[1])? != 8
            {
                return Err("expected a glycosidic oxygen attached to an anomeric carbon".into());
            }
            let target = path[path.len() - 1];
            let half_turn =
                needs_sucrose_half_turn(&cycles[donor], &cycles[acceptor], path[0], target);
            turned[acceptor] = turned[acceptor] || half_turn;
            links.push((donor, acceptor, path));
        }
    }
    let mut connections = Vec::new();
    let mut incoming = vec![0; cycles.len()];
    for (_, acceptor, _) in &links {
        incoming[*acceptor] += 1;
    }
    for (donor, acceptor, path) in links {
        let start = path[0];
        let end = path[path.len() - 1];
        let source = posed_ring_point(&cycles[donor], start, turned[donor])?;
        let target = posed_ring_point(&cycles[acceptor], end, turned[acceptor])?;
        let facing = |turned: bool| if turned { -1.0 } else { 1.0 };
        let sign = endpoint_sign(graph, &cycles[donor], start, path[1])? * facing(turned[donor]);
        let other_sign = endpoint_sign(graph, &cycles[acceptor], end, path[path.len() - 2])?
            * facing(turned[acceptor]);
        let direction = facing(turned[donor]);
        let (bridge, destination) = if path.len() == 3 {
            // Near-vertical arms, each one conventional bond long. Keep room
            // beside an inverted ketose for its outward hydroxymethyl group.
            let run = BOND * if turned[acceptor] { 0.90 } else { 0.55 };
            let rise = BOND * 0.82;
            let oxygen = add(source, [run * direction, rise * sign]);
            (
                vec![(path[1], oxygen)],
                add(oxygen, [run * direction, -rise * other_sign]),
            )
        } else {
            if element(graph, path[2])? != 6 {
                return Err("expected a methylene at the glycosidic acceptor".into());
            }
            // The extra tier must clear both the upper ring's downward OH
            // and the lower ring's upward CH2OH at a branch point.
            let rise = if incoming[acceptor] > 1 {
                // Share the space for two opposed arms, the donor's lower
                // half-ring and half a bond of label clearance across both links.
                let front = posed_ring_point(&cycles[donor], cycles[donor][2], turned[donor])?;
                HAWORTH_ARM + ((front[1] - source[1]).abs() + 0.5 * BOND) / 2.0
            } else {
                BOND
            };
            let oxygen = add(source, [direction * BOND * 0.75, rise * sign]);
            let methylene = add(oxygen, [direction * BOND, 0.0]);
            (
                vec![(path[1], oxygen), (path[2], methylene)],
                add(methylene, [0.0, -rise * other_sign]),
            )
        };
        connections.push(RingConnection {
            donor,
            acceptor,
            translation: subtract(destination, target),
            bridge,
        });
    }
    let mut origins = vec![None; cycles.len()];
    origins[0] = Some([0.0, 0.0]);
    while origins.iter().any(Option::is_none) {
        let mut progress = false;
        for link in &connections {
            match (origins[link.donor], origins[link.acceptor]) {
                (Some(origin), None) => {
                    origins[link.acceptor] = Some(add(origin, link.translation))
                }
                (None, Some(origin)) => {
                    origins[link.donor] = Some(subtract(origin, link.translation))
                }
                _ => continue,
            }
            progress = true;
        }
        if !progress {
            return Err("Haworth rings must form a connected carbohydrate".into());
        }
    }
    let poses = origins
        .into_iter()
        .zip(turned)
        .map(|(translation, half_turn)| RingPose {
            translation: translation.expect("all ring origins are placed"),
            half_turn,
        })
        .collect();
    Ok((poses, connections))
}

pub(super) fn place_bridges(
    points: &mut [Option<[f64; 2]>],
    poses: &[RingPose],
    connections: &[RingConnection],
) -> Result<(), String> {
    for link in connections {
        for &(atom, position) in &link.bridge {
            if points[atom]
                .replace(add(poses[link.donor].translation, position))
                .is_some()
            {
                return Err(format!("linked Haworth path places atom {atom} twice"));
            }
        }
    }
    Ok(())
}

fn ring_path_between(
    graph: &MolGraph,
    source_cycle: &[usize],
    target_cycle: &[usize],
    ring_atoms: &BTreeSet<usize>,
) -> Option<Vec<usize>> {
    let source_atoms: BTreeSet<_> = source_cycle.iter().copied().collect();
    let target_atoms: BTreeSet<_> = target_cycle.iter().copied().collect();
    let mut queue = VecDeque::new();
    let mut visited = BTreeSet::new();
    for &source in source_cycle {
        queue.push_back(vec![source]);
        visited.insert(source);
    }
    while let Some(path) = queue.pop_front() {
        let current = *path.last()?;
        for neighbor in neighbors(graph, current).ok()? {
            if source_atoms.contains(&neighbor) {
                continue;
            }
            if target_atoms.contains(&neighbor) {
                let mut complete = path;
                complete.push(neighbor);
                return Some(complete);
            }
            if ring_atoms.contains(&neighbor) || !visited.insert(neighbor) {
                continue;
            }
            let mut extended = path.clone();
            extended.push(neighbor);
            queue.push_back(extended);
        }
    }
    None
}

fn endpoint_sign(
    graph: &MolGraph,
    cycle: &[usize],
    center: usize,
    ligand: usize,
) -> Result<f64, String> {
    let index = cycle
        .iter()
        .position(|candidate| *candidate == center)
        .ok_or_else(|| format!("glycosidic endpoint {center} is outside its ring"))?;
    let previous = cycle[(index + cycle.len() - 1) % cycle.len()];
    let next = cycle[(index + 1) % cycle.len()];
    substituent_sign(graph, ligand, (center, previous, next))
}
