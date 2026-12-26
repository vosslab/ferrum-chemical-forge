//! Admission limits for timeline storage and sampled output.

use std::collections::BTreeSet;

use super::super::{
    Motion, PreparedReaction, REACTION_SCHEMA_V1, ReactionCanvas, ReactionDocument, ReactionError,
    ReactionFrame, ReactionStep,
};

const MAX_DOCUMENT_BYTES: usize = 1_048_576;
const MAX_DIMENSION: u32 = 4096;
const MAX_FPS: u32 = 60;
const MAX_END_HOLD_MS: u32 = 60_000;
const MAX_STEPS: usize = 512;
const MAX_FRAMES: u64 = 3600;
const MAX_RENDER_PIXELS: u64 = 512_000_000;
const MAX_ATOMS: usize = 1024;
const MAX_BONDS: usize = 3 * MAX_ATOMS;
const MAX_ANNOTATIONS: usize = 256;
const MAX_ENDPOINT_FACTS: usize = 65_536;

pub(super) fn validate_document(input: &ReactionDocument) -> Result<Vec<u32>, ReactionError> {
    if input.schema != REACTION_SCHEMA_V1 {
        return Err(ReactionError::Invalid(format!(
            "schema must be {REACTION_SCHEMA_V1}"
        )));
    }
    if input.document.len() > MAX_DOCUMENT_BYTES {
        return Err(ReactionError::Invalid(format!(
            "CDML source exceeds {MAX_DOCUMENT_BYTES} bytes"
        )));
    }
    validate_canvas(&input.canvas)?;
    let fps = input.timing.fps;
    let hold = input.timing.end_hold_ms;
    if !(1..=MAX_FPS).contains(&fps) {
        return Err(ReactionError::Invalid(format!(
            "frame rate must be in 1..={MAX_FPS} fps"
        )));
    }
    if !(1..=MAX_END_HOLD_MS).contains(&hold) {
        return Err(ReactionError::Invalid(format!(
            "final hold must be in 1..={MAX_END_HOLD_MS} ms"
        )));
    }
    if input.steps.len() > MAX_STEPS || input.highlights.len() > MAX_ANNOTATIONS {
        return Err(ReactionError::Invalid(format!(
            "reaction exceeds {MAX_STEPS} steps or {MAX_ANNOTATIONS} global highlights"
        )));
    }

    let mut times = vec![0];
    let mut end = 0_u32;
    for (index, step) in input.steps.iter().enumerate() {
        validate_step_size(step, index + 1)?;
        end = end.checked_add(step.duration_ms).ok_or_else(|| {
            ReactionError::Invalid(format!("step {} overflows the timeline", index + 1))
        })?;
        times.push(end);
    }
    end.checked_add(hold)
        .ok_or_else(|| ReactionError::Invalid("final hold overflows the timeline".into()))?;

    let regular_count = regular_count(end, fps);
    // The last endpoint is an additional frame start, even when it lies on the sample grid.
    if regular_count >= MAX_FRAMES {
        return Err(frame_limit_error());
    }
    let frame_count = sample_times(times.iter().copied(), regular_count, fps).len() as u64;
    if frame_count > MAX_FRAMES {
        return Err(frame_limit_error());
    }
    if frame_count * u64::from(input.canvas.width) * u64::from(input.canvas.height)
        > MAX_RENDER_PIXELS
    {
        return Err(ReactionError::Invalid(format!(
            "animation samples exceed {MAX_RENDER_PIXELS} total canvas pixels"
        )));
    }
    Ok(times)
}

fn validate_canvas(canvas: &ReactionCanvas) -> Result<(), ReactionError> {
    if (1..=MAX_DIMENSION).contains(&canvas.width) && (1..=MAX_DIMENSION).contains(&canvas.height) {
        return Ok(());
    }
    Err(ReactionError::Invalid(format!(
        "canvas dimensions must be in 1..={MAX_DIMENSION}"
    )))
}

fn validate_step_size(step: &ReactionStep, step_number: usize) -> Result<(), ReactionError> {
    if step.duration_ms == 0 {
        return Err(ReactionError::Invalid(format!(
            "step {step_number} duration must be positive"
        )));
    }
    if step.edits.len() > MAX_ATOMS + MAX_BONDS
        || step.motions.len() > MAX_ATOMS
        || step.highlights.len() > MAX_ANNOTATIONS
        || step.arrows.len() > MAX_ANNOTATIONS
    {
        return Err(ReactionError::Invalid(format!(
            "step {step_number} exceeds edit, motion, or annotation limits"
        )));
    }
    let moved_atoms: usize = step
        .motions
        .iter()
        .map(|motion| match motion {
            Motion::MoveAtom { .. } => 1,
            Motion::TranslateGroup { atoms, .. } | Motion::RotateGroup { atoms, .. } => atoms.len(),
        })
        .sum();
    if moved_atoms > MAX_ATOMS {
        return Err(ReactionError::Invalid(format!(
            "step {step_number} exceeds {MAX_ATOMS} motion targets"
        )));
    }
    Ok(())
}

pub(super) fn add_endpoint(
    frame: &ReactionFrame,
    cached_facts: &mut usize,
) -> Result<(), ReactionError> {
    let size = endpoint_size(frame)?;
    if *cached_facts + size > MAX_ENDPOINT_FACTS {
        return Err(ReactionError::Invalid(format!(
            "reaction exceeds {MAX_ENDPOINT_FACTS} cached atom, bond, and mark facts"
        )));
    }
    *cached_facts += size;
    Ok(())
}

pub(in crate::reaction) fn validate_render_frame(
    frame: &ReactionFrame,
) -> Result<(), ReactionError> {
    validate_canvas(&frame.canvas)?;
    if endpoint_size(frame)? > MAX_ENDPOINT_FACTS
        || frame.highlights.len() > 2 * MAX_ANNOTATIONS
        || frame.arrows.len() > MAX_ANNOTATIONS
    {
        return Err(ReactionError::Invalid(
            "frame exceeds geometry or annotation limits".into(),
        ));
    }
    Ok(())
}

fn endpoint_size(frame: &ReactionFrame) -> Result<usize, ReactionError> {
    if frame.atoms.is_empty() || frame.atoms.len() > MAX_ATOMS || frame.bonds.len() > MAX_BONDS {
        return Err(ReactionError::Invalid(format!(
            "reaction must contain 1..={MAX_ATOMS} atoms and at most {MAX_BONDS} bonds"
        )));
    }
    let marks: usize = frame.atoms.iter().map(|atom| atom.marks.len()).sum();
    Ok(frame.atoms.len() + frame.bonds.len() + marks)
}

pub(in crate::reaction) fn animation_timestamps(prepared: &PreparedReaction) -> Vec<u32> {
    let fps = prepared.input.timing.fps;
    let endpoint_times = prepared.endpoints.iter().map(|frame| frame.at_ms);
    let end = prepared.endpoints.last().map_or(0, |frame| frame.at_ms);
    sample_times(endpoint_times, regular_count(end, fps), fps)
        .into_iter()
        .collect()
}

fn regular_count(end: u32, fps: u32) -> u64 {
    (u64::from(end) * u64::from(fps)).div_ceil(1000)
}

fn sample_times(
    endpoint_times: impl Iterator<Item = u32>,
    regular_count: u64,
    fps: u32,
) -> BTreeSet<u32> {
    let regular_times = (0..regular_count).map(|index| (index * 1000 / u64::from(fps)) as u32);
    regular_times.chain(endpoint_times).collect()
}

fn frame_limit_error() -> ReactionError {
    ReactionError::Invalid(format!("animation exceeds {MAX_FRAMES} sampled frames"))
}
