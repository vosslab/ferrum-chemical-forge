//! Compare rigid conformations at single bonds that can separate crossed branches.

use ferrum_chemistry::{BondOrder, Coordinates, MolGraph, Point2};

use super::{
    RELAXATION_ITERATIONS, closest_point_on_segment, component_without_bond, distance,
    neighbor_index, reflect_across_axis,
};

/// A movable branch must detach on removal of a single bond. Preserve the
/// configured ligand angles at double bonds and keep bridged rings intact.
pub(super) fn uncross_through_rotatable_bridges(
    graph: &MolGraph,
    mut current: Coordinates,
) -> Coordinates {
    // Spend the size-dependent budget on complete hinge searches. A partial
    // turn at the first hinge can leave every other crossing untouched.
    let mut remaining = super::conformation_budget(graph.atoms().len(), graph.bonds().len());
    while remaining > 0 {
        let Some(next) = improve_crossing(graph, current.points(), &mut remaining) else {
            break;
        };
        current = next;
    }
    current
}

fn improve_crossing(
    graph: &MolGraph,
    points: &[Point2],
    remaining: &mut usize,
) -> Option<Coordinates> {
    let crossings: Vec<_> = crossing_pairs(points, graph)
        .take(RELAXATION_ITERATIONS)
        .collect();
    let limit = crossings.len();
    if limit == 0 {
        return None;
    }
    let neighbors = neighbor_index(graph);
    // Sweep the drawing from right to left so equivalent atom orders try
    // the same hinges first. The sum orders bond midpoints.
    let mut hinges: Vec<_> = graph
        .bonds()
        .iter()
        .enumerate()
        .filter(|(_, bond)| bond.order() == BondOrder::Single)
        .collect();
    let midpoint_x =
        |bond: &ferrum_chemistry::MolBond| points[bond.start()].x() + points[bond.end()].x();
    hinges.sort_by(|(_, a), (_, b)| midpoint_x(b).total_cmp(&midpoint_x(a)));
    for (bond_index, bond) in hinges {
        if *remaining == 0 {
            break;
        }
        let far = component_without_bond(&neighbors, bond_index, bond.end());
        if far.contains(&bond.start()) {
            continue;
        }
        let near = component_without_bond(&neighbors, bond_index, bond.start());
        let (moving, fixed_end, free_end) = if near.len() < far.len() {
            (near, bond.end(), bond.start())
        } else {
            (far, bond.start(), bond.end())
        };
        // A rigid motion cannot separate edges that move together.
        let moves = |edge: &ferrum_chemistry::MolBond| {
            moving.binary_search(&edge.start()).is_ok() || moving.binary_search(&edge.end()).is_ok()
        };
        if !crossings
            .iter()
            .any(|(first, second)| moves(first) != moves(second))
        {
            continue;
        }
        *remaining -= 1;
        let mut best = None;
        let mut fewest = limit;
        let mut clearance = 0.0;
        let mut consider = |candidate: Coordinates| {
            let count = crossing_pairs(candidate.points(), graph)
                .take(limit)
                .count();
            if count >= limit || count > fewest {
                return;
            }
            let gap = minimum_clearance(candidate.points(), graph);
            if gap > f64::EPSILON && (count < fewest || gap > clearance) {
                best = Some(candidate);
                fewest = count;
                clearance = gap;
            }
        };
        if moving.len() > 1 {
            let mut reflected = points.to_vec();
            reflect_across_axis(&mut reflected, &moving, bond.start(), bond.end());
            consider(Coordinates::new(reflected));
        }
        for pivot in [free_end, fixed_end] {
            // Both ends are valid hinges. Leave the named ligands at a configured
            // double bond at their original angles and only move its far side.
            let locked = graph.bonds().iter().any(|double| {
                double.stereo_atoms().is_some()
                    && (double.start() == pivot || double.end() == pivot)
            });
            if locked || (moving.len() == 1 && pivot == free_end) {
                continue;
            }
            // Subdivide a 60-degree zigzag turn to try nearby orientations.
            for step in 1..24 {
                consider(rotate_component(
                    points,
                    &moving,
                    pivot,
                    f64::from(step) * std::f64::consts::PI / 12.0,
                ));
            }
        }
        if best.is_some() {
            return best;
        }
    }
    None
}

fn minimum_clearance(points: &[Point2], graph: &MolGraph) -> f64 {
    let mut gap = f64::INFINITY;
    for bond in graph.bonds() {
        for (index, &point) in points.iter().enumerate() {
            if index == bond.start() || index == bond.end() {
                continue;
            }
            let nearest = closest_point_on_segment(point, points[bond.start()], points[bond.end()]);
            gap = gap.min(distance(point, nearest));
        }
    }
    gap
}

fn rotate_component(points: &[Point2], indices: &[usize], pivot: usize, angle: f64) -> Coordinates {
    let origin = points[pivot];
    let (sine, cosine) = angle.sin_cos();
    let mut rotated = points.to_vec();
    for &index in indices {
        let x = points[index].x() - origin.x();
        let y = points[index].y() - origin.y();
        rotated[index] = Point2::new(
            origin.x() + x * cosine - y * sine,
            origin.y() + x * sine + y * cosine,
        )
        .expect("rotation of finite coordinates remains finite");
    }
    Coordinates::new(rotated)
}

pub(super) fn crossing_bond_count(points: &[Point2], graph: &MolGraph) -> usize {
    crossing_pairs(points, graph).count()
}

fn crossing_pairs<'a>(
    points: &'a [Point2],
    graph: &'a MolGraph,
) -> impl Iterator<Item = (&'a ferrum_chemistry::MolBond, &'a ferrum_chemistry::MolBond)> {
    graph
        .bonds()
        .iter()
        .enumerate()
        .flat_map(move |(index, first)| {
            graph.bonds()[..index]
                .iter()
                .filter(move |second| bonds_properly_intersect(points, first, second))
                .map(move |second| (first, second))
        })
}

fn bonds_properly_intersect(
    points: &[Point2],
    first: &ferrum_chemistry::MolBond,
    second: &ferrum_chemistry::MolBond,
) -> bool {
    if [first.start(), first.end()]
        .iter()
        .any(|index| *index == second.start() || *index == second.end())
    {
        return false;
    }
    let (Some(&first_start), Some(&first_end), Some(&second_start), Some(&second_end)) = (
        points.get(first.start()),
        points.get(first.end()),
        points.get(second.start()),
        points.get(second.end()),
    ) else {
        return false;
    };
    let first_second_start = orientation(first_start, first_end, second_start);
    let first_second_end = orientation(first_start, first_end, second_end);
    let second_first_start = orientation(second_start, second_end, first_start);
    let second_first_end = orientation(second_start, second_end, first_end);
    first_second_start * first_second_end < 0.0 && second_first_start * second_first_end < 0.0
}

fn orientation(first: Point2, second: Point2, third: Point2) -> f64 {
    (second.x() - first.x()) * (third.y() - first.y())
        - (second.y() - first.y()) * (third.x() - first.x())
}
