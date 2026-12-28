//! Final bond-ink footprints and parallel-terminal optical clearance.

use ferrum_geometry::Vector2;

use crate::bond_style::BondStyle;
use crate::{PositiveFinite, RenderIssueKind};

use super::super::{BondInkClearance, EndpointClipGeometry, RenderEndpointGeometry};

impl super::NormalBondEndpointClipPolicy {
    /// The ordered outer lanes and their round caps form one visual terminal.
    /// Use its full width in label placement and again in final clipping.
    pub(super) fn lane_clearance(
        self,
        offsets: &[f64],
        stroke: PositiveFinite,
    ) -> Result<BondInkClearance, RenderIssueKind> {
        let [first, .., last] = offsets else {
            return Ok(self.clearance);
        };
        let base = self.clearance.gap().get();
        let width = last - first + stroke.get();
        let gap = (width * 0.25).clamp(1.05 * base, 1.10 * base);
        PositiveFinite::new(gap.max(self.parallel_floor))
            .map(BondInkClearance::new)
            .map_err(|error| RenderIssueKind::UnrenderableTarget {
                reason: error.to_string(),
            })
    }

    /// An oblique approach can project a distant corner far past the ink
    /// immediately facing the line. Credit only space proven clear across
    /// the entire cap, retaining a minimum axial outline exclusion.
    pub(super) fn single_terminal_clearance(
        self,
        endpoint: &RenderEndpointGeometry,
        direction: Vector2,
        offset: Vector2,
    ) -> Result<BondInkClearance, RenderIssueKind> {
        let EndpointClipGeometry::AtomLabelInk {
            entity,
            core_outline_support: outline,
            ..
        } = &endpoint.clipping
        else {
            return Ok(self.clearance);
        };
        let gap = self.clearance.gap().get();
        let axial = outline.directional_extent(direction) - offset.dot(direction) + gap;
        let x = offset.x() + direction.x() * axial;
        let y = offset.y() + direction.y() * axial;
        let distance = if *entity {
            outline.label_distance_lower_bound(x, y)
        } else {
            outline.distance_lower_bound(x, y)
        };
        let excess = distance - self.footprint.terminal_half_width() - gap;
        if excess <= 0.0 {
            return Ok(self.clearance);
        }
        // At most the smaller projected half-extent can come from a corner.
        // This keeps face-on spacing intact even at the open side of a C.
        let bounds =
            outline
                .axis_aligned_bounds()
                .map_err(|error| RenderIssueKind::UnrenderableTarget {
                    reason: error.to_string(),
                })?;
        let corner = (direction.x() * bounds.max_x())
            .abs()
            .min((direction.y() * bounds.max_y()).abs());
        let floor = gap * (Self::MINIMUM_PROJECTION_EM / Self::LABEL_GAP_EM);
        // The sloping leg of an initial A recedes even on a horizontal
        // approach. Give abbreviations the proven clearance up to the floor.
        let credit = if *entity { excess } else { excess.min(corner) };
        let adjusted = (gap - credit).max(floor);
        PositiveFinite::new(adjusted)
            .map(BondInkClearance::new)
            .map_err(|error| RenderIssueKind::UnrenderableTarget {
                reason: error.to_string(),
            })
    }
}

/// Final ink reaching one clipped bond endpoint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct BondInkFootprint {
    /// Radius of final ink at the endpoint along every direction (for example,
    /// a round line cap).
    endpoint_radius: f64,
    /// Half-width normal to the carrier axis at the endpoint.
    transverse_half_width: f64,
    /// Extra final ink extending beyond the clipped endpoint along the carrier axis.
    axial_overhang: f64,
    /// Final ink beginning inward from the clipped carrier endpoint.
    axial_retreat: f64,
}

impl BondInkFootprint {
    pub(super) fn axial_clip_reserve(self, clearance: f64) -> Result<f64, RenderIssueKind> {
        const ENDPOINT_WIDTH_GAP_FACTOR: f64 = 0.25;
        let endpoint_width = 2.0 * self.endpoint_radius.max(self.transverse_half_width);
        let optical_clearance = clearance.max(endpoint_width * ENDPOINT_WIDTH_GAP_FACTOR);
        let reserve =
            optical_clearance + self.endpoint_radius + self.axial_overhang - self.axial_retreat;
        super::clip::validate_clip_distance(reserve)
    }

    pub(super) fn terminal_half_width(self) -> f64 {
        self.endpoint_radius.max(self.transverse_half_width)
    }
}

/// Directional endpoint envelopes for one final bond footprint.
#[derive(Clone, Copy)]
pub(super) struct EndpointBondInkFootprints {
    pub(super) first: BondInkFootprint,
    pub(super) second: BondInkFootprint,
}

impl EndpointBondInkFootprints {
    pub(super) const fn symmetric(footprint: BondInkFootprint) -> Self {
        Self {
            first: footprint,
            second: footprint,
        }
    }
}

pub(super) fn final_ink_footprints(
    style: &BondStyle,
    stroke_width: PositiveFinite,
    wedge_width: PositiveFinite,
) -> Result<EndpointBondInkFootprints, RenderIssueKind> {
    let symmetric = final_ink_footprint(style, stroke_width, wedge_width)?;
    match style {
        // Directed wedge lowering emits a narrow tip at source endpoint one
        // and its full width only at endpoint two. Reserving the base radius
        // at both ends detached the tip from its intended atom character.
        BondStyle::SolidWedge | BondStyle::HashedWedge | BondStyle::HaworthFrontWedge => {
            Ok(EndpointBondInkFootprints {
                first: BondInkFootprint {
                    endpoint_radius: 0.0,
                    transverse_half_width: 0.0,
                    axial_overhang: 0.0,
                    axial_retreat: if matches!(style, BondStyle::HashedWedge) {
                        stroke_width.get() / 2.0
                    } else {
                        0.0
                    },
                },
                second: symmetric,
            })
        }
        _ => Ok(EndpointBondInkFootprints::symmetric(symmetric)),
    }
}

pub(super) fn final_ink_footprint(
    style: &BondStyle,
    stroke_width: PositiveFinite,
    wedge_width: PositiveFinite,
) -> Result<BondInkFootprint, RenderIssueKind> {
    let endpoint_radius = match style {
        // A wavy bond starts and ends on its carrier axis. Its endpoint clip
        // needs only the round-cap radius there; the later lateral amplitude
        // belongs to complete-plan collision admission, not label clearance.
        BondStyle::NormalSingle
        | BondStyle::Double
        | BondStyle::Triple
        | BondStyle::Dashed
        | BondStyle::Wavy => stroke_width.get() / 2.0,
        BondStyle::Bold => stroke_width.get(),
        BondStyle::HaworthFrontStroke => wedge_width.get() / 2.0,
        _ => 0.0,
    };
    let transverse_half_width = match style {
        BondStyle::SolidWedge | BondStyle::HashedWedge | BondStyle::HaworthFrontWedge => {
            wedge_width.get() / 2.0
        }
        _ if endpoint_radius > 0.0 => 0.0,
        _ => stroke_width.get() / 2.0,
    };
    let axial_overhang = match style {
        // Each terminal hashed-wedge stroke is perpendicular to the carrier,
        // so its butt-capped stroke extends half a line width along the axis.
        BondStyle::HashedWedge => stroke_width.get() / 2.0,
        // q1 shifts its centerline by 0.35w minus its round-cap radius.
        // The cap therefore reaches exactly 0.35w beyond the clipped axis.
        BondStyle::HaworthFrontStroke => 0.0,
        // The filled Haworth-front wedge extends its base exactly 0.25w past
        // the already-clipped carrier endpoint.
        BondStyle::HaworthFrontWedge => wedge_width.get() * 0.25,
        _ => 0.0,
    };
    if endpoint_radius.is_finite()
        && endpoint_radius >= 0.0
        && transverse_half_width.is_finite()
        && transverse_half_width >= 0.0
        && axial_overhang.is_finite()
        && axial_overhang >= 0.0
    {
        Ok(BondInkFootprint {
            endpoint_radius,
            transverse_half_width,
            axial_overhang,
            axial_retreat: match style {
                BondStyle::HaworthFrontStroke => wedge_width.get() * (0.5 - 0.35),
                _ => 0.0,
            },
        })
    } else {
        Err(RenderIssueKind::UnrenderableTarget {
            reason: "final bond ink footprint is not representable".to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::NormalBondEndpointClipPolicy;
    use super::*;
    use crate::glyph_metrics::GlyphMetrics;
    use crate::{
        AtomLabelFacts, AtomLabelFontProfile, FerrumFontEnvironment, FontFace, RenderPaintV3,
        Rgb24, VerifiedMoleculeLabelGlyphMetrics,
    };

    #[test]
    fn single_gap_preserves_faces_and_accounts_for_remote_corners_at_any_scale() {
        let environment = FerrumFontEnvironment::load().expect("bundled font");
        let metrics = VerifiedMoleculeLabelGlyphMetrics::new(&environment).expect("label metrics");
        for scale in [0.5, 1.0, 2.0] {
            let size = PositiveFinite::new(12.0 * scale).expect("font size");
            let stroke = PositiveFinite::new(scale).expect("stroke width");
            let font = AtomLabelFontProfile::new(
                FontFace::molecule_label(),
                size,
                RenderPaintV3::authored_rgb24(Rgb24::new("000000").expect("paint")),
            );
            let policy =
                NormalBondEndpointClipPolicy::from_depiction(stroke, size).expect("policy");
            let clearance = |element, x, y| {
                let facts = AtomLabelFacts::new(element, None, 0, 0).expect("atom facts");
                let layout = metrics.layout_atom_label(&facts, &font).expect("layout");
                let endpoint = RenderEndpointGeometry {
                    kind: ferrum_core::RecordKind::Atom,
                    position: ferrum_geometry::Point2::new(310.0, 170.0).expect("position"),
                    clipping: EndpointClipGeometry::AtomLabelInk {
                        entity: false,
                        core_outline_support: layout.core_outline_support().clone(),
                        label_mask_ink_bounds: None,
                    },
                };
                let dir = Vector2::new(x, y)
                    .expect("approach")
                    .normalized()
                    .expect("unit");
                policy
                    .single_terminal_clearance(
                        &endpoint,
                        dir,
                        Vector2::new(0.0, 0.0).expect("axis"),
                    )
                    .expect("clearance")
                    .gap()
                    .get()
                    / scale
            };
            for element in ["H", "C"] {
                assert!((clearance(element, 1.0, 0.0) - 1.2).abs() < 1e-12);
            }
            for gap in [clearance("I", -37.0, -19.0), clearance("P", 58.0, 102.0)] {
                assert!((0.75..1.2).contains(&gap), "oblique clearance {gap}");
            }
        }
    }

    #[test]
    fn wide_endpoint_uses_a_quarter_width_optical_gap_floor() {
        let wide = BondInkFootprint {
            endpoint_radius: 2.0,
            transverse_half_width: 0.0,
            axial_overhang: 1.4,
            axial_retreat: 0.0,
        };
        let ordinary = BondInkFootprint {
            endpoint_radius: 0.0,
            transverse_half_width: 0.4,
            axial_overhang: 0.0,
            axial_retreat: 0.0,
        };
        assert_eq!(wide.axial_clip_reserve(0.75), Ok(4.4));
        assert_eq!(ordinary.axial_clip_reserve(0.75), Ok(0.75));
    }
}
