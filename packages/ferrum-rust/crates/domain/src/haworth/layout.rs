//! Deterministic templates for one validated Haworth ring.

use std::collections::BTreeMap;

use ferrum_geometry::Point2;

use crate::haworth::{
    BondDepiction, Face, HaworthDepiction, HaworthError, HaworthLayoutRequest, HaworthPoint,
    RingForm, WedgeEdgeRole,
};

/// Conventional Haworth ring edge length in drawing units.
pub const HAWORTH_BOND: f64 = 32.0;
/// Conventional vertical arm length from a ring carbon to a substituent.
pub const HAWORTH_ARM: f64 = 2.0 * HAWORTH_BOND / 3.0;

/// Return the approved Haworth silhouette in conventional oxygen-first order.
///
/// The order is closure oxygen, C1, C2, C3, C4, then C5 for pyranose.
/// Opposite side vertices share a row and the front and back corners share columns.
/// Values are unit coordinates and callers provide the drawing scale.
#[must_use]
pub const fn ring_template(ring_form: RingForm) -> &'static [[f64; 2]] {
    match ring_form {
        RingForm::Pyranose => &[
            [0.55, -0.75],
            [1.25, 0.0],
            [0.55, 0.75],
            [-0.55, 0.75],
            [-1.25, 0.0],
            [-0.55, -0.75],
        ],
        RingForm::Furanose => &[
            [0.0, -0.65],
            [0.97, -0.26],
            [0.49, 0.58],
            [-0.49, 0.58],
            [-0.97, -0.26],
        ],
    }
}

/// Front-face role of an edge in an oxygen-first cycle. All other edges are at the back.
#[must_use]
pub const fn ring_edge_role(index: usize) -> Option<WedgeEdgeRole> {
    match index {
        1 => Some(WedgeEdgeRole::LeftShoulder),
        2 => Some(WedgeEdgeRole::Center),
        3 => Some(WedgeEdgeRole::RightShoulder),
        _ => None,
    }
}

/// Create a deterministic planar depiction from a validated, explicit cycle.
///
/// # Errors
///
/// Returns an error for a nonfinite or nonpositive scale or when scaling
/// the ring geometry would produce nonfinite coordinates.
pub fn layout_single_ring(
    request: &HaworthLayoutRequest,
) -> Result<HaworthDepiction, HaworthError> {
    if !request.scale.is_finite() || request.scale <= 0.0 {
        return Err(HaworthError::InvalidSpec(
            "scale must be finite and positive",
        ));
    }
    let template = ring_template(request.topology.ring_form());
    let mut coordinates = BTreeMap::new();
    for (vertex, [x, y]) in request.topology.vertices().iter().zip(template) {
        let point = Point2::new(x * request.scale, y * request.scale)
            .map_err(|_| HaworthError::Unplaceable("scaled coordinate is not finite"))?;
        coordinates.insert(
            vertex.atom.clone(),
            HaworthPoint {
                x: point.x(),
                y: point.y(),
            },
        );
    }
    let mut bonds = BTreeMap::new();
    for (index, bond_id) in request.topology.bond_ids().iter().enumerate() {
        let depiction = match ring_edge_role(index) {
            Some(edge_role) => BondDepiction::HaworthFront {
                edge_role,
                face: Face::Front,
            },
            None => BondDepiction::Back { face: Face::Back },
        };
        bonds.insert(bond_id.clone(), depiction);
    }
    let bounds = bounds(&coordinates)?;
    HaworthDepiction::new(request.topology.ring_form(), coordinates, bonds, bounds)
}

fn bounds(
    coordinates: &BTreeMap<ferrum_core::RecordId, HaworthPoint>,
) -> Result<[HaworthPoint; 2], HaworthError> {
    let mut values = coordinates.values();
    let first = values
        .next()
        .copied()
        .ok_or(HaworthError::Unplaceable("ring has no coordinates"))?;
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (first.x, first.y, first.x, first.y);
    for point in values {
        min_x = min_x.min(point.x);
        min_y = min_y.min(point.y);
        max_x = max_x.max(point.x);
        max_y = max_y.max(point.y);
    }
    Ok([
        HaworthPoint { x: min_x, y: min_y },
        HaworthPoint { x: max_x, y: max_y },
    ])
}
