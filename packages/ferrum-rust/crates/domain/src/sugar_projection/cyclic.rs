//! Cyclic carbohydrate projection planning.

mod rings;

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use ferrum_chemistry::MolGraph;

use super::{Layout, clockwise, element, neighbors};

pub use rings::oxygen_carbon_cycles;

const BOND: f64 = 40.0;
const LINKED_RING_SEPARATION: f64 = BOND * 5.0;

#[derive(Clone, Debug)]
struct RingConnection {
    source_cycle: usize,
    target_cycle: usize,
    path: Vec<usize>,
}

#[derive(Clone, Copy, Debug)]
struct RingPose {
    translation: [f64; 2],
    half_turn: bool,
}

/// Plan a graph-driven Haworth projection for cyclic carbohydrate structures.
///
/// The result has one point per source atom, retains source atom indexing, and
/// chooses ring-substituent hemispheres from tetrahedral graph facts.
pub fn haworth(graph: &MolGraph) -> Result<Layout, String> {
    let mut cycles = oxygen_carbon_cycles(graph)
        .into_iter()
        .map(|cycle| orient_anomeric_carbon(graph, cycle))
        .collect::<Result<Vec<_>, _>>()?;
    // Put the glucopyranose donor first.  This gives disaccharides a stable
    // reading direction and lets the fructofuranose acceptor be turned as a
    // complete unit rather than distorting an individual linkage atom.
    cycles.sort_by_key(|cycle| std::cmp::Reverse(cycle.len()));
    if cycles.is_empty() {
        return Err("Haworth projection requires a five- or six-membered C/O ring".into());
    }
    let connections = ring_connections(graph, &cycles);
    let translations = ring_translations(graph, &cycles, &connections)?;
    let mut points = vec![None; graph.atoms().len()];
    let mut front = Vec::new();
    for (index, cycle) in cycles.iter().enumerate() {
        place_ring(&mut points, cycle, translations[index], &mut front);
    }
    place_connection_paths(graph, &cycles, &mut points, &connections)?;
    place_substituents(graph, &cycles, &translations, &mut points)?;
    let points = points
        .into_iter()
        .enumerate()
        .map(|(atom, point)| point.ok_or_else(|| format!("could not place atom {atom}")))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Layout {
        points,
        front,
        hydrogens: Vec::new(),
    })
}

fn ring_connections(graph: &MolGraph, cycles: &[Vec<usize>]) -> Vec<RingConnection> {
    let ring_atoms: BTreeSet<_> = cycles.iter().flatten().copied().collect();
    let mut connections = Vec::new();
    for source_cycle in 0..cycles.len() {
        for target_cycle in source_cycle + 1..cycles.len() {
            if let Some(path) = ring_path_between(
                graph,
                &cycles[source_cycle],
                &cycles[target_cycle],
                &ring_atoms,
            ) {
                connections.push(RingConnection {
                    source_cycle,
                    target_cycle,
                    path,
                });
            }
        }
    }
    connections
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

fn ring_translations(
    graph: &MolGraph,
    cycles: &[Vec<usize>],
    connections: &[RingConnection],
) -> Result<Vec<RingPose>, String> {
    let mut translations = vec![None; cycles.len()];
    translations[0] = Some(RingPose {
        translation: [0.0, 0.0],
        half_turn: false,
    });
    while translations.iter().any(Option::is_none) {
        let mut changed = false;
        for connection in connections {
            let (placed, unplaced, source_atom, target_atom) = match (
                translations[connection.source_cycle],
                translations[connection.target_cycle],
            ) {
                (Some(_), None) => (
                    connection.source_cycle,
                    connection.target_cycle,
                    connection.path[0],
                    *connection.path.last().expect("ring path has an endpoint"),
                ),
                (None, Some(_)) => (
                    connection.target_cycle,
                    connection.source_cycle,
                    *connection.path.last().expect("ring path has an endpoint"),
                    connection.path[0],
                ),
                _ => continue,
            };
            let placed_pose = translations[placed].expect("placed ring has translation");
            let source_local =
                posed_ring_point(&cycles[placed], source_atom, placed_pose.half_turn)?;
            let half_turn = needs_sucrose_half_turn(
                &cycles[placed],
                &cycles[unplaced],
                source_atom,
                target_atom,
            );
            let target_local = posed_ring_point(&cycles[unplaced], target_atom, half_turn)?;
            let source = add(source_local, placed_pose.translation);
            let target = linked_target_point(
                graph,
                &cycles[placed],
                &cycles[unplaced],
                &connection.path,
                source,
                half_turn,
            )?;
            translations[unplaced] = Some(RingPose {
                translation: subtract(target, target_local),
                half_turn,
            });
            changed = true;
        }
        if changed {
            continue;
        }
        let index = translations
            .iter()
            .position(Option::is_none)
            .expect("an unplaced ring exists");
        translations[index] = Some(RingPose {
            translation: [index as f64 * (LINKED_RING_SEPARATION * 2.0), 0.0],
            half_turn: false,
        });
    }
    Ok(translations
        .into_iter()
        .map(|translation| translation.expect("all rings were translated"))
        .collect())
}

fn place_connection_paths(
    graph: &MolGraph,
    cycles: &[Vec<usize>],
    points: &mut [Option<[f64; 2]>],
    connections: &[RingConnection],
) -> Result<(), String> {
    for connection in connections {
        let source = points[connection.path[0]].ok_or("linked ring source is unplaced")?;
        let path_points = linked_path_points(
            graph,
            &cycles[connection.source_cycle],
            &cycles[connection.target_cycle],
            &connection.path,
            source,
        )?;
        for (atom, point) in connection.path[1..connection.path.len() - 1]
            .iter()
            .copied()
            .zip(path_points)
        {
            match points[atom] {
                Some(existing) if existing != point => {
                    return Err(format!("linked Haworth path places atom {atom} twice"));
                }
                Some(_) => {}
                None => points[atom] = Some(point),
            }
        }
    }
    Ok(())
}

fn linked_target_point(
    graph: &MolGraph,
    source_cycle: &[usize],
    target_cycle: &[usize],
    path: &[usize],
    source: [f64; 2],
    target_half_turn: bool,
) -> Result<[f64; 2], String> {
    let points = linked_path_points(graph, source_cycle, target_cycle, path, source)?;
    match path.len() {
        3 => {
            let sign = endpoint_sign(graph, target_cycle, path[2], path[1])?;
            let sign = if target_half_turn { -sign } else { sign };
            Ok(add(
                points[0],
                [
                    link_direction(source_cycle, path[0]) * BOND * 1.05,
                    -BOND * sign,
                ],
            ))
        }
        4 => Ok(add(points[1], [0.0, BOND])),
        _ => Err("Haworth projection supports only 1-4 and 1-6 glycosidic paths".to_owned()),
    }
}

fn linked_path_points(
    graph: &MolGraph,
    source_cycle: &[usize],
    target_cycle: &[usize],
    path: &[usize],
    source: [f64; 2],
) -> Result<Vec<[f64; 2]>, String> {
    let direction = link_direction(source_cycle, path[0]);
    let source_sign = endpoint_sign(graph, source_cycle, path[0], path[1])?;
    let bridge = add(source, [direction * BOND * 1.05, BOND * source_sign]);
    match path.len() {
        3 => Ok(vec![bridge]),
        4 => {
            let _ = target_cycle;
            Ok(vec![bridge, add(bridge, [direction * BOND * 1.05, 0.0])])
        }
        _ => Err("Haworth projection supports only 1-4 and 1-6 glycosidic paths".to_owned()),
    }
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

fn link_direction(cycle: &[usize], endpoint: usize) -> f64 {
    if ring_point(cycle, endpoint).map_or(0.0, |point| point[0]) >= ring_center(cycle)[0] {
        1.0
    } else {
        -1.0
    }
}

fn orient_anomeric_carbon(graph: &MolGraph, cycle: Vec<usize>) -> Result<Vec<usize>, String> {
    let mut reversed = cycle.clone();
    reversed[1..].reverse();
    let has_oxygen = |candidate: &Vec<usize>| -> Result<bool, String> {
        Ok(neighbors(graph, candidate[1])?.into_iter().any(|neighbor| {
            !candidate.contains(&neighbor) && element(graph, neighbor).ok() == Some(8)
        }))
    };
    match (has_oxygen(&cycle)?, has_oxygen(&reversed)?) {
        (false, true) => Ok(reversed),
        _ => Ok(cycle),
    }
}

fn place_ring(
    points: &mut [Option<[f64; 2]>],
    cycle: &[usize],
    pose: RingPose,
    front: &mut Vec<(usize, usize)>,
) {
    let polygon: &[[f64; 2]] = if cycle.len() == 6 {
        // This is the conventional Haworth orientation.  The cycle is O5,
        // C1, C2, C3, C4, C5, so C1 is the right-most ring carbon and the
        // lower face is a continuous, readable front edge.
        &[
            [25.0, -60.0],
            [70.0, -20.0],
            [30.0, 20.0],
            [-20.0, 20.0],
            [-65.0, -20.0],
            [-25.0, -60.0],
        ]
    } else {
        // O4, C1, C2, C3, C4.  Keeping C1 at the right gives the same
        // anomer reading direction for furanoses and pyranoses.
        &[
            [15.0, -60.0],
            [65.0, -20.0],
            [35.0, 25.0],
            [-20.0, 30.0],
            [-60.0, -10.0],
        ]
    };
    for (&atom, point) in cycle.iter().zip(polygon) {
        let point = if pose.half_turn {
            [-point[0], -point[1]]
        } else {
            *point
        };
        points[atom] = Some(add(point, pose.translation));
    }
    // A half-turn moves the whole ring and every substituent together.  The
    // source-order front edges remain the same bonds, so their projected ink
    // rotates with the structure instead of changing which ring face is bold.
    for index in 1..cycle.len() - 2 {
        front.push((cycle[index], cycle[index + 1]));
    }
}

fn ring_point(cycle: &[usize], atom: usize) -> Result<[f64; 2], String> {
    let Some(index) = cycle.iter().position(|candidate| *candidate == atom) else {
        return Err(format!(
            "linked Haworth atom {atom} is not in its declared ring"
        ));
    };
    let points: &[[f64; 2]] = if cycle.len() == 6 {
        &[
            [25.0, -60.0],
            [70.0, -20.0],
            [30.0, 20.0],
            [-20.0, 20.0],
            [-65.0, -20.0],
            [-25.0, -60.0],
        ]
    } else {
        &[
            [15.0, -60.0],
            [65.0, -20.0],
            [35.0, 25.0],
            [-20.0, 30.0],
            [-60.0, -10.0],
        ]
    };
    points
        .get(index)
        .copied()
        .ok_or_else(|| format!("linked Haworth ring has unsupported size {}", cycle.len()))
}

fn posed_ring_point(cycle: &[usize], atom: usize, half_turn: bool) -> Result<[f64; 2], String> {
    let point = ring_point(cycle, atom)?;
    Ok(if half_turn {
        [-point[0], -point[1]]
    } else {
        point
    })
}

fn needs_sucrose_half_turn(
    source_cycle: &[usize],
    target_cycle: &[usize],
    source_atom: usize,
    target_atom: usize,
) -> bool {
    let source_slot = source_cycle.iter().position(|atom| *atom == source_atom);
    let target_slot = target_cycle.iter().position(|atom| *atom == target_atom);
    matches!(
        (
            source_cycle.len(),
            source_slot,
            target_cycle.len(),
            target_slot
        ),
        (6, Some(1), 5, Some(1))
    )
}

fn ring_center(cycle: &[usize]) -> [f64; 2] {
    let points = cycle
        .iter()
        .enumerate()
        .filter_map(|(index, atom)| ring_point(cycle, *atom).ok().map(|point| (index, point)));
    let (sum, count) = points.fold(([0.0, 0.0], 0_usize), |(sum, count), (_, point)| {
        ([sum[0] + point[0], sum[1] + point[1]], count + 1)
    });
    [sum[0] / count as f64, sum[1] / count as f64]
}

const fn add(first: [f64; 2], second: [f64; 2]) -> [f64; 2] {
    [first[0] + second[0], first[1] + second[1]]
}

const fn subtract(first: [f64; 2], second: [f64; 2]) -> [f64; 2] {
    [first[0] - second[0], first[1] - second[1]]
}

fn place_substituents(
    graph: &MolGraph,
    cycles: &[Vec<usize>],
    poses: &[RingPose],
    points: &mut [Option<[f64; 2]>],
) -> Result<(), String> {
    let ring_atoms: BTreeSet<_> = cycles.iter().flatten().copied().collect();
    let mut parents = BTreeMap::<usize, Vec<(usize, usize, usize, bool)>>::new();
    for (cycle_index, cycle) in cycles.iter().enumerate() {
        for (index, &center) in cycle.iter().enumerate() {
            let previous = cycle[(index + cycle.len() - 1) % cycle.len()];
            let next = cycle[(index + 1) % cycle.len()];
            for ligand in neighbors(graph, center)? {
                if ligand != previous && ligand != next && !ring_atoms.contains(&ligand) {
                    parents.entry(ligand).or_default().push((
                        center,
                        previous,
                        next,
                        poses[cycle_index].half_turn,
                    ));
                }
            }
        }
    }
    for _ in 0..graph.atoms().len() {
        let mut changed = false;
        for atom in 0..graph.atoms().len() {
            if points[atom].is_some() {
                continue;
            }
            let placed: Vec<_> = neighbors(graph, atom)?
                .into_iter()
                .filter_map(|neighbor| points[neighbor].map(|point| (neighbor, point)))
                .collect();
            if placed.is_empty() {
                continue;
            }
            let point = if placed.len() > 1 {
                bridge_point(graph, atom, parents.get(&atom), &placed)?
            } else if let Some(context) = parents.get(&atom) {
                let (center, previous, next, half_turn) = context[0];
                stereochemical_point(graph, atom, center, previous, next, half_turn, points)?
            } else {
                continuation_point(graph, atom, placed[0].0, placed[0].1, points)?
            };
            points[atom] = Some(point);
            changed = true;
        }
        if !changed {
            break;
        }
    }
    Ok(())
}

fn bridge_point(
    graph: &MolGraph,
    bridge: usize,
    contexts: Option<&Vec<(usize, usize, usize, bool)>>,
    placed: &[(usize, [f64; 2])],
) -> Result<[f64; 2], String> {
    let midpoint = midpoint(placed);
    let Some(contexts) = contexts else {
        return Ok(midpoint);
    };
    if contexts.len() < 2 {
        return Ok(midpoint);
    }
    let first = signed_substituent_sign(graph, bridge, contexts[0])?;
    let second = signed_substituent_sign(graph, bridge, contexts[1])?;
    if first == second {
        Ok([midpoint[0], midpoint[1] + BOND * first])
    } else {
        Ok(midpoint)
    }
}

fn stereochemical_point(
    graph: &MolGraph,
    ligand: usize,
    center: usize,
    previous: usize,
    next: usize,
    half_turn: bool,
    points: &[Option<[f64; 2]>],
) -> Result<[f64; 2], String> {
    let center_point = points[center].ok_or("ring center is unplaced")?;
    let sign = signed_substituent_sign(graph, ligand, (center, previous, next, half_turn))?;
    Ok([center_point[0], center_point[1] + BOND * sign])
}

fn substituent_sign(
    graph: &MolGraph,
    ligand: usize,
    (center, previous, next): (usize, usize, usize),
) -> Result<f64, String> {
    let fourth = neighbors(graph, center)?
        .into_iter()
        .find(|&neighbor| neighbor != previous && neighbor != next && neighbor != ligand);
    Ok(
        if clockwise(
            graph,
            center,
            [Some(previous), Some(next), Some(ligand), fourth],
        )? {
            1.0
        } else {
            -1.0
        },
    )
}

fn signed_substituent_sign(
    graph: &MolGraph,
    ligand: usize,
    (center, previous, next, half_turn): (usize, usize, usize, bool),
) -> Result<f64, String> {
    let sign = substituent_sign(graph, ligand, (center, previous, next))?;
    Ok(if half_turn { -sign } else { sign })
}

fn midpoint(points: &[(usize, [f64; 2])]) -> [f64; 2] {
    let (x, y) = points.iter().fold((0.0, 0.0), |(x, y), (_, point)| {
        (x + point[0], y + point[1])
    });
    [x / points.len() as f64, y / points.len() as f64]
}

fn continuation_point(
    graph: &MolGraph,
    atom: usize,
    parent: usize,
    parent_point: [f64; 2],
    points: &[Option<[f64; 2]>],
) -> Result<[f64; 2], String> {
    let grandparent = neighbors(graph, parent)?
        .into_iter()
        .filter(|&neighbor| neighbor != atom)
        .find_map(|neighbor| points[neighbor].map(|point| (neighbor, point)));
    let Some((_, grandparent_point)) = grandparent else {
        return Err(format!(
            "Haworth projection cannot place detached atom {atom} from atom {parent}"
        ));
    };
    let dx = parent_point[0] - grandparent_point[0];
    let dy = parent_point[1] - grandparent_point[1];
    let length = dx.hypot(dy);
    if length <= f64::EPSILON {
        return Err(format!(
            "Haworth projection cannot continue zero-length branch at atom {parent}"
        ));
    }
    Ok([
        parent_point[0] + BOND * dx / length,
        parent_point[1] + BOND * dy / length,
    ])
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ferrum_chemistry::{AtomicNumber, BondOrder, MolAtom, MolBond, MolGraph, NativeChemEngine};

    use super::{haworth, oxygen_carbon_cycles};

    fn pyranose_ring() -> MolGraph {
        let atom = |number| {
            MolAtom::new(
                AtomicNumber::try_from(number).unwrap(),
                None,
                None,
                None,
                false,
            )
            .unwrap()
        };
        let atoms = vec![atom(8), atom(6), atom(6), atom(6), atom(6), atom(6)];
        let bonds = (0..6)
            .map(|index| MolBond::new(index, (index + 1) % 6, BondOrder::Single, false))
            .collect();
        MolGraph::new(atoms, bonds, None).unwrap()
    }

    fn external_oxygen(graph: &MolGraph, cycle: &[usize], center: usize) -> Option<usize> {
        super::neighbors(graph, center)
            .ok()?
            .into_iter()
            .find(|atom| !cycle.contains(atom) && super::element(graph, *atom).ok() == Some(8))
    }

    #[test]
    fn finds_one_canonical_oxygen_carbon_ring() {
        let graph = pyranose_ring();
        assert_eq!(oxygen_carbon_cycles(&graph), vec![vec![0, 1, 2, 3, 4, 5]]);
    }

    #[test]
    fn projects_indexed_pyranose_face_at_forty_unit_scale() {
        let layout = haworth(&pyranose_ring()).unwrap();
        assert_eq!(layout.points.len(), 6);
        assert_eq!(layout.points[0], [25.0, -60.0]);
        assert_eq!(layout.points[1], [70.0, -20.0]);
        assert_eq!(layout.front, vec![(1, 2), (2, 3), (3, 4)]);
    }

    #[test]
    #[ignore = "requires FERRUM_SUGAR_PROJECTION_ADAPTER naming a sealed native adapter"]
    fn native_sugars_keep_haworth_sides_and_separate_linked_rings() {
        let adapter = std::env::var("FERRUM_SUGAR_PROJECTION_ADAPTER")
            .expect("set FERRUM_SUGAR_PROJECTION_ADAPTER to a sealed adapter");
        let engine = NativeChemEngine::load(Path::new(&adapter)).expect("native adapter loads");
        let alpha = engine
            .smiles_to_molecule("OC[C@H]1O[C@H](O)[C@H](O)[C@@H](O)[C@@H]1O")
            .expect("alpha glucose parses");
        let beta = engine
            .smiles_to_molecule("OC[C@H]1O[C@@H](O)[C@H](O)[C@@H](O)[C@@H]1O")
            .expect("beta glucose parses");
        let alpha_layout = haworth(alpha.molecule()).expect("alpha projects");
        let beta_layout = haworth(beta.molecule()).expect("beta projects");
        let alpha_cycle = super::orient_anomeric_carbon(
            alpha.molecule(),
            oxygen_carbon_cycles(alpha.molecule())[0].clone(),
        )
        .expect("alpha ring orients");
        let beta_cycle = super::orient_anomeric_carbon(
            beta.molecule(),
            oxygen_carbon_cycles(beta.molecule())[0].clone(),
        )
        .expect("beta ring orients");
        let alpha_oxygen = external_oxygen(alpha.molecule(), &alpha_cycle, alpha_cycle[1])
            .expect("alpha has anomeric oxygen");
        let beta_oxygen = external_oxygen(beta.molecule(), &beta_cycle, beta_cycle[1])
            .expect("beta has anomeric oxygen");
        assert!(alpha_layout.points[alpha_oxygen][1] > alpha_layout.points[alpha_cycle[1]][1]);
        assert!(beta_layout.points[beta_oxygen][1] < beta_layout.points[beta_cycle[1]][1]);
        for (position, expected_down) in [(2, true), (3, false), (4, true), (5, false)] {
            let center = alpha_cycle[position];
            let attachment = super::neighbors(alpha.molecule(), center)
                .expect("ring center is valid")
                .into_iter()
                .find(|atom| !alpha_cycle.contains(atom))
                .expect("glucose ring center has one external group");
            assert_eq!(
                alpha_layout.points[attachment][1] > alpha_layout.points[center][1],
                expected_down,
                "alpha glucose ring position {position} has the expected Haworth side"
            );
        }
        let sucrose = engine
            .smiles_to_molecule(
                "OC[C@H]1O[C@@](CO)(O[C@H]2O[C@H](CO)[C@@H](O)[C@H](O)[C@H]2O)[C@@H](O)[C@@H]1O",
            )
            .expect("sucrose parses");
        let sucrose_layout = haworth(sucrose.molecule()).expect("sucrose projects");
        let mut sucrose_cycles = oxygen_carbon_cycles(sucrose.molecule())
            .into_iter()
            .map(|cycle| super::orient_anomeric_carbon(sucrose.molecule(), cycle))
            .collect::<Result<Vec<_>, _>>()
            .expect("sucrose rings orient");
        sucrose_cycles.sort_by_key(|cycle| std::cmp::Reverse(cycle.len()));
        assert_eq!(sucrose_cycles.len(), 2);
        assert!(
            sucrose_layout
                .points
                .iter()
                .all(|point| point[0].is_finite() && point[1].is_finite())
        );
        let first_maximum_x = sucrose_cycles[0]
            .iter()
            .map(|atom| sucrose_layout.points[*atom][0])
            .fold(f64::NEG_INFINITY, f64::max);
        let second_minimum_x = sucrose_cycles[1]
            .iter()
            .map(|atom| sucrose_layout.points[*atom][0])
            .fold(f64::INFINITY, f64::min);
        assert!(
            first_maximum_x + super::BOND < second_minimum_x,
            "linked Haworth rings retain a readable inter-ring gap"
        );

        let pyranose = &sucrose_cycles[0];
        let furanose = &sucrose_cycles[1];
        let furanose_center = furanose
            .iter()
            .map(|atom| sucrose_layout.points[*atom])
            .fold([0.0, 0.0], |sum, point| {
                [sum[0] + point[0], sum[1] + point[1]]
            });
        let furanose_center = [
            furanose_center[0] / furanose.len() as f64,
            furanose_center[1] / furanose.len() as f64,
        ];
        for (first, second) in [(furanose[1], furanose[2]), (furanose[2], furanose[3])] {
            assert!(
                sucrose_layout.front.contains(&(first, second)),
                "the furanose retains its molecular front edge after rotation"
            );
            let midpoint_y =
                (sucrose_layout.points[first][1] + sucrose_layout.points[second][1]) / 2.0;
            assert!(
                midpoint_y < furanose_center[1],
                "the complete furanose half-turn moves its unchanged front edge above the ring"
            );
        }
        let furanose_anomeric_carbon = furanose[1];
        let external = super::neighbors(sucrose.molecule(), furanose_anomeric_carbon)
            .expect("furanose anomeric carbon is valid")
            .into_iter()
            .filter(|atom| !furanose.contains(atom))
            .collect::<Vec<_>>();
        let glycosidic_oxygen = external
            .iter()
            .copied()
            .find(|atom| {
                super::element(sucrose.molecule(), *atom).ok() == Some(8)
                    && super::neighbors(sucrose.molecule(), *atom)
                        .ok()
                        .is_some_and(|neighbors| {
                            neighbors.iter().any(|neighbor| pyranose.contains(neighbor))
                        })
            })
            .expect("sucrose furanose has its glycosidic oxygen");
        let paired_methylol = external
            .iter()
            .copied()
            .find(|atom| super::element(sucrose.molecule(), *atom).ok() == Some(6))
            .expect("sucrose furanose has its paired methylol carbon");
        let center_y = sucrose_layout.points[furanose_anomeric_carbon][1];
        let glycosidic_side = (sucrose_layout.points[glycosidic_oxygen][1] - center_y).signum();
        let methylol_side = (sucrose_layout.points[paired_methylol][1] - center_y).signum();
        assert_eq!(
            glycosidic_side, -methylol_side,
            "the turned furanose keeps glycosidic oxygen and paired methylol on opposite sides"
        );
    }
}
