//! Generated molecule placement with shorter covalent bonds to terminal hydrogen.

use ferrum_chemistry::MolGraph;
use ferrum_geometry::drawing_standard::COVALENT_H_BOND_FRACTION;
use ferrum_geometry::{
    GeometryError, MoleculePlacementV1, Point2, Vector2, place_molecule_depiction_v1,
};

/// Place a generated drawing at the requested centroid and non-hydrogen bond scale.
pub(super) fn place_molecule_with_terminal_hydrogens(
    graph: &MolGraph,
    source_points: &[Point2],
    placement: MoleculePlacementV1,
) -> Result<Vec<Point2>, GeometryError> {
    let hydrogen_length = placement.bond_length() * COVALENT_H_BOND_FRACTION;
    let mut heavy_edges = Vec::new();
    let mut hydrogen_edges = Vec::new();
    let mut degree = vec![0; graph.atoms().len()];
    for bond in graph.bonds() {
        let (start, end) = (bond.start(), bond.end());
        degree[start] += 1;
        degree[end] += 1;
        if is_hydrogen(graph, start) || is_hydrogen(graph, end) {
            hydrogen_edges.push((start, end));
        } else {
            heavy_edges.push((start, end));
        }
    }
    let mut placed = if heavy_edges.is_empty() && !hydrogen_edges.is_empty() {
        let hydrogen_placement = MoleculePlacementV1::new(hydrogen_length, placement.anchor())?;
        place_molecule_depiction_v1(source_points, &hydrogen_edges, hydrogen_placement)?
    } else {
        place_molecule_depiction_v1(source_points, &heavy_edges, placement)?
    };
    let mut total_shift_x = 0.0;
    let mut total_shift_y = 0.0;
    for (start, end) in hydrogen_edges {
        let start_point = bond_point(&placed, start)?;
        let end_point = bond_point(&placed, end)?;
        let direction = end_point - start_point;
        let length = direction.length();
        if !length.is_finite() {
            return Err(GeometryError::UnrepresentableGeometry);
        }
        if length == 0.0 {
            return Err(GeometryError::ZeroLengthBond);
        }
        let move_start = is_hydrogen(graph, start) && degree[start] == 1;
        let move_end = is_hydrogen(graph, end) && degree[end] == 1;
        let movement = hydrogen_length - length;
        // When both ends are terminal hydrogens, share the adjustment evenly.
        let movement = if move_start && move_end {
            movement / 2.0
        } else {
            movement
        };
        let direction = direction.normalized()?;
        if move_start {
            placed[start] = start_point.offset(direction, -movement)?;
            total_shift_x += placed[start].x() - start_point.x();
            total_shift_y += placed[start].y() - start_point.y();
        }
        if move_end {
            placed[end] = end_point.offset(direction, movement)?;
            total_shift_x += placed[end].x() - end_point.x();
            total_shift_y += placed[end].y() - end_point.y();
        }
    }
    // A global translation restores the requested centroid without changing bond bearings.
    if total_shift_x != 0.0 || total_shift_y != 0.0 {
        let count = placed.len() as f64;
        let centroid_shift = Vector2::new(total_shift_x / count, total_shift_y / count)?;
        for point in &mut placed {
            *point = point.offset(centroid_shift, -1.0)?;
        }
    }
    Ok(placed)
}

/// Measure the non-hydrogen drawing scale, inferring it from H bonds only when necessary.
pub(super) fn mean_drawing_bond_length(graph: &MolGraph, points: &[Point2]) -> Option<f64> {
    let mut heavy_total = 0.0;
    let mut heavy_count = 0;
    let mut hydrogen_total = 0.0;
    let mut hydrogen_count = 0;
    for bond in graph.bonds() {
        let (start, end) = (bond.start(), bond.end());
        let length = points.get(start)?.distance_to(*points.get(end)?);
        if is_hydrogen(graph, start) || is_hydrogen(graph, end) {
            hydrogen_total += length;
            hydrogen_count += 1;
        } else {
            heavy_total += length;
            heavy_count += 1;
        }
    }
    if heavy_count > 0 {
        Some(heavy_total / f64::from(heavy_count))
    } else if hydrogen_count > 0 {
        Some((hydrogen_total / f64::from(hydrogen_count)) / COVALENT_H_BOND_FRACTION)
    } else {
        None
    }
}

fn is_hydrogen(graph: &MolGraph, index: usize) -> bool {
    graph.atoms()[index].atomic_number().get() == 1
}

fn bond_point(points: &[Point2], index: usize) -> Result<Point2, GeometryError> {
    points
        .get(index)
        .copied()
        .ok_or(GeometryError::BondIndexOutOfBounds {
            index,
            len: points.len(),
        })
}
