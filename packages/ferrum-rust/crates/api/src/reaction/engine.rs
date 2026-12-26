//! Admission and immutable endpoint construction for reaction animations.

mod chemistry;
mod graph;
mod limits;

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use ferrum_document_projection::Rgb24V1;

use super::{
    BondRef, Highlight, PreparedReaction, ReactionDocument, ReactionError, ReactionFrame,
    ReactionStep, arrows, export, frames, input,
};
pub(super) use chemistry::nonbonding_electrons;
pub(super) use graph::Graph;
pub(super) use limits::{animation_timestamps, validate_render_frame};

/// Validate an authored reaction and prepare its initial and post-step endpoints.
///
/// Each step resolves all edits against its starting graph, validates the resulting
/// graph, then records its endpoint. Step annotations are sampled separately.
///
/// # Errors
///
/// Returns [`ReactionError::Invalid`] for unsupported input, timing, or state changes.
/// Returns [`ReactionError::Render`] if a fixed hydrogen label side cannot be
/// assigned across the endpoints.
pub fn prepare_reaction(mut input: ReactionDocument) -> Result<PreparedReaction, ReactionError> {
    let step_times = limits::validate_document(&input)?;
    validate_colors(&mut input)?;

    let initial = input::initial_frame(&input)?;
    let mut cached_facts = 0;
    limits::add_endpoint(&initial, &mut cached_facts)?;
    chemistry::validate_initial(&Graph::new(&initial)?)?;

    let mut endpoints = vec![initial];
    for (index, (step, at_ms)) in input.steps.iter().zip(&step_times[1..]).enumerate() {
        let before = &endpoints[index];
        let after =
            prepare_step(before, step, *at_ms, &mut cached_facts).map_err(|error| match error {
                ReactionError::Invalid(detail) => {
                    ReactionError::Invalid(format!("step {}: {detail}", index + 1))
                }
                other => other,
            })?;
        endpoints.push(after);
    }

    validate_global_highlights(&endpoints, &input.highlights)?;
    frames::assign_hydrogen_sides(&mut endpoints)?;
    Ok(PreparedReaction { input, endpoints })
}

/// Admit the native render plan at every distinct pose of the animation playback.
///
/// Playback includes regular sample times, exact step boundaries, and the final
/// hold pose. Consecutive samples within a step without motion share one pose.
///
/// # Errors
/// Returns a contextual error if a sampled state cannot be rendered.
pub fn validate_reaction(plan: &PreparedReaction) -> Result<(), ReactionError> {
    let mut previous_index = None;
    for at_ms in animation_timestamps(plan) {
        let index = plan
            .endpoints()
            .partition_point(|frame| frame.at_ms <= at_ms)
            - 1;
        let step = plan.input().steps.get(index);
        if previous_index == Some(index) && step.is_none_or(|step| step.motions.is_empty()) {
            continue;
        }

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
        previous_index = Some(index);
    }
    Ok(())
}

fn prepare_step(
    before: &ReactionFrame,
    step: &ReactionStep,
    at_ms: u32,
    cached_facts: &mut usize,
) -> Result<ReactionFrame, ReactionError> {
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
    let after_graph = Graph::new(&after)?;
    chemistry::validate_transition(&before_graph, &after_graph)?;
    let after_bond_orders = after_graph.bond_orders;
    frames::apply_motion(&mut after, step, 1.0)?;
    after.at_ms = at_ms;
    arrows::validate_arrows(before, &after, step)?;
    arrows::consume_spent_marks(&mut after, step);
    chemistry::validate_marks(&after.atoms, &after_bond_orders)?;
    frames::update_bounds(&mut after)?;
    limits::add_endpoint(&after, cached_facts)?;
    Ok(after)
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
        .map(|bond| graph::bond_key(&bond.bond))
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
                let key = graph::bond_key(bond);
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
