//! Generated molecule placement with shorter covalent bonds to terminal hydrogen.

use ferrum_chemistry::MolGraph;
use ferrum_geometry::drawing_standard::{BOND_LENGTH_PT, COVALENT_H_BOND_FRACTION};
use ferrum_geometry::{
    GeometryError, MoleculePlacementV1, Point2, Vector2, place_molecule_depiction_v1,
};

/// Smallest retained bond length that leaves room for the standard atom labels.
const MINIMUM_RETAINED_BOND_LENGTH_PT: f64 = 18.0;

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

/// Retain the usable non-hydrogen drawing scale, or the standard scale as a fallback.
pub(super) fn retained_drawing_bond_length(graph: &MolGraph, points: &[Point2]) -> f64 {
    let mut lengths = DrawingBondLengths::default();
    for bond in graph.bonds() {
        let (start, end) = (bond.start(), bond.end());
        let (Some(start_point), Some(end_point)) = (points.get(start), points.get(end)) else {
            return BOND_LENGTH_PT;
        };
        lengths.add(
            start_point.distance_to(*end_point),
            is_hydrogen(graph, start) || is_hydrogen(graph, end),
        );
    }
    lengths.retained_length(points.iter().map(|point| (point.x(), point.y())))
}

/// Measure the bond scale of an existing two-dimensional drawing.
#[derive(Default)]
pub(crate) struct DrawingBondLengths {
    heavy_total: f64,
    heavy_count: u32,
    hydrogen_total: f64,
    hydrogen_count: u32,
}

impl DrawingBondLengths {
    pub(crate) fn add(&mut self, length: f64, has_hydrogen: bool) {
        if has_hydrogen {
            self.hydrogen_total += length;
            self.hydrogen_count += 1;
        } else {
            self.heavy_total += length;
            self.heavy_count += 1;
        }
    }

    /// Infer the heavy-bond scale from covalent H bonds when those are the only bonds.
    pub(crate) fn retained_length(&self, positions: impl Iterator<Item = (f64, f64)>) -> f64 {
        let length = if self.heavy_count > 0 {
            self.heavy_total / f64::from(self.heavy_count)
        } else if self.hydrogen_count > 0 {
            self.hydrogen_total / f64::from(self.hydrogen_count) / COVALENT_H_BOND_FRACTION
        } else {
            return BOND_LENGTH_PT;
        };
        if length.is_finite() && length >= MINIMUM_RETAINED_BOND_LENGTH_PT {
            return length;
        }
        let coordinate_scale = positions
            .map(|(x, y)| x.abs().max(y.abs()))
            .fold(MINIMUM_RETAINED_BOND_LENGTH_PT, f64::max);
        // Allow for rounding at both endpoints and in the length calculation.
        // Cap the slack so coarse coordinates cannot make short bonds eligible.
        let roundoff = (8.0 * f64::EPSILON * coordinate_scale).min(1.0e-6);
        if (MINIMUM_RETAINED_BOND_LENGTH_PT - roundoff..MINIMUM_RETAINED_BOND_LENGTH_PT)
            .contains(&length)
        {
            return MINIMUM_RETAINED_BOND_LENGTH_PT;
        }
        BOND_LENGTH_PT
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
