//! Admission and immutable endpoint construction for reaction animations.

mod chemistry;
mod graph;
mod limits;

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use ferrum_document_projection::Rgb24V1;

use super::{
    BondRef, Edit, Highlight, Motion, MotionAtoms, PreparedReaction, ReactionDocument,
    ReactionError, ReactionFrame, ReactionSources, ReactionStep, StructureSource, arrows, export,
    frames, mapping, sources::SourceCache, trajectory,
};
pub(super) use chemistry::nonbonding_electrons;
pub(super) use graph::Graph;
pub(super) use limits::{MAX_FRAMES, animation_timestamps, validate_render_frame};

struct PreparationContext<'cache, 'sources, 'resolver, 'canvas> {
    source_cache: &'cache mut SourceCache,
    unmapped: bool,
    sources: &'sources ReactionSources<'resolver>,
    canvas: &'canvas super::ReactionCanvas,
    cached_facts: &'cache mut usize,
}

/// Validate an authored reaction and prepare its initial and post-step endpoints.
///
/// Each step resolves all edits against its starting graph, validates the resulting
/// graph, then records its endpoint. Step annotations are sampled separately.
///
/// # Errors
///
/// Returns [`ReactionError::Invalid`] for unsupported input, timing, or state changes.
/// Returns [`ReactionError::Render`] if a fixed hydrogen label side cannot be
/// assigned across the playback samples and exact step boundaries.
pub fn prepare_reaction(
    mut input: ReactionDocument,
    sources: &ReactionSources<'_>,
) -> Result<PreparedReaction, ReactionError> {
    let step_times = limits::validate_document(&input)?;
    validate_colors(&mut input)?;

    let mut source_cache = SourceCache::new();
    let initial = source_cache.frame(&input.initial, &input.canvas, sources)?;
    let mut cached_facts = 0;
    limits::add_endpoint(&initial.frame, &mut cached_facts)?;
    chemistry::validate_initial(&Graph::new(&initial.frame)?)?;

    let mut endpoints = vec![initial.frame];
    let mut trajectories = Vec::with_capacity(input.steps.len());
    let mut context = PreparationContext {
        source_cache: &mut source_cache,
        unmapped: initial.unmapped,
        sources,
        canvas: &input.canvas,
        cached_facts: &mut cached_facts,
    };
    for (index, (step, at_ms)) in input.steps.iter_mut().zip(&step_times[1..]).enumerate() {
        let before = &endpoints[index];
        let (after, trajectory) =
            prepare_step(before, step, *at_ms, &mut context).map_err(|error| match error {
                ReactionError::Invalid(detail) => {
                    ReactionError::Invalid(format!("step {}: {detail}", index + 1))
                }
                other => other,
            })?;
        endpoints.push(after);
        trajectories.push(trajectory);
    }

    validate_global_highlights(&endpoints, &input.highlights)?;
    let mut prepared = PreparedReaction {
        input,
        endpoints,
        trajectories,
    };
    frames::assign_hydrogen_sides(&mut prepared)?;
    Ok(prepared)
}

/// Admit the native render plan at every distinct pose of the animation playback.
///
/// Playback includes regular sample times, exact step boundaries, and the final
/// hold pose. Consecutive samples within a step without motion share one pose.
///
/// # Errors
/// Returns a contextual error if a sampled state cannot be rendered.
pub fn validate_reaction(plan: &PreparedReaction) -> Result<(), ReactionError> {
    for at_ms in animation_timestamps(plan) {
        let index = plan
            .endpoints()
            .partition_point(|frame| frame.at_ms <= at_ms)
            - 1;
        let step = plan.input().steps.get(index);
        let result = frames::sample_reaction(plan, at_ms)
            .and_then(|frame| export::render_plan(&frame).map(drop));
        result.map_err(|error| {
            let context = if step.is_some() {
                format!("step {} at {at_ms} ms", index + 1)
            } else {
                format!("final hold at {at_ms} ms")
            };
            match error {
                ReactionError::Invalid(detail) => {
                    ReactionError::Invalid(format!("{context}: {detail}"))
                }
                ReactionError::Render(detail) => {
                    ReactionError::Render(format!("{context}: {detail}"))
                }
                ReactionError::Encode(detail) => {
                    ReactionError::Encode(format!("{context}: {detail}"))
                }
            }
        })?;
    }
    Ok(())
}

fn prepare_step(
    before: &ReactionFrame,
    step: &mut ReactionStep,
    at_ms: u32,
    context: &mut PreparationContext<'_, '_, '_, '_>,
) -> Result<(ReactionFrame, trajectory::Trajectory), ReactionError> {
    if let Some(target_source) = step.to.clone() {
        return prepare_target_step(before, step, at_ms, &target_source, context);
    }
    if !step.atom_map.is_empty() {
        return Err(ReactionError::Invalid(
            "atom_map requires a target structure".to_owned(),
        ));
    }
    step.animation.resolve_default_style(!step.edits.is_empty());
    let before_graph = Graph::new(before)?;
    for highlight in &step.highlights {
        match highlight {
            Highlight::Atom { atom, .. } => {
                before_graph.atom_index(atom)?;
            }
            Highlight::Bond { bond, .. } => {
                before_graph.bond_index(bond)?;
            }
        }
    }

    let mut after = before.clone();
    before_graph.apply_edits(&mut after, &step.edits)?;
    if !before.stereo.is_empty() && !step.edits.is_empty() {
        let changes = derive_edits(before, &after);
        super::stereo::discard_changed(&mut after, &changes);
    }
    let after_graph = Graph::new(&after)?;
    chemistry::validate_transition(&before_graph, &after_graph)?;
    let after_bond_orders = after_graph.bond_orders;
    resolve_motion_fragments(before, &after, step)?;
    frames::apply_motion(&mut after, step, 1.0)?;
    after.at_ms = at_ms;
    arrows::validate_arrows(before, &after, step)?;
    arrows::consume_spent_marks(&mut after, step);
    chemistry::validate_marks(&after.atoms, &after_bond_orders)?;
    frames::update_bounds(&mut after)?;
    limits::add_endpoint(&after, context.cached_facts)?;
    let trajectory = trajectory::prepare(before, &after, step)?;
    Ok((after, trajectory))
}

/// Expand each fragment selector once after its step graph is known.
///
/// Shared bonds define the retained component. A broken bond therefore splits
/// a selection, while a newly formed bond never pulls an unrelated fragment
/// into the motion.
fn resolve_motion_fragments(
    before: &ReactionFrame,
    after: &ReactionFrame,
    step: &mut ReactionStep,
) -> Result<(), ReactionError> {
    let mut components = None;
    for motion in &mut step.motions {
        let atoms = match motion {
            Motion::TranslateGroup { atoms, .. } | Motion::RotateGroup { atoms, .. } => atoms,
            Motion::MoveAtom { .. } => continue,
        };
        let MotionAtoms::Fragment { fragment } = atoms else {
            continue;
        };
        let groups =
            components.get_or_insert_with(|| trajectory::conserved_components(before, after));
        let index = groups
            .iter()
            .position(|group| group.binary_search(fragment).is_ok())
            .ok_or_else(|| {
                ReactionError::Invalid(format!(
                    "motion fragment {fragment} is unknown or already selected"
                ))
            })?;
        // A retained fragment can participate in at most one group motion.
        *atoms = MotionAtoms::Atoms(groups.swap_remove(index));
    }
    Ok(())
}

fn prepare_target_step(
    before: &ReactionFrame,
    step: &mut ReactionStep,
    at_ms: u32,
    target_source: &StructureSource,
    context: &mut PreparationContext<'_, '_, '_, '_>,
) -> Result<(ReactionFrame, trajectory::Trajectory), ReactionError> {
    if !step.edits.is_empty() || !step.motions.is_empty() {
        return Err(ReactionError::Invalid(
            "a target structure defines chemistry and positions, so it cannot also contain edits or motions"
                .to_owned(),
        ));
    }
    let source = context
        .source_cache
        .frame(target_source, context.canvas, context.sources)?;
    if (context.unmapped || source.unmapped) && step.atom_map.is_empty() {
        return Err(ReactionError::Invalid(
            "a transition involving unmapped SMILES requires a complete atom_map".to_owned(),
        ));
    }
    context.unmapped = source.unmapped;
    let before_graph = Graph::new(before)?;
    let mut target = mapping::normalize_target(before, source.frame, &step.atom_map)?;
    mapping::align_aromatic_orders(&before_graph, &mut target, &source.aromatic);
    if matches!(target_source, StructureSource::Smiles { .. }) {
        trajectory::register_smiles(before, &mut target)?;
    }
    target.at_ms = at_ms;
    frames::update_bounds(&mut target)?;

    let after_graph = Graph::new(&target)?;
    chemistry::validate_transition(&before_graph, &after_graph)?;
    chemistry::validate_marks(&target.atoms, &after_graph.bond_orders)?;
    validate_step_highlights(&before_graph, &after_graph, step)?;
    let derived_edits = derive_edits(before, &target);
    super::stereo::inherit_unchanged(before, &mut target, &derived_edits);
    step.animation
        .resolve_default_style(!derived_edits.is_empty());
    let mut arrow_step = step.clone();
    arrow_step.edits = derived_edits;
    arrows::validate_arrows(before, &target, &arrow_step)?;
    limits::add_endpoint(&target, context.cached_facts)?;
    let trajectory = trajectory::prepare(before, &target, step)?;
    Ok((target, trajectory))
}

fn derive_edits(before: &ReactionFrame, after: &ReactionFrame) -> Vec<Edit> {
    let mut edits = Vec::new();
    for change in super::inspect::bond_changes(before, after) {
        let bond = change.bond;
        edits.push(match (change.before, change.after) {
            (_, None) => Edit::BreakBond { bond },
            (None, Some(order)) => Edit::FormBond { bond, order },
            (Some(_), Some(order)) => Edit::SetBondOrder { bond, order },
        });
    }
    for change in super::inspect::charge_changes(before, after) {
        edits.push(Edit::SetCharge {
            atom: change.atom,
            charge: change.after,
        });
    }
    edits
}

fn validate_step_highlights(
    before_graph: &Graph<'_>,
    after_graph: &Graph<'_>,
    step: &ReactionStep,
) -> Result<(), ReactionError> {
    for highlight in &step.highlights {
        match highlight {
            Highlight::Atom { atom, .. } => {
                before_graph.atom_index(atom)?;
            }
            Highlight::Bond { bond, .. } => {
                before_graph.atom_index(&bond.a)?;
                before_graph.atom_index(&bond.b)?;
                if before_graph.existing_bond_order(bond).is_none()
                    && after_graph.existing_bond_order(bond).is_none()
                {
                    return Err(ReactionError::Invalid(format!(
                        "step highlight bond {}-{} is absent at both endpoints",
                        bond.a, bond.b
                    )));
                }
            }
        }
    }
    Ok(())
}

fn validate_colors(input: &mut ReactionDocument) -> Result<(), ReactionError> {
    canonicalize_color(&mut input.canvas.background, "canvas background")?;
    for highlight in &mut input.highlights {
        canonicalize_highlight_color(highlight, "global highlight color")?;
    }
    for (index, step) in input.steps.iter_mut().enumerate() {
        for highlight in &mut step.highlights {
            let label = format!("step {} highlight color", index + 1);
            canonicalize_highlight_color(highlight, &label)?;
        }
    }
    Ok(())
}

fn canonicalize_highlight_color(
    highlight: &mut Highlight,
    label: &str,
) -> Result<(), ReactionError> {
    let color = match highlight {
        Highlight::Atom { color, .. } | Highlight::Bond { color, .. } => color,
    };
    canonicalize_color(color, label)
}

fn canonicalize_color(color: &mut String, label: &str) -> Result<(), ReactionError> {
    let rgb = admitted_color(color, label)?;
    rgb.as_str().clone_into(color);
    Ok(())
}

pub(super) fn admitted_color(color: &str, label: &str) -> Result<Rgb24V1, ReactionError> {
    const MIN_CONTRAST: f64 = 5.5;
    let rgb = Rgb24V1::new(color)
        .ok_or_else(|| ReactionError::Invalid(format!("{label} must be opaque RGB hex")))?;
    let linear_channel = |start| {
        let hex = &rgb.as_str()[start..start + 2];
        let channel = u8::from_str_radix(hex, 16).expect("admitted color has six hex digits");
        let srgb = f64::from(channel) / 255.0;
        if srgb <= 0.04045 {
            srgb / 12.92
        } else {
            ((srgb + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance =
        0.2126 * linear_channel(1) + 0.7152 * linear_channel(3) + 0.0722 * linear_channel(5);
    let contrast = (luminance + 0.05) / 0.05;
    if contrast < MIN_CONTRAST {
        return Err(ReactionError::Invalid(format!(
            "{label} {color} has {contrast:.2}:1 contrast against black, below the required {MIN_CONTRAST}:1"
        )));
    }
    Ok(rgb)
}

fn validate_global_highlights(
    endpoints: &[ReactionFrame],
    highlights: &[Highlight],
) -> Result<(), ReactionError> {
    let initial = Graph::new(&endpoints[0])?;
    let ever_present: BTreeSet<_> = endpoints
        .iter()
        .flat_map(|frame| frame.bonds.iter())
        .map(|bond| bond.bond.key())
        .collect();

    for highlight in highlights {
        match highlight {
            Highlight::Atom { atom, .. } => {
                initial.atom_index(atom)?;
            }
            Highlight::Bond { bond, .. } => {
                let BondRef { a, b } = bond;
                initial.atom_index(a)?;
                initial.atom_index(b)?;
                let key = bond.key();
                if !ever_present.contains(&key) {
                    return Err(ReactionError::Invalid(format!(
                        "global highlight bond {a}-{b} does not exist at any endpoint"
                    )));
                }
            }
        }
    }
    Ok(())
}
