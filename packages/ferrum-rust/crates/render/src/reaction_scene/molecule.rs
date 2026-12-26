//! Native atom-label and bond lowering for transient reaction targets.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;

use ferrum_core::{Identifier, RecordId, RecordKind};

use crate::atom_bond::bond::NormalBondEndpointClipPolicy;
use crate::atom_bond::build_atom_bond_plan;
use crate::render_target::RenderPlanEntryContextV1;
use crate::{
    AtomBondRenderRequest, AtomLabelFacts, AtomLabelFontProfile, AtomRenderTarget,
    BondRenderTarget, BondStyle, FerrumFontEnvironment, FontFace, GlyphBounds,
    MoleculeRenderPlanV4, PositiveFinite, RenderBatchContentV4, RenderError, RenderPaintV3,
    RenderProvenance, RenderRevision, RenderTarget, TargetVisibility,
    VerifiedMoleculeLabelGlyphMetrics,
};

use super::{
    ReactionHydrogenSide, ReactionScene, ReactionSceneBond, ReactionSceneError, invalid_scene,
    object_id, scene_scale,
};

/// Discover native horizontal hydrogen placements available at a key frame.
///
/// Results use scene atom IDs. The normal native choice comes first. An
/// alternative is listed only when it clears the ordinary native checks with
/// all other atoms in their supplied placement. A render with several
/// simultaneous overrides still undergoes the complete collision checks.
pub fn reaction_hydrogen_sides(
    scene: &ReactionScene,
) -> Result<BTreeMap<String, Vec<ReactionHydrogenSide>>, ReactionSceneError> {
    if !scene.atoms.iter().any(|atom| atom.explicit_hydrogens > 0) {
        return Ok(BTreeMap::new());
    }
    let depiction = DepictionProfile::new(scene_scale(scene))?;
    let metrics = scene_glyph_metrics()?;
    let plan = depict_molecule(scene, &depiction, metrics, None)?;
    let mut sides = BTreeMap::new();
    for (index, atom) in scene.atoms.iter().enumerate() {
        if atom.explicit_hydrogens == 0 {
            continue;
        }
        let batch = &plan.batches()[scene.bonds.len() + index];
        let RenderBatchContentV4::Atom(content) = batch.content() else {
            return Err(RenderError::InvalidRequest(
                "reaction atom has no native label batch".to_owned(),
            )
            .into());
        };
        let label = content.label();
        let text = label.text();
        let hydrogen_index = label.core_element_run_index() as usize + 1;
        let hydrogen_run = &text.runs()[hydrogen_index];
        let ink = metrics.run_ink_bounds_at(text.origin(), text.size(), hydrogen_run)?;
        let (preferred, alternative) = if ink.max_x() <= 0.0 {
            (ReactionHydrogenSide::Left, ReactionHydrogenSide::Right)
        } else {
            (ReactionHydrogenSide::Right, ReactionHydrogenSide::Left)
        };
        let mut candidates = vec![preferred];
        match depict_molecule(scene, &depiction, metrics, Some((index, alternative))) {
            Ok(_) => candidates.push(alternative),
            Err(
                ReactionSceneError::MoleculeIssue { .. }
                | ReactionSceneError::AtomLabelOverlap { .. },
            ) => {}
            Err(error) => return Err(error),
        }
        sides.insert(atom.id.clone(), candidates);
    }
    Ok(sides)
}

pub(super) struct DepictionProfile {
    font: AtomLabelFontProfile,
    line_width: PositiveFinite,
    lane_spacing: PositiveFinite,
    pub(super) provenance: RenderProvenance,
}

impl DepictionProfile {
    pub(super) fn new(scale: f64) -> Result<Self, RenderError> {
        let font = AtomLabelFontProfile::new(
            FontFace::molecule_label(),
            PositiveFinite::new(40.0 * scale)?,
            RenderPaintV3::document_foreground(),
        );
        let line_width = PositiveFinite::new(3.0 * scale)?;
        let lane_spacing = PositiveFinite::new(line_width.get() * 4.0)?;
        // Transient frames carry no durable CDML observation. This identity
        // serves the shared draw stream's internal consistency check.
        let provenance = RenderProvenance::new(RenderRevision::new(0)?, [0; 32]);
        Ok(Self {
            font,
            line_width,
            lane_spacing,
            provenance,
        })
    }
}

pub(super) fn scene_glyph_metrics()
-> Result<&'static VerifiedMoleculeLabelGlyphMetrics, RenderError> {
    static METRICS: OnceLock<Result<VerifiedMoleculeLabelGlyphMetrics, RenderError>> =
        OnceLock::new();
    METRICS
        .get_or_init(|| VerifiedMoleculeLabelGlyphMetrics::new(&FerrumFontEnvironment::load()?))
        .as_ref()
        .map_err(Clone::clone)
}

pub(super) fn depict_molecule(
    scene: &ReactionScene,
    depiction: &DepictionProfile,
    metrics: &VerifiedMoleculeLabelGlyphMetrics,
    side_override: Option<(usize, ReactionHydrogenSide)>,
) -> Result<MoleculeRenderPlanV4, ReactionSceneError> {
    let mut atoms = Vec::with_capacity(scene.atoms.len());
    let mut atom_records = HashMap::new();
    for (index, atom) in scene.atoms.iter().enumerate() {
        let order = paint_order(scene.bonds.len() + index)?;
        let record = record_id(RecordKind::Atom, &atom.id)?;
        if atom_records
            .insert(atom.id.as_str(), record.clone())
            .is_some()
        {
            return invalid_scene(format!("duplicate atom {}", atom.id));
        }
        let label = AtomLabelFacts::new(
            &atom.element,
            atom.isotope_mass_number,
            atom.formal_charge,
            atom.explicit_hydrogens,
        )?;
        let hydrogen_side = side_override
            .filter(|(target, _)| *target == index)
            .map(|(_, side)| side)
            .or(atom.hydrogen_side);
        atoms.push(
            AtomRenderTarget::new(
                entry_context(record, order),
                atom.position,
                label,
                TargetVisibility::Visible,
            )?
            .with_marks(atom.marks.clone())
            .with_hydrogen_side(hydrogen_side),
        );
    }

    let mut bond_keys = HashSet::new();
    let mut bonds = Vec::with_capacity(scene.bonds.len());
    for (index, bond) in scene.bonds.iter().enumerate() {
        let key = if bond.first <= bond.second {
            (bond.first.as_str(), bond.second.as_str())
        } else {
            (bond.second.as_str(), bond.first.as_str())
        };
        if !bond_keys.insert(key) {
            return invalid_scene(format!("duplicate bond {}--{}", bond.first, bond.second));
        }
        bonds.push(build_bond(index, bond, &atom_records)?);
    }

    let ink_policy =
        NormalBondEndpointClipPolicy::from_depiction(depiction.line_width, depiction.font.size())
            .map_err(|issue| RenderError::InvalidRequest(format!("reaction bond ink: {issue:?}")))?;
    let request = AtomBondRenderRequest::new_with_normal_single_clip_policy(
        depiction.provenance,
        atoms,
        bonds,
        depiction.font.clone(),
        depiction.line_width,
        depiction.lane_spacing,
        ink_policy,
        RenderPaintV3::document_foreground(),
    )?;

    let plan = build_atom_bond_plan(&request, metrics)?;
    if let Some(issue) = plan.issues().first() {
        let order = issue.paint_order() as usize;
        let target = if let Some(bond) = scene.bonds.get(order) {
            format!("{}--{}", bond.first, bond.second)
        } else {
            scene.atoms[order - scene.bonds.len()].id.clone()
        };
        return Err(ReactionSceneError::MoleculeIssue {
            target,
            issue: issue.kind().clone(),
        });
    }
    reject_overlapping_atom_labels(scene, &plan, metrics)?;
    Ok(plan)
}

fn reject_overlapping_atom_labels(
    scene: &ReactionScene,
    plan: &MoleculeRenderPlanV4,
    metrics: &VerifiedMoleculeLabelGlyphMetrics,
) -> Result<(), ReactionSceneError> {
    if scene.atoms.len() < 2 {
        return Ok(());
    }
    // Keep runs separate so spaces beside isotope, hydrogen, and charge ink
    // remain available to other labels.
    let mut runs = Vec::new();
    for batch in plan.batches() {
        let RenderBatchContentV4::Atom(atom) = batch.content() else {
            continue;
        };
        let index = batch.paint_order() as usize - scene.bonds.len();
        let anchor = atom.atom_local_anchor();
        let text = atom.label().text();
        for run in text.runs() {
            let ink = metrics.run_ink_bounds_at(text.origin(), text.size(), run)?;
            let bounds = GlyphBounds::new(
                anchor.x() + ink.min_x(),
                anchor.y() + ink.min_y(),
                anchor.x() + ink.max_x(),
                anchor.y() + ink.max_y(),
            )?;
            runs.push((bounds, index));
        }
    }

    runs.sort_by(|(first, _), (second, _)| first.min_x().total_cmp(&second.min_x()));
    for (run_index, &(first, first_atom)) in runs.iter().enumerate() {
        for &(second, second_atom) in &runs[run_index + 1..] {
            if second.min_x() >= first.max_x() {
                break;
            }
            if first_atom != second_atom
                && first.min_y() < second.max_y()
                && first.max_y() > second.min_y()
            {
                return Err(ReactionSceneError::AtomLabelOverlap {
                    first: scene.atoms[first_atom.min(second_atom)].id.clone(),
                    second: scene.atoms[first_atom.max(second_atom)].id.clone(),
                });
            }
        }
    }
    Ok(())
}

fn build_bond(
    index: usize,
    bond: &ReactionSceneBond,
    atoms: &HashMap<&str, RecordId>,
) -> Result<BondRenderTarget, ReactionSceneError> {
    let get_atom = |id: &str| {
        atoms
            .get(id)
            .cloned()
            .ok_or_else(|| ReactionSceneError::InvalidScene(format!("unknown atom {id}")))
    };
    if bond.first == bond.second {
        return invalid_scene(format!("bond endpoints both refer to {}", bond.first));
    }
    let style = match bond.order {
        1 => BondStyle::NormalSingle,
        2 => BondStyle::Double,
        3 => BondStyle::Triple,
        _ => return invalid_scene(format!("unsupported bond order {}", bond.order)),
    };
    let first = get_atom(&bond.first)?;
    let second = get_atom(&bond.second)?;
    let record = record_id(RecordKind::Bond, &format!("reaction-bond-{index}"))?;
    Ok(BondRenderTarget::new(
        entry_context(record, paint_order(index)?),
        first,
        second,
        style,
        TargetVisibility::Visible,
    )?)
}

fn entry_context(record: RecordId, order: u32) -> RenderPlanEntryContextV1 {
    const FIRST_MOLECULE_MEMBER_ID: u128 = 4;
    RenderPlanEntryContextV1::new(
        RenderTarget::document_object(object_id(FIRST_MOLECULE_MEMBER_ID + u128::from(order))),
        record,
        order,
        Some(object_id(2)),
    )
}

fn record_id(kind: RecordKind, name: &str) -> Result<RecordId, ReactionSceneError> {
    Identifier::new(name)
        .and_then(|identifier| RecordId::new(kind, identifier))
        .map_err(|error| ReactionSceneError::InvalidScene(error.to_string()))
}

fn paint_order(index: usize) -> Result<u32, ReactionSceneError> {
    u32::try_from(index)
        .map_err(|_| ReactionSceneError::InvalidScene("too many reaction targets".to_owned()))
}
