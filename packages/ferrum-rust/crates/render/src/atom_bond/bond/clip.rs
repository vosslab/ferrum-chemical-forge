//! Resolve the distance from a bond endpoint to its glyph or group boundary.

use ferrum_geometry::Vector2;

use crate::RenderIssueKind;
use crate::glyph_metrics::GlyphBounds;

use super::ink::BondInkFootprint;
use super::{BondInkClearance, EndpointClipGeometry, RenderEndpointGeometry};

pub(super) fn endpoint_distance(
    endpoint: &RenderEndpointGeometry,
    direction: Vector2,
    local_offset: Vector2,
    clearance: BondInkClearance,
    footprint: BondInkFootprint,
) -> Result<f64, RenderIssueKind> {
    match &endpoint.clipping {
        EndpointClipGeometry::AtomLabelInk {
            core_outline_support,
            label_mask_ink_bounds,
            ..
        } => {
            // Only the structural core owns axial attachment. The complete
            // emitted bond is checked against endpoint decorations after style
            // lowering, so collision can produce a typed refusal rather than
            // an artificially detached terminal.
            let core_distance = core_outline_support.directional_extent(direction)
                - local_offset.dot(direction)
                + footprint.axial_clip_reserve(clearance.gap().get())?;
            let mut distance = validate_clip_distance(core_distance)?;
            if let Some(mask) = label_mask_ink_bounds {
                let mask_distance = clip_glyph_distance(*mask, direction, local_offset)?
                    + footprint.axial_clip_reserve(clearance.gap().get())?;
                distance = distance.max(validate_clip_distance(mask_distance)?);
            }
            Ok(distance)
        }
        EndpointClipGeometry::FixedConnectionPoint {
            label_ink_exclusion,
        } => {
            let origin = ferrum_geometry::Point2::new(
                endpoint.position.x() + local_offset.x(),
                endpoint.position.y() + local_offset.y(),
            )
            .map_err(|error| RenderIssueKind::UnrenderableTarget {
                reason: format!("compact-group endpoint offset is not representable: {error}"),
            })?;
            if label_ink_exclusion.ray_enters_interior(origin, direction) {
                return Err(RenderIssueKind::UnrenderableTarget {
                    reason: "compact-group exterior bond approaches through label ink".to_owned(),
                });
            }
            Ok(0.0)
        }
        EndpointClipGeometry::BareAtomPoint => Ok(0.0),
    }
}

pub(super) fn glyph_bounds_directional_extent(bounds: GlyphBounds, direction: Vector2) -> f64 {
    let x = if direction.x() >= 0.0 {
        bounds.max_x()
    } else {
        bounds.min_x()
    };
    let y = if direction.y() >= 0.0 {
        bounds.max_y()
    } else {
        bounds.min_y()
    };
    x * direction.x() + y * direction.y()
}

pub(super) fn validate_clip_distance(distance: f64) -> Result<f64, RenderIssueKind> {
    if distance.is_finite() && distance >= 0.0 {
        Ok(distance)
    } else {
        Err(RenderIssueKind::UnrenderableTarget {
            reason: "bond endpoint clip distance is not representable".to_owned(),
        })
    }
}

fn clip_glyph_distance(
    bounds: GlyphBounds,
    direction: Vector2,
    origin: Vector2,
) -> Result<f64, RenderIssueKind> {
    let x = ray_slab(bounds.min_x(), bounds.max_x(), origin.x(), direction.x());
    let y = ray_slab(bounds.min_y(), bounds.max_y(), origin.y(), direction.y());
    let near = x.0.max(y.0);
    let far = x.1.min(y.1);
    if far < near || far < 0.0 {
        return Ok(0.0);
    }
    let distance = far.max(0.0);
    if !distance.is_finite() {
        return Err(RenderIssueKind::UnrenderableTarget {
            reason: "glyph clipping distance is not finite".to_owned(),
        });
    }
    Ok(distance)
}

fn ray_slab(minimum: f64, maximum: f64, origin: f64, direction: f64) -> (f64, f64) {
    if direction == 0.0 {
        return if origin < minimum || origin > maximum {
            (f64::INFINITY, f64::NEG_INFINITY)
        } else {
            (f64::NEG_INFINITY, f64::INFINITY)
        };
    }
    let first = (minimum - origin) / direction;
    let second = (maximum - origin) / direction;
    (first.min(second), first.max(second))
}
