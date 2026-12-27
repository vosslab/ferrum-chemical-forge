//! Bounded repair for unusably crowded native two-dimensional depictions.

use std::collections::BTreeSet;

use ferrum_chemistry::{
    AtomChirality, BondDirection, BondStereo, ChemEngine, ChemistryError, Coordinates, MolGraph,
    Point2,
};

const CROWDING_RATIO: f64 = 0.45;
const NONENDPOINT_BOND_CLEARANCE_RATIO: f64 = 0.55;
const RELAXATION_ITERATIONS: usize = 96;
const REPULSION_RATIO: f64 = 0.85;
const MAXIMUM_STEP_RATIO: f64 = 0.12;

/// Replace only severely crowded native coordinates with a bounded fresh layout.
///
/// Native parsers normally provide useful source depictions. Ferrum retains them
/// unless a non-bonded pair is closer than `CROWDING_RATIO` of the mean bond
/// length, a state that cannot yield separate labels and bonds. Regeneration
/// retains the immutable graph and stereochemical facts. A bounded relaxation
/// supplies a deterministic last repair when the native layout still overlaps.
pub(crate) fn repair_crowded_native_depiction_v1<E: ChemEngine + ?Sized>(
    engine: &E,
    graph: MolGraph,
) -> Result<MolGraph, ChemistryError> {
    let Some(source) = graph.coordinates() else {
        return Ok(graph);
    };
    let bonded_pairs = bonded_pairs(&graph);
    if !requires_repair(source.points(), &graph, &bonded_pairs) {
        return Ok(graph);
    }
    let points = if has_authored_stereo(&graph) {
        relax_crowded_points(source.points(), &graph, &bonded_pairs)
    } else {
        repair_generated_coordinates(&graph, engine.generate_2d_coordinates(&graph)?)?
    };
    graph
        .with_coordinates(points)
        .map_err(|_| ChemistryError::OperationUnavailable {
            operation: "repair_crowded_native_depiction_v1",
        })
}

/// Apply the same clearance policy to regenerated and newly imported depictions.
pub(super) fn repair_generated_coordinates(
    graph: &MolGraph,
    generated: Coordinates,
) -> Result<Coordinates, ChemistryError> {
    if generated.points().len() != graph.atoms().len() {
        return Err(ChemistryError::CoordinateGenerationFailed {
            reason: "expected one coordinate per atom".to_owned(),
        });
    }
    let pairs = bonded_pairs(graph);
    if requires_repair(generated.points(), graph, &pairs) {
        Ok(relax_crowded_points(generated.points(), graph, &pairs))
    } else {
        Ok(generated)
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

fn relax_crowded_points(
    points: &[Point2],
    graph: &MolGraph,
    bonded_pairs: &BTreeSet<(usize, usize)>,
) -> Coordinates {
    let Some(mean_bond_length) = mean_bond_length(points, graph) else {
        return Coordinates::new(points.to_vec());
    };
    let repulsion_range = mean_bond_length * REPULSION_RATIO;
    let maximum_step = mean_bond_length * MAXIMUM_STEP_RATIO;
    let mut relaxed = points.to_vec();
    for _ in 0..RELAXATION_ITERATIONS {
        if !requires_repair(&relaxed, graph, bonded_pairs) {
            break;
        }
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
                let (unit_x, unit_y) = if separation > f64::EPSILON {
                    (dx / separation, dy / separation)
                } else {
                    deterministic_axis(first_index, second_index)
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
            let correction = (separation - mean_bond_length) * 0.14;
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
                let (closest, fraction) = closest_point_on_segment(
                    relaxed[atom_index],
                    relaxed[first_index],
                    relaxed[second_index],
                );
                let (dx, dy) = displacement(relaxed[atom_index], closest);
                let separation = (dx * dx + dy * dy).sqrt();
                if separation >= repulsion_range {
                    continue;
                }
                let (unit_x, unit_y) = if separation > f64::EPSILON {
                    (dx / separation, dy / separation)
                } else {
                    deterministic_axis(atom_index, first_index + second_index)
                };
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
                    closest_point_on_segment(*point, points[bond.start()], points[bond.end()]).0,
                ) < minimum
        })
    })
}

fn closest_point_on_segment(point: Point2, first: Point2, second: Point2) -> (Point2, f64) {
    let (segment_x, segment_y) = displacement(second, first);
    let length_squared = segment_x * segment_x + segment_y * segment_y;
    if length_squared <= f64::EPSILON {
        return (first, 0.0);
    }
    let (point_x, point_y) = displacement(point, first);
    let fraction = ((point_x * segment_x + point_y * segment_y) / length_squared).clamp(0.0, 1.0);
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

fn deterministic_axis(first: usize, second: usize) -> (f64, f64) {
    if (first + second).is_multiple_of(2) {
        (1.0, 0.0)
    } else {
        (0.0, 1.0)
    }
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
        assert_eq!(
            depiction.presentation(),
            crate::DocumentBondPresentationV1::SolidWedge
        );
    }
}
