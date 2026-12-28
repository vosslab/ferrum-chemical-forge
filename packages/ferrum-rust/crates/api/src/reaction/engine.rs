//! Admission and immutable endpoint construction for reaction animations.

mod chemistry;
mod graph;
mod limits;

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use ferrum_document_projection::Rgb24V1;

use super::{
    BondRef, Highlight, Motion, MotionAtoms, PreparedReaction, ReactionDocument, ReactionError,
    ReactionFrame, ReactionSources, ReactionStep, StructureSource, arrows, changes::StepChanges,
    frames, mapping, motion, scene, sources::SourceCache, trajectory, types::PreparedStep,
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
    super::molecule_names::normalize(&mut input.molecule_names, &input.canvas)?;

    let mut source_cache = SourceCache::new();
    let mut initial = source_cache.frame(&input.initial, &input.canvas, sources)?;
    initial
        .frame
        .molecule_names
        .clone_from(&input.molecule_names);
    let mut cached_facts = 0;
    limits::add_endpoint(&initial.frame, &mut cached_facts)?;
    chemistry::validate_initial(&Graph::new(&initial.frame)?)?;

    let mut endpoints = vec![initial.frame];
    let mut step_changes = Vec::with_capacity(input.steps.len());
    let mut context = PreparationContext {
        source_cache: &mut source_cache,
        unmapped: initial.unmapped,
        sources,
        canvas: &input.canvas,
        cached_facts: &mut cached_facts,
    };
    for (index, (step, at_ms)) in input.steps.iter_mut().zip(&step_times[1..]).enumerate() {
        let before = &endpoints[index];
        let (after, changes) = prepare_endpoint(before, step, *at_ms, &mut context)
            .map_err(|error| step_error(index, error))?;
        endpoints.push(after);
        step_changes.push(changes);
    }

    // Trajectories use the final label size when routing hydrogen transfers.
    let label_size = source_cache.label_size(&input);
    for frame in &mut endpoints {
        frame.label_size = label_size;
    }
    let steps = input
        .steps
        .iter()
        .zip(step_changes)
        .zip(endpoints.windows(2))
        .enumerate()
        .map(|(index, ((step, changes), poses))| {
            let trajectory = trajectory::prepare(&poses[0], &poses[1], step, &changes.bonds)
                .map_err(|error| step_error(index, error))?;
            Ok(PreparedStep {
                trajectory,
                changes,
            })
        })
        .collect::<Result<_, ReactionError>>()?;

    validate_global_highlights(&endpoints, &input.highlights)?;
    if !input.entities.is_empty() {
        for frame in &mut endpoints {
            super::entities::validate(frame, &input.entities)?;
            frame.entities.clone_from(&input.entities);
        }
    }
    let mut prepared = PreparedReaction {
        input,
        label_size,
        endpoints,
        steps,
    };
    // Automatic choreography now has its final style and playback landmarks.
    limits::validate_output_size(
        &prepared.input.canvas,
        prepared.sample_times_ms().len() as u64,
    )?;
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
    for at_ms in plan.sample_times_ms() {
        let index = plan
            .endpoints()
            .partition_point(|frame| frame.at_ms <= at_ms)
            - 1;
        let step = plan.input().steps.get(index);
        let result = frames::sample_reaction(plan, at_ms)
            .and_then(|frame| scene::render_plan(&frame).map(drop));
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

fn step_error(index: usize, error: ReactionError) -> ReactionError {
    match error {
        ReactionError::Invalid(detail) => {
            ReactionError::Invalid(format!("step {}: {detail}", index + 1))
        }
        other => other,
    }
}

fn prepare_endpoint(
    before: &ReactionFrame,
    step: &mut ReactionStep,
    at_ms: u32,
    context: &mut PreparationContext<'_, '_, '_, '_>,
) -> Result<(ReactionFrame, StepChanges), ReactionError> {
    if let Some(names) = &mut step.molecule_names {
        super::molecule_names::normalize(names, context.canvas)?;
    }
    let before_graph = Graph::new(before)?;
    let mut after = if let Some(source) = &step.to {
        mapped_target(&before_graph, step, source, context)?
    } else {
        if !step.atom_map.is_empty() {
            return Err(ReactionError::Invalid(
                "atom_map requires a target structure".to_owned(),
            ));
        }
        let mut frame = before.clone();
        before_graph.apply_edits(&mut frame, &step.edits)?;
        frame
    };

    // Both authoring routes now have the same persistent IDs and final graph.
    let after_graph = Graph::new(&after)?;
    chemistry::validate_transition(&before_graph, &after_graph)?;
    validate_step_highlights(&before_graph, &after_graph, step)?;
    let orders = after_graph.bond_orders;
    let changes = StepChanges::between(before, &after);
    let chemical_step = !step.edits.is_empty() || !changes.is_empty();
    step.animation.resolve_default_style(chemical_step);
    if step.to.is_some() {
        super::stereo::inherit_unchanged(before, &mut after, &changes);
    } else {
        if !before.stereo.is_empty() && !changes.is_empty() {
            super::stereo::discard_changed(&mut after, &changes);
        }
        resolve_motion_fragments(before, &after, step)?;
        motion::apply(&mut after, step, 1.0)?;
    }
    after.at_ms = at_ms;
    after.molecule_names.clone_from(
        step.molecule_names
            .as_ref()
            .unwrap_or(&before.molecule_names),
    );
    arrows::validate_arrows(before, chemical_step.then_some(&after), &step.arrows)?;
    arrows::consume_spent_marks(&mut after, step);
    chemistry::validate_marks(&after.atoms, &orders)?;
    frames::update_bounds(&mut after)?;
    limits::add_endpoint(&after, context.cached_facts)?;
    Ok((after, changes))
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

fn mapped_target(
    before_graph: &Graph<'_>,
    step: &ReactionStep,
    target_source: &StructureSource,
    context: &mut PreparationContext<'_, '_, '_, '_>,
) -> Result<ReactionFrame, ReactionError> {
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
    let before = before_graph.frame;
    let mut target = mapping::normalize_target(before, source.frame, &step.atom_map)?;
    mapping::align_aromatic_orders(before_graph, &mut target, &source.aromatic);
    if matches!(target_source, StructureSource::Smiles { .. }) {
        trajectory::register_smiles(before, &mut target)?;
    }
    Ok(target)
}

fn validate_step_highlights(
    before_graph: &Graph<'_>,
    after_graph: &Graph<'_>,
    step: &ReactionStep,
) -> Result<(), ReactionError> {
    for highlight in &step.highlights {
        match highlight {
            Highlight::Atom { atom, .. } | Highlight::Region { atom, .. } => {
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
        Highlight::Region { offsets, color, .. } => {
            if !(3..=32).contains(&offsets.len()) {
                return Err(ReactionError::Invalid(
                    "highlight region needs 3 to 32 vertices".into(),
                ));
            }
            color
        }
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
            Highlight::Atom { atom, .. } | Highlight::Region { atom, .. } => {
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
