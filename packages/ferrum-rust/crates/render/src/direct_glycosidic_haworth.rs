//! Private-profile rendering for one checked direct glycosidic Haworth pair.

use std::collections::BTreeSet;

use ferrum_core::RecordId;
use ferrum_domain::haworth::{
    DirectGlycosidicHaworthBondStyleV1, DirectGlycosidicHaworthDepictionSpecV1,
    DirectGlycosidicHaworthPositionV1, HaworthPoint,
};

use crate::haworth_front_bond::{
    extended_haworth_wedge_base, padded_haworth_q, rounded_haworth_wedge,
};
use crate::{
    PositiveFinite, RenderError, RenderPaintV3, RenderPoint, RenderProvenance, ScenePathCommandV3,
};

const MAX_TARGETS: usize = 14;

/// Exact input for the closed direct-glycosidic renderer profile.
#[derive(Clone, Debug, PartialEq)]
pub struct DirectGlycosidicHaworthRenderRequestV1 {
    provenance: RenderProvenance,
    spec: DirectGlycosidicHaworthDepictionSpecV1,
    paint: RenderPaintV3,
    line_width: PositiveFinite,
    wedge_width: PositiveFinite,
}

impl DirectGlycosidicHaworthRenderRequestV1 {
    /// Construct a direct profile request with no caller-selected paint order.
    #[must_use]
    pub fn new(
        provenance: RenderProvenance,
        spec: DirectGlycosidicHaworthDepictionSpecV1,
        paint: RenderPaintV3,
        line_width: PositiveFinite,
        wedge_width: PositiveFinite,
    ) -> Self {
        Self {
            provenance,
            spec,
            paint,
            line_width,
            wedge_width,
        }
    }

    /// Return the immutable source observation identity.
    #[must_use]
    pub(crate) const fn provenance(&self) -> RenderProvenance {
        self.provenance
    }
    /// Return the accepted direct depiction facts.
    #[must_use]
    #[cfg(test)]
    pub(crate) const fn spec(&self) -> &DirectGlycosidicHaworthDepictionSpecV1 {
        &self.spec
    }
    /// Return the exact paint.
    #[must_use]
    pub(crate) const fn paint(&self) -> &RenderPaintV3 {
        &self.paint
    }
    /// Return ordinary bond width.
    #[must_use]
    pub(crate) const fn line_width(&self) -> PositiveFinite {
        self.line_width
    }
    /// Return front-face width.
    #[must_use]
    pub(crate) const fn wedge_width(&self) -> PositiveFinite {
        self.wedge_width
    }
}

/// Closed direct-profile operation; this is deliberately not a wire DTO.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum DirectGlycosidicHaworthDrawOpV1 {
    /// An ordinary ring or bridge stroke with rounded caps.
    OrdinaryLine {
        bond: RecordId,
        source_order: u32,
        endpoints: [RenderPoint; 2],
        width: PositiveFinite,
    },
    /// One padded, round-capped q1 front stroke.
    HaworthFrontStroke {
        bond: RecordId,
        source_order: u32,
        endpoints: [RenderPoint; 2],
        width: PositiveFinite,
    },
    /// One directional, rounded, filled w1 wedge.
    RoundedFrontWedge {
        bond: RecordId,
        source_order: u32,
        tip: RenderPoint,
        base: RenderPoint,
        width: PositiveFinite,
        commands: Vec<DirectGlycosidicHaworthPathCommandV1>,
    },
}

/// One private-profile path command retained for the private draw stream.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum DirectGlycosidicHaworthPathCommandV1 {
    /// Move without painting.
    MoveTo(RenderPoint),
    /// Straight side or base segment.
    LineTo(RenderPoint),
    /// Cubic approximation of a source rounded corner arc.
    CubicTo {
        control_1: RenderPoint,
        control_2: RenderPoint,
        end: RenderPoint,
    },
    /// Close the filled wedge boundary.
    Close,
}

/// Owned, non-serializable result with renderer-owned operation order.
#[derive(Clone, Debug, PartialEq)]
pub struct DirectGlycosidicHaworthRenderPlanV1 {
    provenance: RenderProvenance,
    paint: RenderPaintV3,
    operations: Vec<DirectGlycosidicHaworthDrawOpV1>,
}

impl DirectGlycosidicHaworthRenderPlanV1 {
    /// Return the exact plan paint.
    #[must_use]
    pub(crate) const fn paint(&self) -> &RenderPaintV3 {
        &self.paint
    }
    /// Return operations in the closed direct-profile paint order.
    #[must_use]
    pub(crate) fn operations(&self) -> &[DirectGlycosidicHaworthDrawOpV1] {
        &self.operations
    }
}

/// Lower an accepted direct depiction receipt into the bounded private profile.
pub fn lower_direct_glycosidic_haworth_v1(
    request: &DirectGlycosidicHaworthRenderRequestV1,
) -> Result<DirectGlycosidicHaworthRenderPlanV1, RenderError> {
    let mut operations = Vec::new();
    operations
        .try_reserve(MAX_TARGETS)
        .map_err(|_| RenderError::ResourceExhausted)?;
    let mut seen = BTreeSet::new();
    for ring in request.spec.rings() {
        for bond in ring.bonds_in_canonical_cycle_order() {
            let fact = request.spec.ring_bonds().get(bond).ok_or_else(missing)?;
            if fact.style() == DirectGlycosidicHaworthBondStyleV1::N1
                && fact.haworth_position() == DirectGlycosidicHaworthPositionV1::Back
            {
                push_ordinary(
                    &mut operations,
                    &mut seen,
                    fact.bond(),
                    fact.source_order(),
                    fact.endpoints(),
                    request,
                )?;
            }
        }
    }
    // Bridge identity has a fixed ring-zero/ring-one role in the topology receipt.
    for ring in request.spec.rings() {
        let bridge = request
            .spec
            .bridge_bonds()
            .values()
            .find(|bridge| {
                ring.bonds_in_canonical_cycle_order().iter().any(|bond| {
                    request
                        .spec
                        .ring_bonds()
                        .get(bond)
                        .is_some_and(|fact| fact.endpoints().contains(&bridge.endpoints()[0]))
                })
            })
            .ok_or_else(missing)?;
        push_ordinary(
            &mut operations,
            &mut seen,
            bridge.bond(),
            bridge.source_order(),
            bridge.endpoints(),
            request,
        )?;
    }
    for ring in request.spec.rings() {
        for bond in ring.bonds_in_canonical_cycle_order() {
            let fact = request.spec.ring_bonds().get(bond).ok_or_else(missing)?;
            if fact.style() == DirectGlycosidicHaworthBondStyleV1::Q1
                && fact.haworth_position() == DirectGlycosidicHaworthPositionV1::Front
            {
                let geometry = endpoints(request, fact.endpoints())?;
                let source_order = source_order(fact.source_order())?;
                let endpoints = padded_direct_q(geometry, request.wedge_width())?;
                push_unique(&mut seen, fact.bond())?;
                operations.push(DirectGlycosidicHaworthDrawOpV1::HaworthFrontStroke {
                    bond: fact.bond().clone(),
                    source_order,
                    endpoints,
                    width: request.wedge_width(),
                });
            }
        }
    }
    for ring in request.spec.rings() {
        for bond in ring.bonds_in_canonical_cycle_order() {
            let fact = request.spec.ring_bonds().get(bond).ok_or_else(missing)?;
            if fact.style() == DirectGlycosidicHaworthBondStyleV1::W1
                && fact.haworth_position() == DirectGlycosidicHaworthPositionV1::Front
            {
                let [tip, base] = endpoints(request, fact.endpoints())?;
                let source_order = source_order(fact.source_order())?;
                let base = extended_direct_base(tip, base, request.wedge_width())?;
                let commands =
                    rounded_direct_wedge(tip, base, request.line_width(), request.wedge_width())?;
                push_unique(&mut seen, fact.bond())?;
                operations.push(DirectGlycosidicHaworthDrawOpV1::RoundedFrontWedge {
                    bond: fact.bond().clone(),
                    source_order,
                    tip,
                    base,
                    width: request.wedge_width(),
                    commands,
                });
            }
        }
    }
    let expected: BTreeSet<_> = request
        .spec
        .ring_bonds()
        .keys()
        .chain(request.spec.bridge_bonds().keys())
        .cloned()
        .collect();
    if seen != expected || operations.len() != expected.len() || operations.len() > MAX_TARGETS {
        return Err(RenderError::InvalidRequest(
            "direct profile facts do not partition selected bonds".to_owned(),
        ));
    }
    Ok(DirectGlycosidicHaworthRenderPlanV1 {
        provenance: request.provenance(),
        paint: request.paint().clone(),
        operations,
    })
}

fn missing() -> RenderError {
    RenderError::InvalidRequest("direct depiction receipt is incomplete".to_owned())
}
fn push_unique(seen: &mut BTreeSet<RecordId>, bond: &RecordId) -> Result<(), RenderError> {
    if seen.insert(bond.clone()) {
        Ok(())
    } else {
        Err(RenderError::InvalidRequest(
            "direct profile repeats a selected bond".to_owned(),
        ))
    }
}
fn source_order(value: usize) -> Result<u32, RenderError> {
    u32::try_from(value).map_err(|_| {
        RenderError::InvalidRequest("direct profile source order exceeds u32".to_owned())
    })
}
fn point(value: HaworthPoint) -> Result<RenderPoint, RenderError> {
    RenderPoint::new(value.x, value.y)
}
fn endpoints(
    request: &DirectGlycosidicHaworthRenderRequestV1,
    ids: &[RecordId; 2],
) -> Result<[RenderPoint; 2], RenderError> {
    Ok([
        point(
            *request
                .spec
                .coordinates()
                .get(&ids[0])
                .ok_or_else(missing)?,
        )?,
        point(
            *request
                .spec
                .coordinates()
                .get(&ids[1])
                .ok_or_else(missing)?,
        )?,
    ])
}
fn push_ordinary(
    operations: &mut Vec<DirectGlycosidicHaworthDrawOpV1>,
    seen: &mut BTreeSet<RecordId>,
    bond: &RecordId,
    order: usize,
    ids: &[RecordId; 2],
    request: &DirectGlycosidicHaworthRenderRequestV1,
) -> Result<(), RenderError> {
    push_unique(seen, bond)?;
    operations.push(DirectGlycosidicHaworthDrawOpV1::OrdinaryLine {
        bond: bond.clone(),
        source_order: source_order(order)?,
        endpoints: endpoints(request, ids)?,
        width: request.line_width(),
    });
    Ok(())
}
pub(crate) fn padded_direct_q(
    points: [RenderPoint; 2],
    width: PositiveFinite,
) -> Result<[RenderPoint; 2], RenderError> {
    padded_haworth_q(points, width)
}

pub(crate) fn extended_direct_base(
    tip: RenderPoint,
    base: RenderPoint,
    width: PositiveFinite,
) -> Result<RenderPoint, RenderError> {
    extended_haworth_wedge_base(tip, base, width)
}

pub(crate) fn rounded_direct_wedge(
    tip: RenderPoint,
    base: RenderPoint,
    narrow: PositiveFinite,
    wide: PositiveFinite,
) -> Result<Vec<DirectGlycosidicHaworthPathCommandV1>, RenderError> {
    Ok(rounded_haworth_wedge(tip, base, narrow, wide)?
        .into_iter()
        .map(|command| match command {
            ScenePathCommandV3::MoveTo(point) => {
                DirectGlycosidicHaworthPathCommandV1::MoveTo(point)
            }
            ScenePathCommandV3::LineTo(point) => {
                DirectGlycosidicHaworthPathCommandV1::LineTo(point)
            }
            ScenePathCommandV3::CubicTo {
                control_1,
                control_2,
                end,
            } => DirectGlycosidicHaworthPathCommandV1::CubicTo {
                control_1,
                control_2,
                end,
            },
            ScenePathCommandV3::Close => DirectGlycosidicHaworthPathCommandV1::Close,
        })
        .collect())
}
