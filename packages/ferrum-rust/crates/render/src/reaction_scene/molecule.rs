//! Native atom-label and bond lowering for transient reaction targets.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;

use ferrum_core::{Identifier, RecordId, RecordKind};
use ferrum_geometry::drawing_standard::{
    BOND_STROKE_PT, LABEL_SIZE_PT, LANE_SPACING_IN_STROKES, WEDGE_WIDTH_PT,
};

use crate::atom_bond::bond::NormalBondEndpointClipPolicy;
use crate::atom_bond::{PreparedMolecule, placement::HydrogenLayout, prepare_atom_bond_plan};
use crate::render_target::RenderPlanEntryContextV1;
use crate::{
    AtomBondRenderRequest, AtomLabelFacts, AtomLabelFontProfile, AtomRenderTarget,
    BondRenderBatchV1, BondRenderOpV1, BondRenderTarget, BondStyle, FerrumFontEnvironment,
    FontFace, GlyphBounds, LineOp, MoleculeRenderPlanV4, PositiveFinite, RenderBatchContentV4,
    RenderError, RenderPaintV3, RenderProvenance, RenderRevision, RenderTarget, TargetVisibility,
    VerifiedMoleculeLabelGlyphMetrics,
};

use super::{
    ReactionBondStyle, ReactionBondTransition, ReactionHydrogenSide, ReactionScene,
    ReactionSceneBond, ReactionSceneError, invalid_scene, object_id,
};

/// Discover placements on the chosen hydrogen axis at a key frame.
///
/// Results use scene atom IDs. The jointly optimized choice comes first. An
/// alternative is listed only when it clears the ordinary native checks with
/// all other atoms held at the selected positions. A render with several
/// simultaneous overrides still undergoes the complete collision checks.
pub fn reaction_hydrogen_sides(
    scene: &ReactionScene,
) -> Result<BTreeMap<String, Vec<ReactionHydrogenSide>>, ReactionSceneError> {
    if !scene.atoms.iter().any(|atom| atom.explicit_hydrogens > 0) {
        return Ok(BTreeMap::new());
    }
    let depiction = DepictionProfile::new(scene.label_size)?;
    let metrics = scene_glyph_metrics()?;
    let plan = depict_molecule(scene, &depiction, metrics)?;
    let mut pinned = scene.clone();
    for batch in plan.batches() {
        let RenderBatchContentV4::Atom(content) = batch.content() else {
            continue;
        };
        let atom = &mut pinned.atoms[batch.paint_order() as usize - scene.bonds.len()];
        if atom.explicit_hydrogens == 0 {
            continue;
        }
        let label = content.label();
        let text = label.text();
        let hydrogen = &text.runs()[label.core_element_run_index() as usize + 1];
        let ink = metrics.run_ink_bounds_at(text.origin(), text.size(), hydrogen)?;
        atom.hydrogen_side = Some(if ink.max_x() <= 0.0 {
            ReactionHydrogenSide::Left
        } else if ink.min_x() >= 0.0 {
            ReactionHydrogenSide::Right
        } else if ink.max_y() <= 0.0 {
            ReactionHydrogenSide::Above
        } else {
            ReactionHydrogenSide::Below
        });
    }
    let mut sides = BTreeMap::new();
    for (index, atom) in scene.atoms.iter().enumerate() {
        if atom.explicit_hydrogens == 0 {
            continue;
        }
        let preferred = pinned.atoms[index].hydrogen_side.expect("typeset hydrogen");
        let alternative = match preferred {
            ReactionHydrogenSide::Left => ReactionHydrogenSide::Right,
            ReactionHydrogenSide::Right => ReactionHydrogenSide::Left,
            ReactionHydrogenSide::Above => ReactionHydrogenSide::Below,
            ReactionHydrogenSide::Below => ReactionHydrogenSide::Above,
        };
        let mut candidates = vec![preferred];
        pinned.atoms[index].hydrogen_side = Some(alternative);
        match depict_molecule(&pinned, &depiction, metrics) {
            Ok(_) => candidates.push(alternative),
            Err(
                ReactionSceneError::MoleculeIssue { .. }
                | ReactionSceneError::AtomLabelOverlap { .. }
                | ReactionSceneError::OutsideCanvas { .. },
            ) => {}
            Err(error) => return Err(error),
        }
        pinned.atoms[index].hydrogen_side = Some(preferred);
        sides.insert(atom.id.clone(), candidates);
    }
    Ok(sides)
}

/// Streaming placement of attached H groups across an animation. Each atom
/// ID has a single side for all samples, even when other labels move.
#[derive(Default)]
pub struct ReactionHydrogenLayout {
    layout: HydrogenLayout,
}

impl ReactionHydrogenLayout {
    /// Include a sample in the joint optimization. Discard the accumulator
    /// on error. Only placement costs and constraints survive this call.
    ///
    /// # Errors
    /// Returns a geometry error if the frame cannot be lowered.
    pub fn observe(&mut self, scene: &ReactionScene) -> Result<(), ReactionSceneError> {
        let depiction = DepictionProfile::new(scene.label_size)?;
        let request = molecule_request(scene, &depiction, SideMode::Explore)?;
        let prepared = prepare_atom_bond_plan(&request, scene_glyph_metrics()?)?;
        if let Some(issue) = prepared.first_issue() {
            return Err(molecule_issue(scene, issue));
        }
        self.layout
            .observe(&prepared, Some((scene.width, scene.height)))?;
        for atom in &scene.atoms {
            if atom.explicit_hydrogens > 0
                && let Some(side) = atom.hydrogen_side
            {
                self.layout.pin(&atom.id, side);
            }
        }
        Ok(())
    }

    /// Choose one joint assignment for every observed attached hydrogen.
    ///
    /// # Errors
    /// Returns an error if no placement satisfies all sampled constraints.
    pub fn solve(self) -> Result<BTreeMap<String, ReactionHydrogenSide>, ReactionSceneError> {
        if let Some(id) = self.layout.blocked_atom() {
            return invalid_scene(format!(
                "no collision-free fixed hydrogen side for {id} across the sampled reaction"
            ));
        }
        self.layout.solve().ok_or_else(|| {
            ReactionSceneError::InvalidScene(
                "no collision-free fixed hydrogen sides across the sampled reaction".to_owned(),
            )
        })
    }
}

pub(super) struct DepictionProfile {
    font: AtomLabelFontProfile,
    line_width: PositiveFinite,
    lane_spacing: PositiveFinite,
    wedge_width: PositiveFinite,
    pub(super) provenance: RenderProvenance,
}

impl DepictionProfile {
    pub(super) fn new(label_size: f64) -> Result<Self, RenderError> {
        let font = AtomLabelFontProfile::new(
            FontFace::molecule_label(),
            PositiveFinite::new(label_size)?,
            RenderPaintV3::document_foreground(),
        );
        let line_width = PositiveFinite::new(font.size().get() * BOND_STROKE_PT / LABEL_SIZE_PT)?;
        let lane_spacing = PositiveFinite::new(line_width.get() * LANE_SPACING_IN_STROKES)?;
        let wedge_width = PositiveFinite::new(font.size().get() * WEDGE_WIDTH_PT / LABEL_SIZE_PT)?;
        // Transient frames carry no durable CDML observation. This identity
        // serves the shared draw stream's internal consistency check.
        let provenance = RenderProvenance::new(RenderRevision::new(0)?, [0; 32]);
        Ok(Self {
            font,
            line_width,
            lane_spacing,
            wedge_width,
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

enum SideMode {
    // Collect the same candidate space across frames. Apply author pins
    // to the joint problem after collecting the pair constraints.
    Explore,
    Render,
}

fn molecule_request(
    scene: &ReactionScene,
    depiction: &DepictionProfile,
    mode: SideMode,
) -> Result<AtomBondRenderRequest, ReactionSceneError> {
    let mut atoms = Vec::with_capacity(scene.atoms.len());
    let mut atom_records = HashMap::new();
    for (index, atom) in scene.atoms.iter().enumerate() {
        let order = paint_order(scene.bonds.len() + index)?;
        if atom.skeletal
            && (atom.element != "C"
                || atom.formal_charge != 0
                || atom.isotope_mass_number.is_some()
                || atom.explicit_hydrogens != 0
                || !atom.marks.is_empty())
        {
            return invalid_scene(format!("{} is not a plain carbon vertex", atom.id));
        }
        let record = record_id(RecordKind::Atom, &atom.id)?;
        if atom_records
            .insert(atom.id.as_str(), record.clone())
            .is_some()
        {
            return invalid_scene(format!("duplicate atom {}", atom.id));
        }
        let label = if let Some(name) = &atom.entity {
            if atom.skeletal
                || atom.isotope_mass_number.is_some()
                || atom.explicit_hydrogens != 0
                || atom.hydrogen_side.is_some()
            {
                return invalid_scene(format!(
                    "{} mixes an entity with atom label settings",
                    atom.id
                ));
            }
            let attachment = atom
                .entity_attachment
                .or_else(|| scene.preferred_entity_attachment(atom))
                .unwrap_or_default();
            AtomLabelFacts::entity(name, atom.formal_charge, attachment)?
        } else {
            if atom.entity_attachment.is_some() {
                return invalid_scene(format!(
                    "{} has an entity attachment without an entity name",
                    atom.id
                ));
            }
            AtomLabelFacts::new(
                &atom.element,
                atom.isotope_mass_number,
                atom.formal_charge,
                atom.explicit_hydrogens,
            )?
        };
        let mut target = AtomRenderTarget::new(
            entry_context(record, order),
            atom.position,
            label,
            if atom.skeletal {
                TargetVisibility::SkeletalCarbon
            } else {
                TargetVisibility::Visible
            },
        )?
        .with_marks(atom.marks.clone())
        .with_hydrogen_side(match mode {
            SideMode::Explore => None,
            SideMode::Render => atom.hydrogen_side,
        });
        if atom.entity.is_some() {
            target = target.with_font_profile(AtomLabelFontProfile::new(
                FontFace::entity_label(),
                depiction.font.size(),
                depiction.font.paint().clone(),
            ));
        }
        atoms.push(target);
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
        let built = build_bond(index, bond, &atom_records, depiction)?;
        // A fully split or not-yet-started line has no ink to clip. Its
        // chemical bond and paint slot still exist in the sampled scene.
        if !bond.has_ink() {
            continue;
        }
        bonds.push(built);
    }

    let ink_policy =
        NormalBondEndpointClipPolicy::from_depiction(depiction.line_width, depiction.font.size())
            .map_err(|issue| RenderError::InvalidRequest(format!("reaction bond ink: {issue:?}")))?
            .on_pixel_canvas();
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

    Ok(request)
}

fn molecule_issue(scene: &ReactionScene, issue: &crate::RenderIssue) -> ReactionSceneError {
    let order = issue.paint_order() as usize;
    let target = if let Some(bond) = scene.bonds.get(order) {
        format!("{}--{}", bond.first, bond.second)
    } else {
        scene.atoms[order - scene.bonds.len()].id.clone()
    };
    ReactionSceneError::MoleculeIssue {
        target,
        issue: issue.kind().clone(),
    }
}

pub(super) fn depict_molecule(
    scene: &ReactionScene,
    depiction: &DepictionProfile,
    metrics: &VerifiedMoleculeLabelGlyphMetrics,
) -> Result<MoleculeRenderPlanV4, ReactionSceneError> {
    let request = molecule_request(scene, depiction, SideMode::Render)?;
    let mut prepared = prepare_atom_bond_plan(&request, metrics)?;
    transition_bond_ink(scene, &mut prepared)?;
    let plan = prepared.finish(Some((scene.width, scene.height)))?;
    if let Some(issue) = plan.issues().first() {
        return Err(molecule_issue(scene, issue));
    }
    reject_overlapping_atom_labels(scene, &plan, metrics)?;
    Ok(plan)
}

/// Replace native full bond ink with the transition's clipped fragments.
///
/// The atom-bond builder first owns glyph clipping. This pass only shortens
/// its already admitted scene-space lines toward their midpoint, so every
/// visible terminal continues to use the native clipped endpoint.
fn transition_bond_ink(
    scene: &ReactionScene,
    prepared: &mut PreparedMolecule<'_>,
) -> Result<(), ReactionSceneError> {
    if !scene.bonds.iter().any(|bond| bond.transition.is_some()) {
        return Ok(());
    }
    let mut bonds = Vec::with_capacity(prepared.bonds.len());
    for (target, batch) in prepared.bonds.drain(..) {
        let Some(transition) = scene.bonds[batch.paint_order() as usize].transition else {
            bonds.push((target, batch));
            continue;
        };
        let RenderBatchContentV4::Bond(native_bond) = batch.content() else {
            return Err(RenderError::InvalidRequest(
                "reaction bond has no native bond batch".to_owned(),
            )
            .into());
        };
        if let Some(content) = transition_bond_batch(native_bond, transition)? {
            bonds.push((target, batch.with_bond_content(content)?));
        }
    }
    prepared.bonds = bonds;
    Ok(())
}

fn transition_bond_batch(
    native_bond: &BondRenderBatchV1,
    transition: ReactionBondTransition,
) -> Result<Option<BondRenderBatchV1>, ReactionSceneError> {
    validate_transition(transition)?;
    if transition.from_order == transition.to_order {
        return Ok(Some(native_bond.clone()));
    }
    let lines = native_bond
        .operations()
        .iter()
        .map(|operation| match operation {
            BondRenderOpV1::Line(line) => Ok(line.clone()),
            // The heavy Haworth front edge is a single padded, round-capped
            // path. Split its issued centerline so the shoulders stay joined.
            BondRenderOpV1::Path(path)
                if let [
                    crate::ScenePathCommandV3::MoveTo(start),
                    crate::ScenePathCommandV3::LineTo(end),
                ] = path.commands()
                    && let Some(stroke) = path.stroke() =>
            {
                Ok(
                    LineOp::new(*start, *end, stroke.width(), stroke.paint().clone(), 10)?
                        .with_line_cap(stroke.line_cap()),
                )
            }
            _ => Err(RenderError::InvalidRequest(
                "animated reaction bonds require native normal bond lines".to_owned(),
            )),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let lines = if transition.from_order == 0 || transition.to_order == 0 {
        let visible_fraction = if transition.from_order == 0 {
            transition.progress
        } else {
            1.0 - transition.progress
        };
        split_lines_from_center(&lines, visible_fraction)?
    } else {
        transition_order_lines(&lines, transition)?
    };
    if lines.is_empty() {
        return Ok(None);
    }
    let operations = lines.into_iter().map(BondRenderOpV1::Line).collect();
    Ok(Some(BondRenderBatchV1::new(
        native_bond.attachment_axis(),
        operations,
    )?))
}

fn validate_transition(transition: ReactionBondTransition) -> Result<(), ReactionSceneError> {
    if transition.from_order > 3 || transition.to_order > 3 {
        return invalid_scene(format!(
            "reaction transition orders must be from 0 through 3, found {} to {}",
            transition.from_order, transition.to_order
        ));
    }
    if !transition.progress.is_finite() || !(0.0..=1.0).contains(&transition.progress) {
        return invalid_scene(format!(
            "reaction transition progress {} must be finite and between 0 and 1",
            transition.progress
        ));
    }
    Ok(())
}

fn split_lines_from_center(
    lines: &[LineOp],
    visible_fraction: f64,
) -> Result<Vec<LineOp>, ReactionSceneError> {
    if visible_fraction == 0.0 {
        return Ok(Vec::new());
    }
    if visible_fraction == 1.0 {
        return Ok(lines.to_vec());
    }
    let mut result = Vec::with_capacity(lines.len() * 2);
    for line in lines {
        let visible_fraction = resolved_partial_fraction(line, visible_fraction)?;
        let center = midpoint(line.start(), line.end())?;
        let left_end = interpolate(line.start(), center, visible_fraction)?;
        let right_start = interpolate(line.end(), center, visible_fraction)?;
        let left_z = next_z(result.len())?;
        result.push(
            LineOp::new(
                line.start(),
                left_end,
                line.width(),
                line.paint().clone(),
                left_z,
            )?
            .with_line_cap(line.line_cap()),
        );
        let right_z = next_z(result.len())?;
        result.push(
            LineOp::new(
                right_start,
                line.end(),
                line.width(),
                line.paint().clone(),
                right_z,
            )?
            .with_line_cap(line.line_cap()),
        );
    }
    Ok(result)
}

/// Keep every nonzero reaction stroke readable while its native clipped ends stay fixed.
///
/// A normal bond is formed from two glyph-facing halves. The normal renderer
/// cannot represent a final painted half shorter than two and a half stroke
/// widths. The open center needs a stroke width and a clear raster gap.
/// Instead of silently dropping a positive transition, retain the smallest
/// admitted pair of halves until the exact absent or full endpoint. A bond too
/// short to satisfy both conditions is refused with its ordinary scene error.
fn resolved_partial_fraction(
    line: &LineOp,
    requested_fraction: f64,
) -> Result<f64, ReactionSceneError> {
    const MIN_TERMINAL_FINAL_INK_STROKE_WIDTHS: f64 = 2.5;

    let length = line_length(line.start(), line.end());
    let stroke = line.width().get();
    // Each round-capped fragment gains one whole stroke width of final ink
    // across its two caps. Reserve the same 2.5-stroke visible terminal while
    // avoiding an impossible centerline requirement at compact scene scales.
    let minimum_terminal_centerline = match line.line_cap() {
        crate::VectorStrokeLineCapV1::Butt => MIN_TERMINAL_FINAL_INK_STROKE_WIDTHS * stroke,
        crate::VectorStrokeLineCapV1::Round => {
            (MIN_TERMINAL_FINAL_INK_STROKE_WIDTHS - 1.0) * stroke
        }
    };
    let minimum_fraction = (2.0 * minimum_terminal_centerline) / length;
    // A round cap extends half a stroke width past each split centerline.
    // Keep the declared visual gap after both caps have reached their final ink.
    let center_cap_overhang = match line.line_cap() {
        crate::VectorStrokeLineCapV1::Butt => 0.0,
        crate::VectorStrokeLineCapV1::Round => stroke,
    };
    // Two neighboring pixels can each contain antialiased cap ink. Leave
    // room for both projected pixel widths, including on a diagonal.
    let dx = (line.end().x() - line.start().x()).abs();
    let dy = (line.end().y() - line.start().y()).abs();
    let pixel = (dx + dy) / length;
    let minimum_centerline_gap = stroke.max(2.0 * pixel) + center_cap_overhang;
    let maximum_fraction = 1.0 - minimum_centerline_gap / length;
    if minimum_fraction > maximum_fraction {
        return invalid_scene(format!(
            "reaction bond of length {length:.3} cannot show two attached transition terminals and a center gap at stroke width {stroke:.3}"
        ));
    }
    // Interpolating fractional widths into scene coordinates can round an
    // endpoint inward. Reserve a few coordinate ulps where there is slack.
    let coordinate_scale = [
        line.start().x(),
        line.start().y(),
        line.end().x(),
        line.end().y(),
    ]
    .into_iter()
    .map(f64::abs)
    .fold(length, f64::max);
    let margin = (8.0 * f64::EPSILON * coordinate_scale / length)
        .min((maximum_fraction - minimum_fraction) * 0.5);
    let upper = maximum_fraction - margin;
    Ok(requested_fraction.clamp((minimum_fraction + margin).min(upper), upper))
}

fn transition_order_lines(
    lines: &[LineOp],
    transition: ReactionBondTransition,
) -> Result<Vec<LineOp>, ReactionSceneError> {
    if transition.progress == 0.0 || transition.progress == 1.0 {
        return Ok(lines.to_vec());
    }
    if !matches!(
        (transition.from_order, transition.to_order),
        (1, 3) | (3, 1) | (2, 3) | (3, 2)
    ) {
        return Ok(lines.to_vec());
    }
    if lines.len() == 1 {
        return Ok(lines.to_vec());
    }
    let center = lines.get(1).ok_or_else(|| {
        ReactionSceneError::InvalidScene("triple transition lacks a center lane".to_owned())
    })?;
    let center_fraction = if transition.to_order == 3 {
        transition.progress
    } else {
        1.0 - transition.progress
    };
    let mut result = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if index == 1 {
            result.extend(split_lines_from_center(
                std::slice::from_ref(center),
                center_fraction,
            )?);
        } else {
            result.push(line.clone());
        }
    }
    for (index, line) in result.iter_mut().enumerate() {
        *line = LineOp::new(
            line.start(),
            line.end(),
            line.width(),
            line.paint().clone(),
            next_z(index)?,
        )?
        .with_line_cap(line.line_cap());
    }
    Ok(result)
}

fn midpoint(
    first: crate::RenderPoint,
    second: crate::RenderPoint,
) -> Result<crate::RenderPoint, ReactionSceneError> {
    interpolate(first, second, 0.5)
}

fn interpolate(
    first: crate::RenderPoint,
    second: crate::RenderPoint,
    fraction: f64,
) -> Result<crate::RenderPoint, ReactionSceneError> {
    Ok(crate::RenderPoint::new(
        first.x() + (second.x() - first.x()) * fraction,
        first.y() + (second.y() - first.y()) * fraction,
    )?)
}

fn line_length(first: crate::RenderPoint, second: crate::RenderPoint) -> f64 {
    let delta_x = first.x() - second.x();
    let delta_y = first.y() - second.y();
    (delta_x * delta_x + delta_y * delta_y).sqrt()
}

fn next_z(index: usize) -> Result<i32, ReactionSceneError> {
    i32::try_from(index)
        .map(|index| 10 + index)
        .map_err(|_| ReactionSceneError::InvalidScene("too many animated bond segments".to_owned()))
}

fn reject_overlapping_atom_labels(
    scene: &ReactionScene,
    plan: &MoleculeRenderPlanV4,
    metrics: &VerifiedMoleculeLabelGlyphMetrics,
) -> Result<(), ReactionSceneError> {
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
        let metrics = metrics.for_face(text.face())?;
        for run in text.runs() {
            let ink = metrics.run_ink_bounds_at(text.origin(), text.size(), run)?;
            let bounds = GlyphBounds::new(
                anchor.x() + ink.min_x(),
                anchor.y() + ink.min_y(),
                anchor.x() + ink.max_x(),
                anchor.y() + ink.max_y(),
            )?;
            if bounds.min_x() < 0.0
                || bounds.min_y() < 0.0
                || bounds.max_x() > f64::from(scene.width)
                || bounds.max_y() > f64::from(scene.height)
            {
                return Err(ReactionSceneError::OutsideCanvas {
                    width: scene.width,
                    height: scene.height,
                });
            }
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
    depiction: &DepictionProfile,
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
    let (rendered_order, spacing_factor) = animated_bond_style(bond)?;
    let front_stroke_transition = bond.style == Some(ReactionBondStyle::HaworthFrontStroke)
        && bond
            .transition
            .is_some_and(|change| matches!((change.from_order, change.to_order), (1, 0) | (0, 1)));
    if bond.style.is_some()
        && (bond.order != 1 || (bond.transition.is_some() && !front_stroke_transition))
    {
        return invalid_scene(format!(
            "bond style on {}--{} requires a stable single bond",
            bond.first, bond.second
        ));
    }
    let style = match bond.style {
        Some(ReactionBondStyle::SolidWedge) => BondStyle::SolidWedge,
        Some(ReactionBondStyle::HashedWedge) => BondStyle::HashedWedge,
        Some(ReactionBondStyle::HaworthFrontWedge) => BondStyle::HaworthFrontWedge,
        Some(ReactionBondStyle::HaworthFrontStroke) => BondStyle::HaworthFrontStroke,
        None => match rendered_order {
            1 => BondStyle::NormalSingle,
            2 => BondStyle::Double,
            3 => BondStyle::Triple,
            _ => return invalid_scene(format!("unsupported bond order {}", bond.order)),
        },
    };
    let first = get_atom(&bond.first)?;
    let second = get_atom(&bond.second)?;
    let record = record_id(RecordKind::Bond, &format!("reaction-bond-{index}"))?;
    let target = BondRenderTarget::new(
        entry_context(record, paint_order(index)?),
        first,
        second,
        style,
        TargetVisibility::Visible,
    )?;
    let target = if bond.style.is_some() {
        target.with_appearance(
            depiction.line_width,
            depiction.lane_spacing,
            depiction.wedge_width,
            RenderPaintV3::document_foreground(),
        )
    } else if let Some(spacing_factor) = spacing_factor {
        let spacing = PositiveFinite::new(depiction.lane_spacing.get() * spacing_factor)?;
        target.with_appearance(
            depiction.line_width,
            spacing,
            spacing,
            RenderPaintV3::document_foreground(),
        )
    } else {
        target
    };
    Ok(target)
}

fn animated_bond_style(bond: &ReactionSceneBond) -> Result<(u8, Option<f64>), ReactionSceneError> {
    let Some(transition) = bond.transition else {
        return Ok((bond.order, None));
    };
    validate_transition(transition)?;
    if transition.from_order == 0 || transition.to_order == 0 {
        return Ok((transition.from_order.max(transition.to_order), None));
    }
    let (from, to, progress) = (
        transition.from_order,
        transition.to_order,
        transition.progress,
    );
    if progress == 0.0 {
        return Ok((from, None));
    }
    if progress == 1.0 {
        return Ok((to, None));
    }
    match (from, to) {
        (1, 2) => Ok(compact_parallel_lanes(2, progress, 0.5)),
        (2, 1) => Ok(compact_parallel_lanes(2, 1.0 - progress, 0.5)),
        (2, 3) => Ok((3, Some((0.5 + 0.2 * progress) / 0.7))),
        (3, 2) => Ok((3, Some((0.7 - 0.2 * progress) / 0.7))),
        (1, 3) => Ok(compact_parallel_lanes(3, progress, 5.0 / 7.0)),
        (3, 1) => Ok(compact_parallel_lanes(3, 1.0 - progress, 5.0 / 7.0)),
        _ => invalid_scene(format!(
            "unsupported reaction bond order transition {from} to {to}"
        )),
    }
}

/// Keep transient parallel lanes separated by one stroke width of background.
///
/// Native double lanes are four stroke widths apart, so their pitch remains
/// between two and four stroke widths once visible. Native triple outer lanes
/// use 70 percent of that pitch, requiring five sevenths of their normal
/// spacing before their channel is equally clear. Below those thresholds, one
/// centered native stroke is the unambiguous order-transition presentation.
fn compact_parallel_lanes(
    order: u8,
    lane_progress: f64,
    minimum_lane_progress: f64,
) -> (u8, Option<f64>) {
    if lane_progress <= minimum_lane_progress {
        (1, None)
    } else {
        (order, Some(lane_progress))
    }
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
