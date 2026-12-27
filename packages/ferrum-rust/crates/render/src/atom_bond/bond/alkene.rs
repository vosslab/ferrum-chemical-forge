//! Skeletal alkenes with one substituent at each unlabeled carbon (IUPAC GR-1.10).

use std::collections::HashMap;

use ferrum_core::RecordId;
use ferrum_geometry::Vector2;

use super::{
    BondRenderTarget, BondStyle, EndpointClipGeometry, PositiveFinite, RenderEndpointGeometry,
    TargetVisibility,
};

/// The first stroke follows the backbone. The second ends on the angle
/// bisector at a same-side substituent and stays full-length opposite it.
pub(in crate::atom_bond) struct OffsetLane {
    pub(super) offset: f64,
    pub(super) clips: (f64, f64),
}

/// Collect the eligible central bonds before painting their neighboring
/// carriers. This keeps the result independent of document paint order.
pub(in crate::atom_bond) fn offset_lanes<'a>(
    bonds: &'a [BondRenderTarget],
    endpoints: &HashMap<RecordId, RenderEndpointGeometry>,
    spacing: PositiveFinite,
) -> HashMap<&'a RecordId, OffsetLane> {
    let mut lanes = HashMap::new();
    // Keep ordinary labeled drawings and carbonyls out of the adjacency pass.
    let bare = |id| {
        endpoints
            .get(id)
            .is_some_and(|atom| matches!(atom.clipping, EndpointClipGeometry::BareAtomPoint))
    };
    let candidates = bonds.iter().filter(|bond| {
        bond.style == BondStyle::Double
            && bond.center != Some(true)
            && bond.visibility == TargetVisibility::Visible
            && bare(&bond.first_endpoint)
            && bare(&bond.second_endpoint)
    });
    let mut incident = HashMap::<_, Vec<_>>::new();
    for bond in candidates.clone() {
        incident.entry(&bond.first_endpoint).or_default();
        incident.entry(&bond.second_endpoint).or_default();
    }
    if incident.is_empty() {
        return lanes;
    }
    for bond in bonds {
        for id in [&bond.first_endpoint, &bond.second_endpoint] {
            if let Some(neighbors) = incident.get_mut(id) {
                neighbors.push(bond);
            }
        }
    }
    let substituent = |id: &RecordId| {
        let atom = endpoints.get(id)?;
        let [a, b] = incident.get(id)?.as_slice() else {
            return None;
        };
        let neighbor = if a.style == BondStyle::Double { b } else { a };
        if neighbor.style != BondStyle::NormalSingle
            || neighbor.visibility != TargetVisibility::Visible
        {
            return None;
        }
        let other = if neighbor.first_endpoint == *id {
            &neighbor.second_endpoint
        } else {
            &neighbor.first_endpoint
        };
        let direction = (endpoints.get(other)?.position - atom.position)
            .normalized()
            .ok()?;
        Some((atom.position, direction))
    };
    for bond in candidates {
        let (Some((start, a)), Some((end, b))) = (
            substituent(&bond.first_endpoint),
            substituent(&bond.second_endpoint),
        ) else {
            continue;
        };
        let distance = bond
            .appearance
            .as_ref()
            .map_or(spacing, |style| style.lane_spacing);
        if let Some(lane) = offset_lane(end - start, a, b, distance.get()) {
            lanes.insert(bond.context.record_id(), lane);
        }
    }
    lanes
}

fn offset_lane(axis: Vector2, first: Vector2, second: Vector2, spacing: f64) -> Option<OffsetLane> {
    let direction = axis.normalized().ok()?;
    let normal = direction.perpendicular_left();
    let a = normal.dot(first);
    let b = normal.dot(second);
    // A collinear substituent does not specify a side. Retain centered
    // lanes and explicit carrier annotations in that case.
    if a.abs() <= f64::EPSILON || b.abs() <= f64::EPSILON {
        return None;
    }
    // For trans bonds either side is valid. Use the leftmost (then upper)
    // substituent so that reversing the bond record leaves the ink unchanged.
    let side = if (axis.x(), axis.y()) > (0.0, 0.0) {
        a
    } else {
        b
    }
    .signum();
    // cot(theta/2) is sin(theta)/(1 - cos(theta)). Each incident angle
    // uses the axis pointing inward from its own carbon.
    let inset = |cross: f64, cosine: f64| {
        if cross * side > 0.0 {
            spacing * cross.abs() / (1.0 - cosine)
        } else {
            0.0
        }
    };
    let clips = (
        inset(a, direction.dot(first)),
        inset(b, -direction.dot(second)),
    );
    (clips.0 + clips.1 < axis.length()).then_some(OffsetLane {
        offset: spacing * side,
        clips,
    })
}
