//! Bounded repair for unusably crowded native two-dimensional depictions.

mod crossings;
mod terminal_chains;
#[cfg(test)]
use crossings::crossing_bond_count;
use crossings::uncross_through_rotatable_bridges;

use std::collections::{BTreeSet, VecDeque};

use ferrum_chemistry::{
    AtomChirality, BondDirection, BondStereo, ChemEngine, ChemistryError, Coordinates, MolGraph,
    Point2,
};

const CROWDING_RATIO: f64 = 0.45;
const NONENDPOINT_BOND_CLEARANCE_RATIO: f64 = 0.55;
const RELAXATION_ITERATIONS: usize = 96;
const REPULSION_RATIO: f64 = 0.85;
const MAXIMUM_STEP_RATIO: f64 = 0.12;
const BOND_STIFFNESS: f64 = 0.14;

/// Each hinge or chain trial scans pairs of atoms or bonds. Scale the number
/// of trials by the cost of a pair scan on a full V2000 record. Larger inputs
/// still receive stereo and placement validation.
fn conformation_budget(atoms: usize, bonds: usize) -> usize {
    const V2000_COUNT_LIMIT: usize = 999;
    let size = atoms.max(bonds).max(1);
    let pair_budget = V2000_COUNT_LIMIT * V2000_COUNT_LIMIT;
    (pair_budget / size.saturating_mul(size)).min(RELAXATION_ITERATIONS)
}

/// Keep authored positions when the drawing is legible and agrees with its graph.
/// For crowded native input, prefer fresh coordinates only if they cannot discard
/// stereo. Final placement checks the ligand sides against the source graph.
pub(crate) fn repair_crowded_native_depiction_v1<E: ChemEngine + ?Sized>(
    engine: &E,
    graph: MolGraph,
) -> Result<MolGraph, ChemistryError> {
    let Some(source) = graph.coordinates() else {
        return Ok(graph);
    };
    let bonded_pairs = bonded_pairs(&graph);
    let coordinates = if !has_authored_stereo(&graph)
        && requires_repair(source.points(), &graph, &bonded_pairs)
    {
        engine.generate_2d_coordinates(&graph)?
    } else {
        source.clone()
    };
    let points = repair_coordinates(&graph, coordinates)?;
    graph
        .with_coordinates(points)
        .map_err(|_| ChemistryError::OperationUnavailable {
            operation: "repair_crowded_native_depiction_v1",
        })
}

/// A new layout can also open curled terminal chains without moving authored XY.
pub(super) fn repair_generated_coordinates(
    graph: &MolGraph,
    generated: Coordinates,
) -> Result<Coordinates, ChemistryError> {
    let repaired = repair_coordinates(graph, generated)?;
    Ok(terminal_chains::open_terminal_chains(graph, repaired))
}

fn repair_coordinates(
    graph: &MolGraph,
    generated: Coordinates,
) -> Result<Coordinates, ChemistryError> {
    if generated.points().len() != graph.atoms().len() {
        return Err(ChemistryError::CoordinateGenerationFailed {
            reason: "expected one coordinate per atom".to_owned(),
        });
    }
    let pairs = bonded_pairs(graph);
    // Untangle rigid branches before repulsion can push a ligand across its axis.
    let mut coordinates = uncross_through_rotatable_bridges(graph, generated);
    // A rigid motion can bring previously distant branches together. Give
    // those new contacts one more pass under the same clearance constraints.
    for _ in 0..2 {
        if !requires_repair(coordinates.points(), graph, &pairs) {
            break;
        }
        let relaxed = relax_crowded_points(coordinates.points(), graph, &pairs);
        coordinates = uncross_through_rotatable_bridges(graph, relaxed);
    }
    Ok(coordinates)
}

/// Keep atom and bond indices together so each cut explores each edge at most twice.
fn neighbor_index(graph: &MolGraph) -> Vec<Vec<(usize, usize)>> {
    let mut neighbors = vec![Vec::new(); graph.atoms().len()];
    for (index, bond) in graph.bonds().iter().enumerate() {
        neighbors[bond.start()].push((bond.end(), index));
        neighbors[bond.end()].push((bond.start(), index));
    }
    neighbors
}

fn component_without_bond(
    neighbors: &[Vec<(usize, usize)>],
    excluded_bond: usize,
    root: usize,
) -> Vec<usize> {
    let mut visited = vec![false; neighbors.len()];
    let mut queue = VecDeque::from([root]);
    visited[root] = true;
    while let Some(current) = queue.pop_front() {
        for &(next, bond_index) in &neighbors[current] {
            if bond_index == excluded_bond {
                continue;
            }
            if !visited[next] {
                visited[next] = true;
                queue.push_back(next);
            }
        }
    }
    visited
        .iter()
        .enumerate()
        .filter_map(|(index, present)| present.then_some(index))
        .collect()
}

#[cfg(test)]
fn ligand_sides_match(
    points: &[Point2],
    start: usize,
    end: usize,
    start_ligand: usize,
    end_ligand: usize,
) -> Option<bool> {
    let start_side = axis_side(
        *points.get(start)?,
        *points.get(end)?,
        *points.get(start_ligand)?,
    );
    let end_side = axis_side(
        *points.get(start)?,
        *points.get(end)?,
        *points.get(end_ligand)?,
    );
    Some(start_side? == end_side?)
}

#[cfg(test)]
fn axis_side(start: Point2, end: Point2, point: Point2) -> Option<bool> {
    let cross = (end.x() - start.x()) * (point.y() - start.y())
        - (end.y() - start.y()) * (point.x() - start.x());
    (cross.abs() > f64::EPSILON).then_some(cross.is_sign_positive())
}

fn reflect_across_axis(points: &mut [Point2], indices: &[usize], start: usize, end: usize) {
    let first = points[start];
    let second = points[end];
    let axis_x = second.x() - first.x();
    let axis_y = second.y() - first.y();
    let length_squared = axis_x * axis_x + axis_y * axis_y;
    if length_squared <= f64::EPSILON {
        return;
    }
    for &index in indices {
        let point = points[index];
        let fraction =
            ((point.x() - first.x()) * axis_x + (point.y() - first.y()) * axis_y) / length_squared;
        let projected_x = first.x() + fraction * axis_x;
        let projected_y = first.y() + fraction * axis_y;
        points[index] = Point2::new(2.0 * projected_x - point.x(), 2.0 * projected_y - point.y())
            .expect("reflection of finite coordinates remains finite");
    }
}

fn requires_repair(
    points: &[Point2],
    graph: &MolGraph,
    bonded_pairs: &BTreeSet<(usize, usize)>,
) -> bool {
    has_severe_nonbonded_crowding(points, graph, bonded_pairs)
        || has_nonendpoint_bond_crowding(points, graph)
}

fn has_severe_nonbonded_crowding(
    points: &[Point2],
    graph: &MolGraph,
    bonded_pairs: &BTreeSet<(usize, usize)>,
) -> bool {
    let Some(mean_bond_length) = mean_bond_length(points, graph) else {
        return false;
    };
    let minimum = mean_bond_length * CROWDING_RATIO;
    points.iter().enumerate().any(|(first_index, first)| {
        points
            .iter()
            .enumerate()
            .skip(first_index + 1)
            .any(|(second_index, second)| {
                !bonded_pairs.contains(&(first_index, second_index))
                    && distance(*first, *second) < minimum
            })
    })
}

fn neighbor_center(points: &[Point2], adjacent: &[(usize, usize)]) -> (f64, f64) {
    let (x, y) = adjacent.iter().fold((0.0, 0.0), |(x, y), &(i, _)| {
        (x + points[i].x(), y + points[i].y())
    });
    let count = adjacent.len().max(1) as f64;
    (x / count, y / count)
}

fn relax_crowded_points(
    points: &[Point2],
    graph: &MolGraph,
    bonded_pairs: &BTreeSet<(usize, usize)>,
) -> Coordinates {
    let Some(mean_bond_length) = mean_bond_length(points, graph) else {
        return Coordinates::new(points.to_vec());
    };
    let neighbors = neighbor_index(graph);
    let coincident = mean_bond_length * f64::EPSILON.sqrt();
    let repulsion_range = mean_bond_length * REPULSION_RATIO;
    let maximum_step = mean_bond_length * MAXIMUM_STEP_RATIO;
    // Clear of a collision, a ring can still have badly stretched bonds.
    // Let the springs settle for the full relaxation pass.
    let mut relaxed = points.to_vec();
    for _ in 0..RELAXATION_ITERATIONS {
        let mut shifts = vec![(0.0, 0.0); relaxed.len()];
        for first_index in 0..relaxed.len() {
            for second_index in first_index + 1..relaxed.len() {
                if bonded_pairs.contains(&(first_index, second_index)) {
                    continue;
                }
                let (dx, dy) = displacement(relaxed[first_index], relaxed[second_index]);
                let separation = (dx * dx + dy * dy).sqrt();
                if separation >= repulsion_range {
                    continue;
                }
                let (unit_x, unit_y) = if separation > coincident {
                    (dx / separation, dy / separation)
                } else {
                    // Coincident atoms in bridged rings have no reliable axis.
                    // Pull each toward its own neighbors, independent of atom order.
                    let (ax, ay) = neighbor_center(&relaxed, &neighbors[first_index]);
                    let (bx, by) = neighbor_center(&relaxed, &neighbors[second_index]);
                    let length = (ax - bx).hypot(ay - by);
                    if length <= coincident {
                        continue;
                    }
                    ((ax - bx) / length, (ay - by) / length)
                };
                let push = (repulsion_range - separation) * 0.18;
                shifts[first_index].0 += unit_x * push;
                shifts[first_index].1 += unit_y * push;
                shifts[second_index].0 -= unit_x * push;
                shifts[second_index].1 -= unit_y * push;
            }
        }
        for bond in graph.bonds() {
            let first_index = bond.start();
            let second_index = bond.end();
            let (dx, dy) = displacement(relaxed[first_index], relaxed[second_index]);
            let separation = (dx * dx + dy * dy).sqrt();
            if separation <= f64::EPSILON {
                continue;
            }
            let correction = (separation - mean_bond_length) * BOND_STIFFNESS;
            let unit_x = dx / separation;
            let unit_y = dy / separation;
            shifts[first_index].0 -= unit_x * correction;
            shifts[first_index].1 -= unit_y * correction;
            shifts[second_index].0 += unit_x * correction;
            shifts[second_index].1 += unit_y * correction;
        }
        for bond in graph.bonds() {
            let first_index = bond.start();
            let second_index = bond.end();
            for atom_index in 0..relaxed.len() {
                if atom_index == first_index || atom_index == second_index {
                    continue;
                }
                // An E/Z ligand usually projects beyond the end of its
                // double bond. Repel it from the entire axis so it cannot
                // slide across the extension while moving away from a clash.
                let stereo_ligand = bond
                    .stereo_atoms()
                    .is_some_and(|(a, b)| a == atom_index || b == atom_index);
                let (closest, fraction) = nearest_on_bond(
                    relaxed[atom_index],
                    relaxed[first_index],
                    relaxed[second_index],
                    stereo_ligand,
                );
                let (dx, dy) = displacement(relaxed[atom_index], closest);
                let separation = (dx * dx + dy * dy).sqrt();
                // Let the atom pair separate first when the closest bond
                // endpoint coincides with this atom.
                if separation >= repulsion_range || separation <= coincident {
                    continue;
                }
                let (unit_x, unit_y) = (dx / separation, dy / separation);
                let push = (repulsion_range - separation) * 0.12;
                shifts[atom_index].0 += unit_x * push;
                shifts[atom_index].1 += unit_y * push;
                let first_share = 1.0 - fraction;
                shifts[first_index].0 -= unit_x * push * first_share;
                shifts[first_index].1 -= unit_y * push * first_share;
                shifts[second_index].0 -= unit_x * push * fraction;
                shifts[second_index].1 -= unit_y * push * fraction;
            }
        }
        // Bond lengths alone let rings fold during repulsion. A two-bond
        // vertex should follow its neighbors without losing its original bend.
        for (i, adjacent) in neighbors.iter().enumerate() {
            if adjacent.len() == 2 {
                let (x, y) = neighbor_center(&relaxed, adjacent);
                let (x0, y0) = neighbor_center(points, adjacent);
                let (dx, dy) = displacement(relaxed[i], points[i]);
                shifts[i].0 += (x - x0 - dx) * BOND_STIFFNESS / 2.0;
                shifts[i].1 += (y - y0 - dy) * BOND_STIFFNESS / 2.0;
            }
        }
        for (index, point) in relaxed.iter_mut().enumerate() {
            let (shift_x, shift_y) = limited_shift(shifts[index], maximum_step);
            *point = Point2::new(point.x() + shift_x, point.y() + shift_y)
                .expect("bounded finite relaxation preserves finite coordinates");
        }
    }
    Coordinates::new(relaxed)
}

fn has_nonendpoint_bond_crowding(points: &[Point2], graph: &MolGraph) -> bool {
    let Some(mean_bond_length) = mean_bond_length(points, graph) else {
        return false;
    };
    let minimum = mean_bond_length * NONENDPOINT_BOND_CLEARANCE_RATIO;
    graph.bonds().iter().any(|bond| {
        points.iter().enumerate().any(|(atom_index, point)| {
            atom_index != bond.start()
                && atom_index != bond.end()
                && distance(
                    *point,
                    closest_point_on_segment(*point, points[bond.start()], points[bond.end()]),
                ) < minimum
        })
    })
}

fn closest_point_on_segment(point: Point2, first: Point2, second: Point2) -> Point2 {
    nearest_on_bond(point, first, second, false).0
}

fn nearest_on_bond(
    point: Point2,
    first: Point2,
    second: Point2,
    extend_axis: bool,
) -> (Point2, f64) {
    let (segment_x, segment_y) = displacement(second, first);
    let length_squared = segment_x * segment_x + segment_y * segment_y;
    if length_squared <= f64::EPSILON {
        return (first, 0.0);
    }
    let (point_x, point_y) = displacement(point, first);
    let fraction = (point_x * segment_x + point_y * segment_y) / length_squared;
    let fraction = if extend_axis {
        fraction
    } else {
        fraction.clamp(0.0, 1.0)
    };
    (
        Point2::new(
            first.x() + segment_x * fraction,
            first.y() + segment_y * fraction,
        )
        .expect("finite segment projection"),
        fraction,
    )
}

fn mean_bond_length(points: &[Point2], graph: &MolGraph) -> Option<f64> {
    let bonds = graph.bonds();
    (!bonds.is_empty())
        .then(|| {
            bonds
                .iter()
                .map(|bond| distance(points[bond.start()], points[bond.end()]))
                .sum::<f64>()
                / bonds.len() as f64
        })
        .filter(|length| length.is_finite() && *length > 0.0)
}

fn bonded_pairs(graph: &MolGraph) -> BTreeSet<(usize, usize)> {
    graph
        .bonds()
        .iter()
        .map(|bond| (bond.start().min(bond.end()), bond.start().max(bond.end())))
        .collect()
}

fn has_authored_stereo(graph: &MolGraph) -> bool {
    graph
        .atoms()
        .iter()
        .any(|atom| atom.chirality() != AtomChirality::Unspecified)
        || graph.bonds().iter().any(|bond| {
            bond.stereo() != BondStereo::None || bond.direction() != BondDirection::None
        })
}

fn distance(first: Point2, second: Point2) -> f64 {
    let (dx, dy) = displacement(first, second);
    (dx * dx + dy * dy).sqrt()
}

fn displacement(first: Point2, second: Point2) -> (f64, f64) {
    (first.x() - second.x(), first.y() - second.y())
}

fn limited_shift(shift: (f64, f64), limit: f64) -> (f64, f64) {
    let length = (shift.0 * shift.0 + shift.1 * shift.1).sqrt();
    if length <= limit || length <= f64::EPSILON {
        shift
    } else {
        (shift.0 * limit / length, shift.1 * limit / length)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ferrum_chemistry::{
        AtomicNumber, BondOrder, KekulizeOptions, MolAtom, MolBond, SmilesMolecule,
    };
    use ferrum_geometry::{MoleculePlacementV1, Point2 as GeometryPoint2};

    struct NoCoordinateGenerationEngine;

    impl ChemEngine for NoCoordinateGenerationEngine {
        fn smiles_to_molecule(&self, _smiles: &str) -> Result<SmilesMolecule, ChemistryError> {
            Err(ChemistryError::OperationUnavailable {
                operation: "smiles_to_molecule",
            })
        }

        fn generate_2d_coordinates(
            &self,
            _molecule: &MolGraph,
        ) -> Result<Coordinates, ChemistryError> {
            Err(ChemistryError::OperationUnavailable {
                operation: "generate_2d_coordinates",
            })
        }

        fn kekulize(
            &self,
            molecule: &MolGraph,
            _options: KekulizeOptions,
        ) -> Result<MolGraph, ChemistryError> {
            Ok(molecule.clone())
        }
    }

    fn carbon(explicit_hydrogens: u16) -> MolAtom {
        MolAtom::new(
            AtomicNumber::from_symbol("C").expect("carbon is supported"),
            Some(0),
            None,
            Some(explicit_hydrogens),
            false,
        )
        .expect("carbon atom is valid")
    }

    fn collision_graph() -> MolGraph {
        let center = carbon(1).with_chirality(AtomChirality::TetrahedralCw);
        MolGraph::new(
            vec![center, carbon(0), carbon(0), carbon(0)],
            vec![
                MolBond::directed(0, 1, BondOrder::Single, false, BondDirection::BeginWedge)
                    .expect("wedge bond is valid"),
                MolBond::new(0, 2, BondOrder::Single, false),
                MolBond::new(0, 3, BondOrder::Single, false),
            ],
            Some(Coordinates::new(vec![
                Point2::new(0.0, 0.0).expect("finite point"),
                Point2::new(20.0, 0.0).expect("finite point"),
                Point2::new(10.0, 1.0).expect("finite point"),
                Point2::new(0.0, 20.0).expect("finite point"),
            ])),
        )
        .expect("collision graph is valid")
    }

    #[test]
    fn repairs_a_nonendpoint_bond_collision_without_losing_stereo_facts() {
        let graph = collision_graph();
        let source_points = graph.coordinates().expect("source coordinates").points();
        assert!(has_nonendpoint_bond_crowding(source_points, &graph));
        assert!(!has_severe_nonbonded_crowding(
            source_points,
            &graph,
            &bonded_pairs(&graph)
        ));

        let repaired =
            repair_crowded_native_depiction_v1(&NoCoordinateGenerationEngine, graph.clone())
                .expect("stereo-bearing collision repairs without new coordinates");

        assert_eq!(repaired.atoms(), graph.atoms());
        assert_eq!(repaired.bonds(), graph.bonds());
        assert_eq!(
            repaired.atoms()[0].chirality(),
            AtomChirality::TetrahedralCw
        );
        assert_eq!(repaired.bonds()[0].direction(), BondDirection::BeginWedge);
        let repaired_points = repaired
            .coordinates()
            .expect("repaired coordinates")
            .points();
        assert_ne!(repaired_points, source_points);
        assert!(!has_nonendpoint_bond_crowding(repaired_points, &repaired));

        let placement = MoleculePlacementV1::new(
            40.0,
            GeometryPoint2::new(100.0, 100.0).expect("finite placement anchor"),
        )
        .expect("valid placement");
        let prepared = crate::prepare_complete_graph_for_document_v2(
            &NoCoordinateGenerationEngine,
            &repaired,
            placement,
        )
        .expect("repaired stereo graph prepares for a document");
        let depiction = prepared
            .stereo_depictions()
            .expect("directed stereo retains a depiction")
            .directed_bonds()
            .first()
            .expect("wedge has one directed depiction");
        assert_eq!(depiction.endpoints(), (0, 1));
        // In the y-down page frame, ligands 2, 3 and the implicit H form
        // a counterclockwise face. A hash depicts the retained CW center.
        assert_eq!(
            depiction.presentation(),
            crate::DocumentBondPresentationV1::HashedWedge
        );
    }

    #[test]
    fn rigid_trials_scale_with_pair_cost_and_skip_record_sized_inputs() {
        assert_eq!(conformation_budget(64, 68), RELAXATION_ITERATIONS);
        assert_eq!(conformation_budget(999, 999), 1);
        assert_eq!(conformation_budget(10_000, 20_000), 0);
    }

    #[test]
    fn a_folded_diene_opens_without_stretching_or_inverting_its_cis_bends() {
        // Six successive 60-degree turns bring the free ends to the same point.
        let h = 3.0_f64.sqrt() / 2.0;
        let folded = Coordinates::new(
            [
                (0., 0.),
                (1., 0.),
                (1.5, h),
                (1., 2. * h),
                (0., 2. * h),
                (-0.5, h),
                (0., 0.),
            ]
            .into_iter()
            .map(|(x, y)| Point2::new(x, y).expect("finite"))
            .collect(),
        );
        let bonds = (0..6)
            .map(|i| {
                if i == 1 || i == 4 {
                    MolBond::new(i, i + 1, BondOrder::Double, false).with_stereo_facts(
                        BondStereo::Z,
                        BondDirection::None,
                        Some((i - 1, i + 2)),
                    )
                } else {
                    MolBond::new(i, i + 1, BondOrder::Single, false)
                }
            })
            .collect();
        let graph = MolGraph::new(vec![carbon(0); 7], bonds, None).expect("configured diene");
        let opened = terminal_chains::open_terminal_chains(&graph, folded);
        let points = opened.points();
        assert!(!requires_repair(points, &graph, &bonded_pairs(&graph)));
        assert!(
            points
                .windows(2)
                .all(|pair| (distance(pair[0], pair[1]) - 1.).abs() < 1e-10)
        );
        for i in [1, 4] {
            assert_eq!(
                ligand_sides_match(points, i, i + 1, i - 1, i + 2),
                Some(true)
            );
        }
    }

    #[test]
    fn uncrosses_only_through_an_acyclic_single_bond_rotation() {
        let source = Coordinates::new(vec![
            Point2::new(0.0, -1.0).expect("finite point"),
            Point2::new(0.0, 1.0).expect("finite point"),
            Point2::new(-1.0, 0.5).expect("finite point"),
            Point2::new(1.0, -0.5).expect("finite point"),
        ]);
        let graph = MolGraph::new(
            vec![carbon(0), carbon(0), carbon(0), carbon(0)],
            vec![
                MolBond::new(0, 1, BondOrder::Single, false),
                MolBond::new(1, 2, BondOrder::Single, false),
                MolBond::new(2, 3, BondOrder::Single, false),
            ],
            Some(source.clone()),
        )
        .expect("acyclic graph is valid");

        assert_eq!(crossing_bond_count(source.points(), &graph), 1);
        let repaired = uncross_through_rotatable_bridges(&graph, source);
        assert_eq!(crossing_bond_count(repaired.points(), &graph), 0);
        for bond in graph.bonds() {
            assert!(
                (distance(
                    repaired.points()[bond.start()],
                    repaired.points()[bond.end()]
                ) - distance(
                    graph.coordinates().expect("source coordinates").points()[bond.start()],
                    graph.coordinates().expect("source coordinates").points()[bond.end()],
                ))
                .abs()
                    < 1e-10
            );
        }
    }
}
