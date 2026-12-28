//! Cyclic carbohydrate projection planning.

mod connections;
mod rings;
mod side_chain;

use std::collections::{BTreeMap, BTreeSet};

use ferrum_chemistry::MolGraph;

use crate::haworth::{HAWORTH_ARM, HAWORTH_BOND, RingForm, ring_template};

use super::{Layout, clockwise, element, neighbors};

pub use rings::oxygen_carbon_cycles;

const BOND: f64 = HAWORTH_BOND;
const METHYLOL_OXYGEN_OFFSET: f64 = 23.0;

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
    let (translations, connections) = connections::connections(graph, &cycles)?;
    let mut points = vec![None; graph.atoms().len()];
    for (index, cycle) in cycles.iter().enumerate() {
        place_ring(&mut points, cycle, translations[index])?;
    }
    connections::place_bridges(&mut points, &translations, &connections)?;
    let wedges = side_chain::place(graph, &cycles, &translations, &mut points)?;
    place_substituents(graph, &cycles, &translations, &mut points)?;
    let points = points
        .into_iter()
        .enumerate()
        .map(|(atom, point)| point.ok_or_else(|| format!("could not place atom {atom}")))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Layout {
        points,
        rings: cycles,
        wedges,
        hydrogens: Vec::new(),
    })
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
) -> Result<(), String> {
    let polygon = ring_template(ring_form(cycle)?);
    for (&atom, point) in cycle.iter().zip(polygon) {
        let point = if pose.half_turn {
            [-point[0] * BOND, -point[1] * BOND]
        } else {
            [point[0] * BOND, point[1] * BOND]
        };
        points[atom] = Some(add(point, pose.translation));
    }
    Ok(())
}

fn ring_point(cycle: &[usize], atom: usize) -> Result<[f64; 2], String> {
    let Some(index) = cycle.iter().position(|candidate| *candidate == atom) else {
        return Err(format!(
            "linked Haworth atom {atom} is not in its declared ring"
        ));
    };
    ring_template(ring_form(cycle)?)
        .get(index)
        .map(|[x, y]| [x * BOND, y * BOND])
        .ok_or_else(|| format!("linked Haworth ring has unsupported size {}", cycle.len()))
}

fn ring_form(cycle: &[usize]) -> Result<RingForm, String> {
    match cycle.len() {
        6 => Ok(RingForm::Pyranose),
        5 => Ok(RingForm::Furanose),
        size => Err(format!("linked Haworth ring has unsupported size {size}")),
    }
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
                place_continuation(graph, atom, placed[0].0, placed[0].1, points, cycles)?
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
    // A methylol projecting over the ring oxygen needs clearance for the
    // subscript and the oxygen label on the back edge of a furanose.
    let arm = if element(graph, ligand)? == 6
        && element(graph, next)? == 8
        && points[next].is_some_and(|oxygen| (oxygen[1] - center_point[1]) * sign > 0.0)
    {
        HAWORTH_ARM + BOND * 0.15
    } else {
        HAWORTH_ARM
    };
    Ok([center_point[0], center_point[1] + arm * sign])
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

fn place_continuation(
    graph: &MolGraph,
    atom: usize,
    parent: usize,
    parent_point: [f64; 2],
    points: &mut [Option<[f64; 2]>],
    cycles: &[Vec<usize>],
) -> Result<[f64; 2], String> {
    let ligands = neighbors(graph, parent)?;
    let reference = ligands
        .iter()
        .enumerate()
        .find_map(|(slot, &ligand)| points[ligand].map(|point| (slot, ligand, point)));
    let Some((reference_slot, reference_atom, reference_point)) = reference else {
        return Err(format!(
            "Haworth projection cannot place detached atom {atom} from atom {parent}"
        ));
    };
    let [dx, dy] = subtract(parent_point, reference_point);
    if is_terminal_methylol_oxygen(graph, atom, parent)? {
        // A terminal CH2OH is one label. Lay out both atoms together.
        let mut offset = METHYLOL_OXYGEN_OFFSET;
        if let Some(ring) = cycles.iter().find(|cycle| cycle.contains(&reference_atom)) {
            let front = points[ring[2]].ok_or("unplaced ring front")?;
            let inward = (front[1] - reference_point[1]) * dy > 0.0;
            if inward && ring.len() == 6 && reference_atom == ring[5] {
                // The back carbon projects into the ring. Center CH2OH in
                // the strip between the back edge and the side vertices,
                // out of the way of opposing hydroxyls on the front edge.
                let side = points[ring[4]].ok_or("unplaced ring side")?;
                let y = (reference_point[1] + side[1]) / 2.0;
                points[parent] = Some([parent_point[0], y]);
                return Ok([
                    parent_point[0] + offset.copysign(front[0] - parent_point[0]),
                    y,
                ]);
            }
            // A side arm instead reads outwards, clear of the shoulder.
            if inward && parent_point[0] < front[0] {
                offset = -offset;
            }
        }
        return Ok([parent_point[0] + offset, parent_point[1]]);
    }
    let length = dx.hypot(dy);
    if length <= f64::EPSILON {
        return Err(format!(
            "Haworth projection cannot continue zero-length branch at atom {parent}"
        ));
    }
    if ligands.len() > 2 {
        // Any placed ligand anchors the same regular fan in source-bond order.
        let slot = ligands
            .iter()
            .position(|&ligand| ligand == atom)
            .ok_or("continuation atom is not bonded to its parent")?;
        let spacing = std::f64::consts::TAU / ligands.len() as f64;
        let bearing = (-dy).atan2(-dx) + (slot as f64 - reference_slot as f64) * spacing;
        let (sin, cos) = bearing.sin_cos();
        return Ok(add(parent_point, [BOND * cos, BOND * sin]));
    }
    Ok([
        parent_point[0] + BOND * dx / length,
        parent_point[1] + BOND * dy / length,
    ])
}

/// Return whether `atom` is the hydroxyl oxygen of a terminal methylol group.
///
/// The predicate deliberately uses only graph topology and elements so marker
/// lowering can apply the same condensed-label rule as cyclic projections.
pub fn is_terminal_methylol_oxygen(
    graph: &MolGraph,
    atom: usize,
    parent: usize,
) -> Result<bool, String> {
    if element(graph, atom)? != 8 || element(graph, parent)? != 6 {
        return Ok(false);
    }
    let atom_neighbors = neighbors(graph, atom)?;
    let parent_neighbors = neighbors(graph, parent)?;
    Ok(atom_neighbors == [parent]
        && parent_neighbors.len() == 2
        && [atom, parent]
            .iter()
            .all(|&index| graph.atoms()[index].formal_charge().unwrap_or_default() == 0)
        && parent_neighbors.iter().all(|&neighbor| {
            super::bond_order(graph, parent, neighbor) == Some(ferrum_chemistry::BondOrder::Single)
                && (neighbor == atom || graph.atoms()[neighbor].atomic_number().get() == 6)
        }))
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
    fn projects_indexed_pyranose_with_canonical_ring_identity() {
        let layout = haworth(&pyranose_ring()).unwrap();
        assert_eq!(layout.points.len(), 6);
        let expected = super::ring_template(super::RingForm::Pyranose)
            .iter()
            .map(|[x, y]| [x * super::BOND, y * super::BOND])
            .collect::<Vec<_>>();
        assert_eq!(layout.points, expected);
        assert_eq!(layout.rings, vec![vec![0, 1, 2, 3, 4, 5]]);
    }

    #[test]
    fn glucose_6_phosphate_places_each_phosphate_oxygen_on_its_own_bearing() {
        use crate::sugar_projection::{AnomerV1, sugar_code_graph_v1};

        let glucose = sugar_code_graph_v1("ARLRDM", super::RingForm::Pyranose, AnomerV1::Beta)
            .expect("beta-D-glucopyranose");
        let mut atoms = glucose.atoms().to_vec();
        let mut bonds = glucose.bonds().to_vec();
        let ester_oxygen = external_oxygen(&glucose, &[], 6).expect("C6 hydroxyl");
        let phosphorus = atoms.len();
        for (number, charge) in [(15, 0), (8, 0), (8, -1), (8, -1)] {
            atoms.push(
                MolAtom::new(
                    AtomicNumber::try_from(number).unwrap(),
                    Some(charge),
                    None,
                    None,
                    false,
                )
                .unwrap(),
            );
        }
        // Put the ester bond last to exercise source ordering with the terminal atoms first.
        let oxygens = [phosphorus + 1, phosphorus + 2, phosphorus + 3, ester_oxygen];
        for (oxygen, order) in oxygens.into_iter().zip([
            BondOrder::Double,
            BondOrder::Single,
            BondOrder::Single,
            BondOrder::Single,
        ]) {
            bonds.push(MolBond::new(phosphorus, oxygen, order, false));
        }
        let graph = MolGraph::new(atoms, bonds, None).unwrap();
        let points = haworth(&graph).unwrap().points;
        for (index, oxygen) in oxygens.iter().enumerate() {
            let [dx, dy] = super::subtract(points[*oxygen], points[phosphorus]);
            assert!((dx.hypot(dy) - super::BOND).abs() < 1e-9);
            for other in &oxygens[..index] {
                let [dx, dy] = super::subtract(points[*oxygen], points[*other]);
                assert!(
                    dx.hypot(dy) > super::BOND,
                    "overlapping phosphate oxygens {oxygen}, {other}"
                );
            }
        }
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
        assert_eq!(sucrose_layout.rings, sucrose_cycles);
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

        for smiles in [
            "OC[C@H]1O[C@H](O[C@H]2[C@H](O)[C@@H](O)[C@@H](O[C@H]3[C@H](O)[C@@H](O)[C@@H](O)O[C@@H]3CO)O[C@@H]2CO)[C@H](O)[C@@H](O)[C@@H]1O",
            "OC[C@H]1O[C@H](OC[C@H]2O[C@@H](O)[C@H](O)[C@@H](O)[C@@H]2O[C@H]2O[C@H](CO)[C@@H](O)[C@H](O)[C@H]2O)[C@H](O)[C@@H](O)[C@@H]1O",
        ] {
            let molecule = engine
                .smiles_to_molecule(smiles)
                .expect("configured branched sugar parses");
            let layout = haworth(molecule.molecule())
                .expect("configured linked trisaccharide has a Haworth projection");
            assert_eq!(layout.rings.len(), 3);
            assert!(
                layout
                    .points
                    .iter()
                    .all(|point| point[0].is_finite() && point[1].is_finite())
            );
        }
    }
}
