//! Private atom, bond, and style resolution for the closed Ferrum depiction profile.

use super::depiction_profile::{
    AtomLabelModeV1, DepictionIssueCodeV1, DepictionIssueV1, DepictionProfileV1,
};
use crate::atom_bond::bond::NormalBondEndpointClipPolicy;
use crate::atom_bond::{BOND_STROKE_PT, LABEL_SIZE_PT, LANE_SPACING_IN_STROKES, WEDGE_WIDTH_PT};
use crate::render_target::RenderPlanEntryContextV1;
use crate::{
    AtomLabelFacts, AtomLabelFontProfile, AtomMarkRenderFacts, AtomMarkRenderKind,
    AtomNumberLabelFacts, AtomRenderTarget, BondRenderTarget, BondStyle, FontFace, PositiveFinite,
    RenderPaintV3, RenderPoint, RenderTarget, Rgb24, TargetVisibility,
};
use ferrum_core::{BondOrder, BondStyle as DocumentBondStyle, Identifier, RecordId, RecordKind};
use ferrum_document_projection::{
    AtomMarkKindV1, AtomProjectionV1, BondEndpointKindV1, BondProjectionV1,
    DocumentHaworthPositionV1, DocumentObjectIdV1, DocumentProjectionV1,
    DoubleBondCarrierMarkProjectionV1, DoubleBondCarrierMarkV1, MoleculeProjectionV1,
    PresentationFontFaceV1, Rgb24V1 as DocumentRgb24V1, TransparentOrRgb24V1, VisibilityV1,
};
use ferrum_render_contract::MOLECULE_LABEL_RESOURCE_ID;

const BUILTIN_ATOM_NUMBER_FONT_SIZE: f64 = 9.0;
const BUILTIN_ATOM_NUMBER_OFFSET_X: f64 = 8.0;
const BUILTIN_ATOM_NUMBER_OFFSET_Y: f64 = -12.0;

pub(super) fn apply_double_bond_carrier_marks(
    bonds: &mut [(&BondProjectionV1, BondRenderTarget)],
    marks: &[DoubleBondCarrierMarkProjectionV1],
) -> Result<(), DepictionIssueV1> {
    for mark in marks {
        let central_double_bond = bonds
            .iter()
            .find(|(bond, _)| bond.document_object_id() == mark.central_double_bond())
            .map(|(bond, _)| bond_record_id(bond).expect("resolved bond has a source record ID"))
            .ok_or_else(|| {
                issue(
                    DepictionIssueCodeV1::UnsupportedFeature,
                    mark.central_double_bond().as_str(),
                    "E/Z carrier mark central-double provenance has no render target",
                )
            })?;
        let carrier_index = bonds
            .iter()
            .position(|(bond, _)| bond.document_object_id() == mark.carrier_bond())
            .ok_or_else(|| {
                issue(
                    DepictionIssueCodeV1::UnsupportedFeature,
                    mark.carrier_bond().as_str(),
                    "E/Z carrier mark has no retained carrier render target",
                )
            })?;
        let carrier_bond = bonds[carrier_index].0;
        let shared_endpoint_is_start =
            carrier_bond.start().object_id() == Some(mark.carrier_shared_endpoint());
        if !shared_endpoint_is_start
            && carrier_bond.end().object_id() != Some(mark.carrier_shared_endpoint())
        {
            return Err(issue(
                DepictionIssueCodeV1::UnsupportedFeature,
                mark.carrier_bond().as_str(),
                "E/Z carrier mark shared endpoint is absent from its carrier projection",
            ));
        }
        let direction = match mark.mark() {
            DoubleBondCarrierMarkV1::Up => crate::DoubleBondCarrierMarkDirectionV1::Up,
            DoubleBondCarrierMarkV1::Down => crate::DoubleBondCarrierMarkDirectionV1::Down,
        };
        let carrier = &mut bonds[carrier_index].1;
        *carrier = carrier
            .clone()
            .with_double_bond_carrier_mark(direction, shared_endpoint_is_start, central_double_bond)
            .map_err(|error| {
                issue(
                    DepictionIssueCodeV1::UnsupportedFeature,
                    mark.carrier_bond().as_str(),
                    error.to_string(),
                )
            })?;
    }
    Ok(())
}

pub(super) fn resolve_atom(
    atom: &AtomProjectionV1,
    owner_molecule_object_id: &DocumentObjectIdV1,
    molecule: &MoleculeProjectionV1,
    projection: &DocumentProjectionV1,
    profile: &DepictionProfileV1,
) -> Result<(AtomRenderTarget, RecordId), DepictionIssueV1> {
    let context = atom_context(atom, owner_molecule_object_id)?;
    let record_id = context.record_id().clone();
    let mut font = resolved_font(
        projection,
        profile,
        atom.label_font(),
        atom.background_color().or_else(|| {
            projection
                .drawing_standard()
                .and_then(|standard| standard.area_color())
        }),
    )?;
    // The two declared back edges identify the ring oxygen without relying on
    // source order or coloring hydroxyls and glycosidic bridges. Authored paint wins.
    if atom.element() == Some("O")
        && atom.label_font().and_then(|font| font.color()).is_none()
        && projection
            .drawing_standard()
            .and_then(|style| style.line_color())
            .is_none()
        && molecule
            .bonds()
            .iter()
            .filter(|bond| {
                bond.haworth_position() == Some(DocumentHaworthPositionV1::Back)
                    && [bond.start(), bond.end()]
                        .iter()
                        .any(|end| end.object_id() == Some(atom.document_object_id()))
            })
            .count()
            == 2
    {
        font = font.with_paint(paint("8b0000"));
    }
    let label = resolved_atom_label(atom, Some(molecule), projection, profile)?;
    let visibility = resolved_atom_visibility(atom, molecule.bonds(), profile);
    let number_label = match (atom.number(), atom.show_number()) {
        (Some(number), Some(VisibilityV1::Enabled)) => Some(
            AtomNumberLabelFacts::new(
                number,
                RenderPoint::new(BUILTIN_ATOM_NUMBER_OFFSET_X, BUILTIN_ATOM_NUMBER_OFFSET_Y)
                    .expect("built-in atom number offset is finite"),
                AtomLabelFontProfile::new(
                    font.face().clone(),
                    PositiveFinite::new(BUILTIN_ATOM_NUMBER_FONT_SIZE)
                        .expect("built-in atom number size is positive"),
                    RenderPaintV3::atom_number(),
                ),
            )
            .map_err(|error| {
                issue(
                    DepictionIssueCodeV1::UnsupportedFeature,
                    atom.projection_key().as_str(),
                    error.to_string(),
                )
            })?,
        ),
        _ => None,
    };
    let marks = atom
        .marks()
        .iter()
        .map(|mark| {
            let radians = mark.angle_degrees().to_radians();
            AtomMarkRenderFacts::new(
                render_mark_kind(mark.kind()),
                RenderPoint::new(
                    mark.radial_offset() * radians.cos(),
                    mark.radial_offset() * radians.sin(),
                )?,
                mark.angle_degrees(),
                PositiveFinite::new(mark.size().value())?,
                mark.draw_circle(),
                PositiveFinite::new(mark.line_width().value())?,
                font.paint().clone(),
            )
        })
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| {
            issue(
                DepictionIssueCodeV1::UnsupportedFeature,
                atom.projection_key().as_str(),
                error.to_string(),
            )
        })?;
    let target = AtomRenderTarget::new(
        context,
        RenderPoint::new(atom.position().x(), atom.position().y()).map_err(|error| {
            issue(
                DepictionIssueCodeV1::UnsupportedFeature,
                atom.projection_key().as_str(),
                error.to_string(),
            )
        })?,
        label,
        visibility,
    )
    .map(|target| target.with_font_profile(font).with_marks(marks))
    .map_err(|error| {
        issue(
            DepictionIssueCodeV1::UnsupportedFeature,
            atom.projection_key().as_str(),
            error.to_string(),
        )
    })?;
    let target = match number_label {
        Some(number_label) => target.with_number_label(number_label),
        None => target,
    };
    Ok((target, record_id))
}

fn connects(bond: &BondProjectionV1, atom: &AtomProjectionV1) -> bool {
    let id = Some(atom.document_object_id());
    bond.start().object_id() == id || bond.end().object_id() == id
}

fn resolved_atom_visibility(
    atom: &AtomProjectionV1,
    bonds: &[BondProjectionV1],
    profile: &DepictionProfileV1,
) -> TargetVisibility {
    let eligible_skeletal_carbon = atom.element() == Some("C")
        && atom.formal_charge().unwrap_or_default() == 0
        && atom.isotope().is_none()
        && atom.number().is_none()
        && atom.marks().is_empty()
        && atom.label_text().is_none()
        && bonds.iter().any(|bond| connects(bond, atom));
    if eligible_skeletal_carbon
        && (atom.show() == Some(VisibilityV1::Disabled)
            || profile.atom_label_mode() == AtomLabelModeV1::Skeletal)
    {
        TargetVisibility::SkeletalCarbon
    } else if atom.show() == Some(VisibilityV1::Disabled) {
        TargetVisibility::Hidden {
            reason: "author explicitly hid atom".to_owned(),
        }
    } else {
        TargetVisibility::Visible
    }
}

pub(crate) fn resolve_attached_compact_group_anchor_render_facts(
    projection: &DocumentProjectionV1,
    atom: &AtomProjectionV1,
    profile: &DepictionProfileV1,
) -> Result<
    crate::attached_compact_group_pose::AttachedCompactGroupAnchorRenderFacts,
    DepictionIssueV1,
> {
    let font = resolved_font(
        projection,
        profile,
        atom.label_font(),
        atom.background_color().or_else(|| {
            projection
                .drawing_standard()
                .and_then(|standard| standard.area_color())
        }),
    )?;
    let compact_group_font = resolved_font(projection, profile, None, None)?;
    let line_width = resolved_line_width(projection, profile)?;
    let normal_single_clip_policy = resolve_normal_single_clip_policy(
        line_width,
        compact_group_font.size(),
        atom.projection_key().as_str(),
    )?;
    Ok(
        crate::attached_compact_group_pose::AttachedCompactGroupAnchorRenderFacts::new(
            RenderPoint::new(atom.position().x(), atom.position().y()).map_err(|error| {
                issue(
                    DepictionIssueCodeV1::UnsupportedFeature,
                    atom.projection_key().as_str(),
                    error.to_string(),
                )
            })?,
            resolved_atom_label(atom, None, projection, profile)?,
            font,
            compact_group_font,
            normal_single_clip_policy,
        ),
    )
}

pub(super) fn resolve_normal_single_clip_policy(
    line_width: PositiveFinite,
    font_size: PositiveFinite,
    target_key: &str,
) -> Result<NormalBondEndpointClipPolicy, DepictionIssueV1> {
    NormalBondEndpointClipPolicy::from_depiction(line_width, font_size).map_err(|error| {
        issue(
            DepictionIssueCodeV1::UnsupportedFeature,
            target_key,
            format!("normal-single clipping policy is not representable: {error:?}"),
        )
    })
}

fn resolved_atom_label(
    atom: &AtomProjectionV1,
    molecule: Option<&MoleculeProjectionV1>,
    projection: &DocumentProjectionV1,
    profile: &DepictionProfileV1,
) -> Result<AtomLabelFacts, DepictionIssueV1> {
    if atom.label_text().is_some() {
        return Err(issue(
            DepictionIssueCodeV1::UnsupportedRichLabel,
            atom.projection_key().as_str(),
            "V1 supports structured element, hydrogen, and charge labels only",
        ));
    }
    let element = atom.element().ok_or_else(|| {
        issue(
            DepictionIssueCodeV1::UnsupportedFeature,
            atom.projection_key().as_str(),
            "atom element is absent",
        )
    })?;
    let charge = atom
        .formal_charge()
        .unwrap_or_default()
        .try_into()
        .map_err(|_| {
            issue(
                DepictionIssueCodeV1::UnsupportedFeature,
                atom.projection_key().as_str(),
                "formal charge is outside V1 label range",
            )
        })?;
    let count = if effective_hydrogens(atom.hydrogens(), projection) {
        atom.explicit_hydrogens().unwrap_or_default()
    } else if let Some(molecule) = molecule {
        let inferred = skeletal_terminal_hydrogens(atom, molecule.bonds(), profile);
        // Coincident atoms need to remain editable. Additional inferred text
        // at a shared anchor cannot be placed without a collision.
        if inferred > 0
            && atom.explicit_hydrogens().is_none()
            && molecule.atoms().iter().any(|other| {
                other.document_object_id() != atom.document_object_id()
                    && other.position().x() == atom.position().x()
                    && other.position().y() == atom.position().y()
            })
        {
            0
        } else {
            inferred
        }
    } else {
        // A provisional attachment anchor has no final connectivity yet.
        0
    };
    let hydrogens = count.try_into().map_err(|_| {
        issue(
            DepictionIssueCodeV1::UnrenderableExplicitHydrogenCount,
            atom.projection_key().as_str(),
            "explicit hydrogen count is outside V1 label range",
        )
    })?;
    AtomLabelFacts::new(element, atom.isotope(), charge, hydrogens).map_err(|error| {
        issue(
            DepictionIssueCodeV1::UnsupportedFeature,
            atom.projection_key().as_str(),
            error.to_string(),
        )
    })
}

/// Return the compact hydrogen count shown on an eligible skeletal atom.
///
/// The molecule graph remains the authority for this compact label. An isolated
/// C, N, or O shows its authored positive count or the ordinary neutral count.
/// A terminal, neutral, unisotopic oxygen with exactly one single-bond attachment
/// is an OH group unless its source explicitly records zero hydrogens. The same
/// graph facts make a terminal neutral nitrogen H2N when no hydrogen count is
/// authored. Every authored hydrogen-display setting still takes priority.
fn skeletal_terminal_hydrogens(
    atom: &AtomProjectionV1,
    bonds: &[BondProjectionV1],
    profile: &DepictionProfileV1,
) -> u16 {
    if profile.atom_label_mode() != AtomLabelModeV1::Skeletal
        || atom.show() == Some(VisibilityV1::Disabled)
        || atom.hydrogens() == Some(VisibilityV1::Disabled)
        || atom.explicit_hydrogens() == Some(0)
        || atom.label_text().is_some()
    {
        return 0;
    }
    let mut attachments = bonds.iter().filter(|bond| connects(bond, atom));
    let first = attachments.next();
    if first.is_none()
        && let Some(count) = atom.explicit_hydrogens()
    {
        return count;
    }
    if atom.formal_charge().unwrap_or_default() != 0 || atom.isotope().is_some() {
        return 0;
    }
    match first {
        None if atom.marks().is_empty() => match atom.element() {
            Some("C") => 4,
            Some("N") => 3,
            Some("O") => 2,
            _ => 0,
        },
        Some(bond) if bond.order() == Some(BondOrder::Single) && attachments.next().is_none() => {
            match atom.element() {
                Some("O") => 1,
                Some("N") => atom.explicit_hydrogens().unwrap_or(2),
                _ => 0,
            }
        }
        _ => 0,
    }
}

fn render_mark_kind(kind: AtomMarkKindV1) -> AtomMarkRenderKind {
    match kind {
        AtomMarkKindV1::Plus => AtomMarkRenderKind::Plus,
        AtomMarkKindV1::Minus => AtomMarkRenderKind::Minus,
        AtomMarkKindV1::Radical => AtomMarkRenderKind::Radical,
        AtomMarkKindV1::Biradical => AtomMarkRenderKind::Biradical,
        AtomMarkKindV1::Electronpair => AtomMarkRenderKind::Electronpair,
        AtomMarkKindV1::DottedElectronpair => AtomMarkRenderKind::DottedElectronpair,
        AtomMarkKindV1::PzOrbital => AtomMarkRenderKind::PzOrbital,
    }
}

pub(super) fn resolve_bond(
    bond: &BondProjectionV1,
    owner_molecule_object_id: &DocumentObjectIdV1,
    endpoints: &std::collections::HashMap<DocumentObjectIdV1, RecordId>,
    projection: &DocumentProjectionV1,
    profile: &DepictionProfileV1,
) -> Result<BondRenderTarget, DepictionIssueV1> {
    let context = bond_context(bond, owner_molecule_object_id)?;
    let first = endpoint_record(bond.start(), endpoints, bond.projection_key().as_str())?;
    let second = endpoint_record(bond.end(), endpoints, bond.projection_key().as_str())?;
    if let Some(value) = bond.bond_width().filter(|value| value.value() < 0.0) {
        // A negative CDML bond_width selects an uncentered double-bond lane side.
        // This profile cannot lower that direction yet.  Keep the authoritative
        // signed fact in the projection and make the durable bond target a plan
        // issue rather than erasing it during positive-scalar resolution.
        return BondRenderTarget::new(
            context,
            first,
            second,
            BondStyle::Unsupported {
                detail: format!(
                    "unsupported signed bond lane placement: bond_width={} requires an uncentered direction-aware double-bond renderer",
                    value.value(),
                ),
            },
            TargetVisibility::Visible,
        )
        .map_err(|error| {
            issue(
                DepictionIssueCodeV1::UnsupportedFeature,
                bond.projection_key().as_str(),
                error.to_string(),
            )
        });
    }
    let width = resolved_bond_width(bond, projection, profile)?;
    let lane_spacing = resolved_bond_lane_spacing(bond, projection, profile)?;
    let paint = resolved_bond_paint(bond, projection, profile)?;
    let wedge_width = resolved_bond_wedge_width(bond, projection, profile)?;
    let style = render_bond_style(bond);
    BondRenderTarget::new(context, first, second, style, TargetVisibility::Visible)
        .map(|target| {
            target
                .with_appearance(width, lane_spacing, wedge_width, paint)
                .with_double_bond_centering(bond.center())
        })
        .map_err(|error| {
            issue(
                DepictionIssueCodeV1::UnsupportedFeature,
                bond.projection_key().as_str(),
                error.to_string(),
            )
        })
}

fn render_bond_style(bond: &BondProjectionV1) -> BondStyle {
    match (bond.order(), bond.style(), bond.haworth_position()) {
        (Some(BondOrder::Single), Some(DocumentBondStyle::Normal), _) => BondStyle::NormalSingle,
        (Some(BondOrder::Double), Some(DocumentBondStyle::Normal), _) => BondStyle::Double,
        (Some(BondOrder::Triple), Some(DocumentBondStyle::Normal), _) => BondStyle::Triple,
        (
            Some(BondOrder::Single),
            Some(DocumentBondStyle::Wedge),
            Some(DocumentHaworthPositionV1::Front),
        ) => BondStyle::HaworthFrontWedge,
        (Some(BondOrder::Single), Some(DocumentBondStyle::Wedge), _) => BondStyle::SolidWedge,
        (Some(BondOrder::Single), Some(DocumentBondStyle::Hashed), _) => BondStyle::HashedWedge,
        (Some(BondOrder::Single), Some(DocumentBondStyle::Bold), _) => BondStyle::Bold,
        (Some(BondOrder::Single), Some(DocumentBondStyle::Dashed), _) => BondStyle::Dashed,
        (Some(BondOrder::Single), Some(DocumentBondStyle::Wavy), _) => BondStyle::Wavy,
        (
            Some(BondOrder::Single),
            Some(DocumentBondStyle::HaworthFront),
            Some(DocumentHaworthPositionV1::Front),
        ) => BondStyle::HaworthFrontStroke,
        (order, style, position) => BondStyle::Unsupported {
            detail: format!(
                "unsupported CDML bond type {:?}: order={order:?}, style={style:?}, haworth_position={position:?}",
                bond.source_type(),
            ),
        },
    }
}

fn effective_hydrogens(local: Option<VisibilityV1>, projection: &DocumentProjectionV1) -> bool {
    local.or_else(|| {
        projection
            .drawing_standard()
            .and_then(|standard| standard.show_hydrogens())
    }) == Some(VisibilityV1::Enabled)
}

fn atom_context(
    atom: &AtomProjectionV1,
    owner_molecule_object_id: &DocumentObjectIdV1,
) -> Result<RenderPlanEntryContextV1, DepictionIssueV1> {
    record_context(
        atom.document_object_id(),
        owner_molecule_object_id,
        atom.source_id(),
        atom.source_order(),
        RecordKind::Atom,
        atom.projection_key().as_str(),
    )
}

fn bond_context(
    bond: &BondProjectionV1,
    owner_molecule_object_id: &DocumentObjectIdV1,
) -> Result<RenderPlanEntryContextV1, DepictionIssueV1> {
    record_context(
        bond.document_object_id(),
        owner_molecule_object_id,
        bond.source_id(),
        bond.source_order(),
        RecordKind::Bond,
        bond.projection_key().as_str(),
    )
}

fn record_context(
    durable: &ferrum_document_projection::DocumentObjectIdV1,
    owner_molecule_object_id: &DocumentObjectIdV1,
    source_id: Option<&str>,
    source_order: u32,
    kind: RecordKind,
    local: &str,
) -> Result<RenderPlanEntryContextV1, DepictionIssueV1> {
    let source_id = source_id.ok_or_else(|| {
        issue(
            DepictionIssueCodeV1::NonDurableTarget,
            local,
            "durable rendering target has no source identifier",
        )
    })?;
    let identifier = Identifier::new(source_id).map_err(|error| {
        issue(
            DepictionIssueCodeV1::NonDurableTarget,
            local,
            error.to_string(),
        )
    })?;
    let record_id = RecordId::new(kind, identifier).map_err(|error| {
        issue(
            DepictionIssueCodeV1::NonDurableTarget,
            local,
            error.to_string(),
        )
    })?;
    Ok(RenderPlanEntryContextV1::new(
        RenderTarget::document_object(durable.clone()),
        record_id,
        source_order,
        Some(owner_molecule_object_id.clone()),
    ))
}

fn endpoint_record(
    endpoint: &ferrum_document_projection::BondEndpointV1,
    endpoints: &std::collections::HashMap<DocumentObjectIdV1, RecordId>,
    local: &str,
) -> Result<RecordId, DepictionIssueV1> {
    let kind = match endpoint.kind() {
        BondEndpointKindV1::Atom => RecordKind::Atom,
        BondEndpointKindV1::Group => RecordKind::Group,
        _ => {
            return Err(issue(
                DepictionIssueCodeV1::UnsupportedFeature,
                local,
                "bond endpoint is not a renderable atom or compact group",
            ));
        }
    };
    let object_id = endpoint.object_id().ok_or_else(|| {
        issue(
            DepictionIssueCodeV1::UnsupportedFeature,
            local,
            "bond endpoint has no durable document identity",
        )
    })?;
    endpoints
        .get(object_id)
        .filter(|record_id| record_id.kind() == kind)
        .cloned()
        .ok_or_else(|| {
            issue(
                DepictionIssueCodeV1::UnsupportedFeature,
                local,
                "bond endpoint has no renderable durable atom or compact group",
            )
        })
}

fn bond_record_id(bond: &BondProjectionV1) -> Result<RecordId, DepictionIssueV1> {
    record_id(
        bond.source_id(),
        RecordKind::Bond,
        bond.document_object_id().as_str(),
    )
}

fn record_id(
    source_id: Option<&str>,
    kind: RecordKind,
    target: &str,
) -> Result<RecordId, DepictionIssueV1> {
    let source_id = source_id.ok_or_else(|| {
        issue(
            DepictionIssueCodeV1::NonDurableTarget,
            target,
            "durable rendering target has no source identifier",
        )
    })?;
    let identifier = Identifier::new(source_id).map_err(|error| {
        issue(
            DepictionIssueCodeV1::NonDurableTarget,
            target,
            error.to_string(),
        )
    })?;
    RecordId::new(kind, identifier).map_err(|error| {
        issue(
            DepictionIssueCodeV1::NonDurableTarget,
            target,
            error.to_string(),
        )
    })
}

pub(super) fn resolved_font(
    projection: &DocumentProjectionV1,
    profile: &DepictionProfileV1,
    local: Option<&ferrum_document_projection::FontFactsV1>,
    label_mask: Option<&TransparentOrRgb24V1>,
) -> Result<AtomLabelFontProfile, DepictionIssueV1> {
    let family = local.and_then(|font| font.family()).or_else(|| {
        projection
            .drawing_standard()
            .and_then(|standard| standard.font_family())
    });
    if family.is_some_and(|value| PresentationFontFaceV1::from_cdml_family(value).is_none()) {
        return Err(issue(
            DepictionIssueCodeV1::UnsupportedAuthoredFontFamily,
            "document",
            format!("V1 has only the verified {MOLECULE_LABEL_RESOURCE_ID} resource"),
        ));
    }
    let size = local
        .and_then(|font| font.size())
        .or_else(|| {
            projection
                .drawing_standard()
                .and_then(|standard| standard.font_size())
        })
        .map(|value| value.value())
        .unwrap_or(LABEL_SIZE_PT);
    let paint = local
        .and_then(|font| font.color())
        .or_else(|| {
            projection
                .drawing_standard()
                .and_then(|standard| standard.line_color())
        })
        .map(rgb_paint)
        .unwrap_or_else(RenderPaintV3::document_foreground);
    let mut font = AtomLabelFontProfile::new(FontFace::molecule_label(), positive(size)?, paint);
    if let Some(TransparentOrRgb24V1::Rgb24(mask)) = label_mask {
        font = font.with_label_mask(rgb_paint(mask));
    }
    let _ = profile;
    Ok(font)
}

pub(super) fn resolved_line_width(
    projection: &DocumentProjectionV1,
    _profile: &DepictionProfileV1,
) -> Result<PositiveFinite, DepictionIssueV1> {
    positive(
        projection
            .drawing_standard()
            .and_then(|standard| standard.line_width())
            .map_or(BOND_STROKE_PT, |value| value.value()),
    )
}
pub(super) fn resolved_line_paint(
    projection: &DocumentProjectionV1,
    _profile: &DepictionProfileV1,
) -> Result<RenderPaintV3, DepictionIssueV1> {
    Ok(projection
        .drawing_standard()
        .and_then(|standard| standard.line_color())
        .map(rgb_paint)
        .unwrap_or_else(RenderPaintV3::document_foreground))
}
fn resolved_bond_width(
    bond: &BondProjectionV1,
    projection: &DocumentProjectionV1,
    profile: &DepictionProfileV1,
) -> Result<PositiveFinite, DepictionIssueV1> {
    bond.line_width()
        .map(|value| positive(value.value()))
        .unwrap_or_else(|| resolved_line_width(projection, profile))
}
pub(super) fn resolved_default_bond_lane_spacing(
    projection: &DocumentProjectionV1,
    profile: &DepictionProfileV1,
) -> Result<PositiveFinite, DepictionIssueV1> {
    if let Some(value) = projection
        .drawing_standard()
        .and_then(|standard| standard.bond_width())
    {
        return positive(value.value());
    }
    let line_width = resolved_line_width(projection, profile)?;
    positive(line_width.get() * LANE_SPACING_IN_STROKES)
}
fn resolved_bond_lane_spacing(
    bond: &BondProjectionV1,
    projection: &DocumentProjectionV1,
    profile: &DepictionProfileV1,
) -> Result<PositiveFinite, DepictionIssueV1> {
    bond.bond_width()
        .map(|value| positive(value.value()))
        .unwrap_or_else(|| resolved_default_bond_lane_spacing(projection, profile))
}
fn resolved_bond_wedge_width(
    bond: &BondProjectionV1,
    projection: &DocumentProjectionV1,
    _profile: &DepictionProfileV1,
) -> Result<PositiveFinite, DepictionIssueV1> {
    positive(
        bond.wedge_width()
            .map(|value| value.value())
            .or_else(|| {
                projection
                    .drawing_standard()
                    .and_then(|standard| standard.wedge_width())
                    .map(|value| value.value())
            })
            .unwrap_or(WEDGE_WIDTH_PT),
    )
}
fn resolved_bond_paint(
    bond: &BondProjectionV1,
    projection: &DocumentProjectionV1,
    profile: &DepictionProfileV1,
) -> Result<RenderPaintV3, DepictionIssueV1> {
    Ok(bond
        .color()
        .map(rgb_paint)
        .unwrap_or(resolved_line_paint(projection, profile)?))
}
pub(super) fn positive(value: f64) -> Result<PositiveFinite, DepictionIssueV1> {
    PositiveFinite::new(value).map_err(|error| {
        issue(
            DepictionIssueCodeV1::InvalidPresentationFact,
            "document",
            error.to_string(),
        )
    })
}
fn rgb_paint(value: &DocumentRgb24V1) -> RenderPaintV3 {
    paint(&value.as_str()[1..])
}
fn paint(value: &str) -> RenderPaintV3 {
    RenderPaintV3::authored_rgb24(Rgb24::new(value).expect("validated profile RGB"))
}

pub(super) fn issue(
    code: DepictionIssueCodeV1,
    target: impl Into<String>,
    detail: impl Into<String>,
) -> DepictionIssueV1 {
    DepictionIssueV1::new(code, target, detail)
}

#[cfg(test)]
#[path = "depiction_profile_resolution/tests.rs"]
mod tests;
