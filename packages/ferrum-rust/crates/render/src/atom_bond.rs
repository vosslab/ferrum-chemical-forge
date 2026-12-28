//! Atom-label and closed bond render-plan generation.
//!
//! This facade owns request-wide ordering and endpoint registration. Focused
//! children lower atom-local depiction and clipped bond geometry independently.

mod anneal;
mod atom;
pub(crate) mod bond;
mod crossing;
mod final_ink_collision;
pub(crate) mod placement;

use std::collections::{HashMap, HashSet};

use ferrum_core::RecordKind;
use ferrum_geometry::{Point2, Vector2};

use crate::glyph_metrics::AtomLabelAttachmentCorridor;
use crate::glyph_outline_support::GlyphOutlineSupport;
use crate::render_target::RenderPlanEntryContextV1;
use crate::{
    CompactGroupBondEndpointV1, MoleculeRenderPlanV4, PositiveFinite, RenderBatchV4, RenderError,
    RenderIssue, RenderIssueKind, RenderPaintV3, RenderPoint, RenderProvenance,
    VerifiedMoleculeLabelGlyphMetrics,
};

pub(crate) use atom::AtomLabelRunRole;
pub use atom::{
    AtomLabelFacts, AtomLabelFontProfile, AtomMarkRenderFacts, AtomMarkRenderKind,
    AtomNumberLabelFacts, AtomRenderTarget,
};
pub use bond::BondRenderTarget;

// Native drawings and scaled reaction frames use the same proportions.
pub(crate) const DEFAULT_ATOM_FONT_SIZE: f64 = 12.0;
pub(crate) const DEFAULT_BOND_STROKE: f64 = 1.0;
pub(crate) const DEFAULT_WEDGE_WIDTH: f64 = 5.0;
// BKChem/OASA uses a 6 px lane separation with a 1.5 px stroke.
pub(crate) const LANE_SPACING_IN_STROKES: f64 = 4.0;

use bond::{NormalBondEndpointClipPolicy, build_bond_batch};
use placement::{AtomChoices, HydrogenLayout};

/// Explicit gap between final bond ink and visible atom-label ink.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BondInkClearance {
    gap: PositiveFinite,
}

impl BondInkClearance {
    /// Construct the exact resolved gap with no renderer fallback.
    #[must_use]
    pub const fn new(gap: PositiveFinite) -> Self {
        Self { gap }
    }

    /// Return the resolved positive gap.
    #[must_use]
    pub const fn gap(self) -> PositiveFinite {
        self.gap
    }

    // Reserve the same space around scripts during placement and final ink checks.
    fn decoration_gap(self) -> Result<PositiveFinite, RenderError> {
        PositiveFinite::new(self.gap.get() * 0.5)
    }
}

/// Deliberate visibility supplied by the authoritative source projection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TargetVisibility {
    /// The target is part of this visible render projection.
    Visible,
    /// The target must remain absent with an explanatory non-fatal diagnostic.
    Hidden {
        /// Source explanation copied into the excluded target diagnostic when supplied.
        reason: String,
    },
    /// A plain carbon is an unlabeled skeletal vertex that still owns bonds.
    ///
    /// The vertex has no glyph ink, so its incident strokes meet at the
    /// authored atom point. This is deliberately distinct from `Hidden`,
    /// which remains a source exclusion with a diagnostic.
    SkeletalCarbon,
}

impl TargetVisibility {
    pub(super) fn issue(&self, noun: &str) -> Option<RenderIssueKind> {
        match self {
            Self::Visible => None,
            Self::Hidden { reason } if !reason.trim().is_empty() => {
                Some(RenderIssueKind::UnsupportedFeature {
                    feature: format!("invisible {noun}: {reason}"),
                })
            }
            Self::Hidden { .. } => Some(RenderIssueKind::UnsupportedFeature {
                feature: format!("invisible {noun}"),
            }),
            Self::SkeletalCarbon => None,
        }
    }
}
/// Bond style carried by the source projection.
pub struct AtomBondRenderRequest {
    provenance: RenderProvenance,
    atoms: Vec<AtomRenderTarget>,
    bonds: Vec<BondRenderTarget>,
    font: AtomLabelFontProfile,
    line_width: PositiveFinite,
    bond_lane_spacing: PositiveFinite,
    normal_single_clip_policy: NormalBondEndpointClipPolicy,
    line_paint: RenderPaintV3,
    compact_group_endpoints: Vec<CompactGroupBondEndpointV1>,
}

impl AtomBondRenderRequest {
    /// Construct a request whose target identities and source orders are unique.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new_with_normal_single_clip_policy(
        provenance: RenderProvenance,
        atoms: Vec<AtomRenderTarget>,
        bonds: Vec<BondRenderTarget>,
        font: AtomLabelFontProfile,
        line_width: PositiveFinite,
        bond_lane_spacing: PositiveFinite,
        normal_single_clip_policy: NormalBondEndpointClipPolicy,
        line_paint: RenderPaintV3,
    ) -> Result<Self, RenderError> {
        let mut identifiers = HashSet::new();
        let mut source_orders = HashSet::new();
        for target in atoms
            .iter()
            .map(AtomRenderTarget::context)
            .chain(bonds.iter().map(BondRenderTarget::context))
        {
            if !identifiers.insert(target.record_id().clone()) {
                return Err(RenderError::InvalidRequest(
                    "atom-bond request has duplicate targets".to_owned(),
                ));
            }
            if !source_orders.insert(target.paint_order()) {
                return Err(RenderError::InvalidRequest(
                    "atom-bond request has duplicate source order".to_owned(),
                ));
            }
        }
        Ok(Self {
            provenance,
            atoms,
            bonds,
            font,
            line_width,
            bond_lane_spacing,
            normal_single_clip_policy,
            line_paint,
            compact_group_endpoints: Vec::new(),
        })
    }

    #[cfg(test)]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        provenance: RenderProvenance,
        atoms: Vec<AtomRenderTarget>,
        bonds: Vec<BondRenderTarget>,
        font: AtomLabelFontProfile,
        line_width: PositiveFinite,
        bond_lane_spacing: PositiveFinite,
        bond_ink_clearance: BondInkClearance,
        line_paint: RenderPaintV3,
    ) -> Result<Self, RenderError> {
        let normal_single_clip_policy =
            NormalBondEndpointClipPolicy::from_test_facts(line_width, bond_ink_clearance)
                .map_err(|issue| RenderError::InvalidRequest(format!("{issue:?}")))?;
        Self::new_with_normal_single_clip_policy(
            provenance,
            atoms,
            bonds,
            font,
            line_width,
            bond_lane_spacing,
            normal_single_clip_policy,
            line_paint,
        )
    }

    /// Attach typed compact-group attachment geometry for supported exterior bonds.
    pub fn with_compact_group_endpoints(
        mut self,
        compact_group_endpoints: Vec<CompactGroupBondEndpointV1>,
    ) -> Result<Self, RenderError> {
        let mut identifiers = self
            .atoms
            .iter()
            .map(AtomRenderTarget::context)
            .chain(self.bonds.iter().map(BondRenderTarget::context))
            .map(|context| context.record_id().clone())
            .collect::<HashSet<_>>();
        let mut source_orders = self
            .atoms
            .iter()
            .map(AtomRenderTarget::context)
            .chain(self.bonds.iter().map(BondRenderTarget::context))
            .map(RenderPlanEntryContextV1::paint_order)
            .collect::<HashSet<_>>();
        for endpoint in &compact_group_endpoints {
            if !identifiers.insert(endpoint.context().record_id().clone()) {
                return Err(RenderError::InvalidRequest(
                    "atom-bond request has duplicate compact-group endpoint target".to_owned(),
                ));
            }
            if !source_orders.insert(endpoint.context().paint_order()) {
                return Err(RenderError::InvalidRequest(
                    "atom-bond request has duplicate compact-group endpoint source order"
                        .to_owned(),
                ));
            }
        }
        self.compact_group_endpoints = compact_group_endpoints;
        Ok(self)
    }
}

/// Build the total ordered batch-or-issue partition for this render slice.
pub(crate) fn build_atom_bond_plan(
    request: &AtomBondRenderRequest,
    metrics: &VerifiedMoleculeLabelGlyphMetrics,
) -> Result<MoleculeRenderPlanV4, RenderError> {
    prepare_atom_bond_plan(request, metrics)?.finish(None)
}

/// Atom labels and clipped bonds share the same immutable core geometry.
/// Keep alternatives only until the joint placement is known.
pub(crate) struct PreparedMolecule<'a> {
    request: &'a AtomBondRenderRequest,
    metrics: &'a VerifiedMoleculeLabelGlyphMetrics,
    atoms: Vec<AtomChoices<'a>>,
    // Reactions shorten the clipped strokes before final ink placement.
    pub(crate) bonds: Vec<(&'a BondRenderTarget, RenderBatchV4)>,
    issues: Vec<RenderIssue>,
}

pub(crate) fn prepare_atom_bond_plan<'a>(
    request: &'a AtomBondRenderRequest,
    metrics: &'a VerifiedMoleculeLabelGlyphMetrics,
) -> Result<PreparedMolecule<'a>, RenderError> {
    let mut atoms = Vec::new();
    let mut bonds = Vec::new();
    let mut issues = Vec::new();
    let mut endpoints = HashMap::new();
    for atom in &request.atoms {
        if matches!(atom.visibility, TargetVisibility::SkeletalCarbon) {
            endpoints.insert(
                atom.context.record_id().clone(),
                RenderEndpointGeometry {
                    kind: RecordKind::Atom,
                    position: render_point_to_geometry(atom.position)?,
                    clipping: EndpointClipGeometry::BareAtomPoint,
                },
            );
            continue;
        }
        let outcome = match atom.visibility.issue("atom target") {
            Some(kind) => Err(kind),
            None => AtomChoices::build(atom, request, metrics)?,
        };
        match outcome {
            Ok((choices, endpoint)) => {
                endpoints.insert(atom.context.record_id().clone(), endpoint);
                atoms.push(choices);
            }
            Err(kind) => issues.push(RenderIssue::from_context(atom.context.clone(), kind)?),
        }
    }

    for endpoint in &request.compact_group_endpoints {
        endpoints.insert(
            endpoint.context().record_id().clone(),
            RenderEndpointGeometry {
                kind: RecordKind::Group,
                position: render_point_to_geometry(endpoint.connection_point())?,
                clipping: EndpointClipGeometry::FixedConnectionPoint {
                    label_ink_exclusion: endpoint.label_ink_exclusion(),
                },
            },
        );
    }

    let alkenes = bond::alkene::offset_lanes(&request.bonds, &endpoints, request.bond_lane_spacing);
    for bond in &request.bonds {
        let context = bond.context.clone();
        let outcome = if let Some(kind) = bond.visibility.issue("bond target") {
            Err(kind)
        } else if let Some(style) = bond.style.unsupported_name() {
            Err(RenderIssueKind::UnsupportedFeature {
                feature: style.to_owned(),
            })
        } else {
            let appearance = bond.resolved_appearance(
                request.line_width,
                request.bond_lane_spacing,
                request.bond_lane_spacing,
                &request.line_paint,
            );
            build_bond_batch(
                bond,
                &endpoints,
                &alkenes,
                appearance,
                request.normal_single_clip_policy,
            )
        };
        match outcome {
            Ok(batch) => bonds.push((bond, batch)),
            Err(kind) => issues.push(RenderIssue::from_context(context, kind)?),
        }
    }
    Ok(PreparedMolecule {
        request,
        metrics,
        atoms,
        bonds,
        issues,
    })
}

impl PreparedMolecule<'_> {
    pub(crate) fn first_issue(&self) -> Option<&RenderIssue> {
        self.issues.first()
    }

    pub(crate) fn finish(
        mut self,
        canvas: Option<(u32, u32)>,
    ) -> Result<MoleculeRenderPlanV4, RenderError> {
        let mut layout = HydrogenLayout::default();
        layout.observe(&self, canvas)?;
        let selection = layout.solve();
        crossing::separate_crossings(&mut self.bonds)?;
        let mut batches = Vec::new();
        let mut issues = self.issues;
        let labels = self
            .atoms
            .into_iter()
            .map(|atom| match &selection {
                Some(sides) => atom.select(sides),
                None => atom.diagnostic_label(),
            })
            .collect::<Vec<_>>();

        // Repeat final-ink admission on the selected batches, including
        // fixed and pinned atoms that did not participate in the search.
        for (bond, batch) in self.bonds {
            let mut conflict = None;
            for label in &labels {
                if let Some(reason) = label.bond_conflict(bond, &batch)? {
                    conflict = Some(reason);
                    break;
                }
            }
            if let Some(reason) = conflict {
                issues.push(RenderIssue::from_context(
                    bond.context.clone(),
                    RenderIssueKind::UnrenderableTarget {
                        reason: reason.to_owned(),
                    },
                )?);
            } else {
                batches.push(batch);
            }
        }
        // An impossible drawing still needs its target-specific rejection
        // (e.g. coincident endpoints or a bond crossing a third atom).
        // Never admit a successful plan using diagnostic candidates.
        if selection.is_none()
            && !issues
                .iter()
                .any(|issue| matches!(issue.kind(), RenderIssueKind::UnrenderableTarget { .. }))
        {
            return Err(RenderError::InvalidRequest(
                "no collision-free hydrogen label placement for this molecule".to_owned(),
            ));
        }
        batches.extend(labels.into_iter().map(|label| label.batch));
        batches.sort_by_key(RenderBatchV4::paint_order);
        issues.sort_by_key(RenderIssue::paint_order);
        MoleculeRenderPlanV4::new(self.request.provenance, batches, issues)
    }
}

fn visible_atom_attachment_corridors(
    atom: &AtomRenderTarget,
    request: &AtomBondRenderRequest,
) -> Result<Vec<AtomLabelAttachmentCorridor>, RenderError> {
    let atom_id = atom.context.record_id();
    let mut corridors = Vec::new();
    for bond in &request.bonds {
        if !matches!(&bond.visibility, TargetVisibility::Visible) {
            continue;
        }
        if bond.style.unsupported_name().is_some() {
            continue;
        }
        let (other_id, endpoint_is_first) = if bond.first_endpoint() == atom_id {
            (bond.second_endpoint(), true)
        } else if bond.second_endpoint() == atom_id {
            (bond.first_endpoint(), false)
        } else {
            continue;
        };
        let Some(neighbor) = request
            .atoms
            .iter()
            .find(|candidate| candidate.context.record_id() == other_id)
        else {
            continue;
        };
        let delta_x = neighbor.position.x() - atom.position.x();
        let delta_y = neighbor.position.y() - atom.position.y();
        if !delta_x.is_finite() || !delta_y.is_finite() {
            // The bond owner emits the target-scoped nonrepresentable issue.
            // No finite attachment corridor exists for label placement.
            continue;
        }
        let vector = Vector2::new(delta_x, delta_y).map_err(|error| {
            RenderError::InvalidRequest(format!(
                "atom-label attachment direction is invalid: {error}"
            ))
        })?;
        let length = vector.length();
        if length == 0.0 {
            // Coincident endpoints are rejected by the bond owner. They do not
            // define a direction that can constrain otherwise valid label ink.
            continue;
        }
        let direction =
            Vector2::new(vector.x() / length, vector.y() / length).map_err(|error| {
                RenderError::InvalidRequest(format!(
                    "atom-label attachment direction is invalid: {error}"
                ))
            })?;
        let appearance = bond.resolved_appearance(
            request.line_width,
            request.bond_lane_spacing,
            request.bond_lane_spacing,
            &request.line_paint,
        );
        corridors.push(bond.attachment_corridor(
            direction,
            endpoint_is_first,
            &appearance,
            request.normal_single_clip_policy,
        )?);
    }
    Ok(corridors)
}
struct RenderEndpointGeometry {
    kind: RecordKind,
    position: Point2,
    clipping: EndpointClipGeometry,
}

#[derive(Clone, Debug)]
enum EndpointClipGeometry {
    /// Exact visible ink of the structural element run at an atom endpoint.
    ///
    /// The exact core outline owns attachment. Painted mask and decoration
    /// rectangles remain exclusions rather than substitute attachment targets.
    AtomLabelInk {
        entity: bool,
        core_outline_support: GlyphOutlineSupport,
        label_mask_ink_bounds: Option<crate::glyph_metrics::GlyphBounds>,
    },
    FixedConnectionPoint {
        label_ink_exclusion: crate::compact_group::CompactGroupLabelInkEnvelope,
    },
    /// An unlabeled skeletal-carbon vertex at the authored atom point.
    BareAtomPoint,
}

fn render_point_to_geometry(point: RenderPoint) -> Result<Point2, RenderError> {
    Point2::new(point.x(), point.y()).map_err(|error| {
        RenderError::InvalidRequest(format!("render point is invalid geometry: {error}"))
    })
}

fn geometry_to_render_point(point: Point2) -> Result<RenderPoint, RenderIssueKind> {
    RenderPoint::new(point.x(), point.y()).map_err(|error| RenderIssueKind::UnrenderableTarget {
        reason: format!("derived bond point is not finite: {error}"),
    })
}
