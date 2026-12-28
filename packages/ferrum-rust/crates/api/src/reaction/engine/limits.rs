//! Admission limits for timeline storage and sampled output.

use std::collections::BTreeSet;

use super::super::{
    AnimationStyle, Motion, PreparedReaction, REACTION_SCHEMA_V2, ReactionCanvas, ReactionDocument,
    ReactionError, ReactionFrame, ReactionStep,
};

const MAX_DIMENSION: u32 = 4096;
const MAX_FPS: u32 = 60;
const MAX_END_HOLD_MS: u32 = 60_000;
const MAX_STEPS: usize = 512;
pub(in crate::reaction) const MAX_FRAMES: u64 = 3600;
const MAX_RENDER_PIXELS: u64 = 512_000_000;
// Chromium displays WebP frames of 10 ms or less for 100 ms.
const MIN_PLAYBACK_INTERVAL_MS: u32 = 11;
const MAX_ATOMS: usize = 1024;
const MAX_BONDS: usize = 3 * MAX_ATOMS;
const MAX_ANNOTATIONS: usize = 256;
const MAX_ENDPOINT_FACTS: usize = 65_536;

pub(super) fn validate_document(input: &ReactionDocument) -> Result<Vec<u32>, ReactionError> {
    if input.schema != REACTION_SCHEMA_V2 {
        return Err(ReactionError::Invalid(format!(
            "schema must be {REACTION_SCHEMA_V2}"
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
    if input.molecule_names.len() > MAX_ANNOTATIONS {
        return Err(ReactionError::Invalid(format!(
            "reaction exceeds {MAX_ANNOTATIONS} initial molecule names"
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

    // Reject an oversized frame grid before reading structures. The final
    // endpoint starts the hold and lies outside the regular samples.
    validate_output_size(&input.canvas, regular_count(end, fps) + 1)?;
    Ok(times)
}

pub(super) fn validate_output_size(
    canvas: &ReactionCanvas,
    frame_count: u64,
) -> Result<(), ReactionError> {
    if frame_count > MAX_FRAMES {
        return Err(ReactionError::Invalid(format!(
            "animation exceeds {MAX_FRAMES} sampled frames"
        )));
    }
    if frame_count * u64::from(canvas.width) * u64::from(canvas.height) > MAX_RENDER_PIXELS {
        return Err(ReactionError::Invalid(format!(
            "animation samples exceed {MAX_RENDER_PIXELS} total canvas pixels"
        )));
    }
    Ok(())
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
        || step.paths.len() > MAX_ATOMS
        || step.highlights.len() > MAX_ANNOTATIONS
        || step
            .molecule_names
            .as_ref()
            .is_some_and(|names| names.len() > MAX_ANNOTATIONS)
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
            Motion::TranslateGroup { atoms, .. } | Motion::RotateGroup { atoms, .. } => {
                atoms.explicit().map_or(1, |atoms| atoms.len())
            }
        })
        .sum();
    if moved_atoms > MAX_ATOMS {
        return Err(ReactionError::Invalid(format!(
            "step {step_number} exceeds {MAX_ATOMS} motion targets"
        )));
    }
    if !step.animation.intensity.is_finite() || !(0.0..=1.0).contains(&step.animation.intensity) {
        return Err(ReactionError::Invalid(format!(
            "step {step_number} animation intensity must be finite and in 0..=1"
        )));
    }
    if step.animation.style == AnimationStyle::Instant {
        if !step.paths.is_empty() || !step.motions.is_empty() {
            return Err(ReactionError::Invalid(format!(
                "step {step_number} instant choreography cannot contain paths or motions"
            )));
        }
        if step
            .animation
            .commit_ms
            .is_some_and(|commit_ms| commit_ms != step.duration_ms)
        {
            return Err(ReactionError::Invalid(format!(
                "step {step_number} instant choreography commits at the step endpoint"
            )));
        }
    }
    let chemical_transition = step.to.is_some() || !step.edits.is_empty();
    if matches!(
        step.animation.style,
        AnimationStyle::Auto | AnimationStyle::Energetic | AnimationStyle::Smooth
    ) && chemical_transition
        && (step.commit_ms() == 0 || step.commit_ms() >= step.duration_ms)
    {
        return Err(ReactionError::Invalid(format!(
            "step {step_number} chemical commit must be inside an animated transition"
        )));
    }
    if let Some(commit_ms) = step.animation.commit_ms
        && commit_ms > step.duration_ms
    {
        return Err(ReactionError::Invalid(format!(
            "step {step_number} chemical commit must be within its duration"
        )));
    }
    let mut previous_waypoint = BTreeSet::new();
    for path in &step.paths {
        if path.waypoints.is_empty() {
            return Err(ReactionError::Invalid(format!(
                "step {step_number} path for {} has no waypoints",
                path.atom
            )));
        }
        if !previous_waypoint.insert(path.atom.clone()) {
            return Err(ReactionError::Invalid(format!(
                "step {step_number} defines more than one path for {}",
                path.atom
            )));
        }
        let mut previous_ms = None;
        for waypoint in &path.waypoints {
            if waypoint.at_ms == 0
                || waypoint.at_ms >= step.duration_ms
                || !waypoint.x.is_finite()
                || !waypoint.y.is_finite()
            {
                return Err(ReactionError::Invalid(format!(
                    "step {step_number} path for {} has an invalid waypoint",
                    path.atom
                )));
            }
            if previous_ms.is_some_and(|previous| waypoint.at_ms <= previous) {
                return Err(ReactionError::Invalid(format!(
                    "step {step_number} path for {} must have strictly increasing times",
                    path.atom
                )));
            }
            previous_ms = Some(waypoint.at_ms);
        }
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
            "reaction exceeds {MAX_ENDPOINT_FACTS} cached geometry and molecule name facts"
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
        || frame.accents.len() > 2 * MAX_BONDS
        || frame.highlights.len() > 2 * MAX_ANNOTATIONS
        || frame.molecule_names.len() > MAX_ANNOTATIONS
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
    let name_glyphs: usize = frame
        .molecule_names
        .iter()
        .map(|name| name.text.chars().count())
        .sum();
    Ok(frame.atoms.len() + frame.bonds.len() + frame.stereo.len() + marks + name_glyphs)
}

pub(in crate::reaction) fn animation_timestamps(prepared: &PreparedReaction) -> Vec<u32> {
    let fps = prepared.input.timing.fps;
    let end = prepared.endpoints.last().map_or(0, |frame| frame.at_ms);
    let steps = prepared.input.steps.iter().zip(&prepared.endpoints);
    let mut times: BTreeSet<_> = prepared.endpoints.iter().map(|frame| frame.at_ms).collect();

    // Step boundaries, chemistry commits, and authored waypoints are exact.
    for (step, start) in steps.clone() {
        if step.animation.style != AnimationStyle::Instant
            && (step.animation.commit_ms.is_some()
                || step.to.is_some()
                || !step.edits.is_empty()
                || step.molecule_names.is_some())
        {
            times.insert(start.at_ms + step.commit_ms());
        }
        times.extend(step.paths.iter().flat_map(|path| {
            path.waypoints
                .iter()
                .map(|waypoint| start.at_ms + waypoint.at_ms)
        }));
    }

    for index in 0..regular_count(end, fps) {
        let at_ms = (index * 1000 / u64::from(fps)) as u32;
        insert_spaced_sample(&mut times, at_ms);
    }

    for ((step, start), prepared_step) in steps.zip(&prepared.steps) {
        let landmarks = super::super::choreography::landmarks(step)
            .into_iter()
            .chain(super::super::choreography::accent_landmarks(
                step,
                prepared_step,
            ));
        for relative_ms in landmarks {
            insert_spaced_sample(&mut times, start.at_ms + relative_ms);
        }
    }
    times.into_iter().collect()
}

fn insert_spaced_sample(times: &mut BTreeSet<u32>, at_ms: u32) {
    let margin = MIN_PLAYBACK_INTERVAL_MS - 1;
    let nearby = at_ms.saturating_sub(margin)..=at_ms.saturating_add(margin);
    if times.range(nearby).next().is_none() {
        times.insert(at_ms);
    }
}

fn regular_count(end: u32, fps: u32) -> u64 {
    (u64::from(end) * u64::from(fps)).div_ceil(1000)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reaction::{ReactionSources, prepare_reaction};

    fn prepare(json: &str) -> PreparedReaction {
        let input = serde_json::from_str(json).expect("reaction document");
        let read = |name: &str| {
            let cdml = match name {
                "structures/hcl_cleavage.cdml" => include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../../../examples/reactions/structures/hcl_cleavage.cdml"
                )),
                "structures/hcl_cleavage_product.cdml" => include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../../../examples/reactions/structures/hcl_cleavage_product.cdml"
                )),
                _ => return Err(ReactionError::Invalid(format!("unexpected source {name}"))),
            };
            Ok(cdml.to_owned())
        };
        prepare_reaction(input, &ReactionSources::new(&read)).expect("prepared reaction")
    }

    #[test]
    fn clean_sixty_fps_grid_keeps_its_ticks() {
        let plan = prepare(
            r#"{"schema":"ferrum-reaction-v2",
                "initial":{"cdml_file":"structures/hcl_cleavage.cdml"},
                "timing":{"fps":60,"end_hold_ms":20},
                "steps":[{"duration_ms":100}]}"#,
        );
        assert_eq!(plan.sample_times_ms(), [0, 16, 33, 50, 66, 83, 100]);
        assert_eq!(plan.duration_ms(), 120);
    }

    #[test]
    fn molecule_names_follow_the_committed_graph_and_persist_until_replaced() {
        let plan = prepare(
            r#"{"schema":"ferrum-reaction-v2",
                "initial":{"cdml_file":"structures/hcl_cleavage.cdml"},
                "molecule_names":[{"text":"Hydrogen chloride","x":600,"y":500,"size":24}],
                "timing":{"fps":1,"end_hold_ms":25},
                "steps":[
                    {"duration_ms":500,"to":{"cdml_file":"structures/hcl_cleavage_product.cdml"},
                     "animation":{"commit_ms":317},
                     "molecule_names":[{"text":"Chloride","x":700,"y":500,"size":24}]},
                    {"duration_ms":250,"to":{"cdml_file":"structures/hcl_cleavage_product.cdml"}},
                    {"duration_ms":200,"molecule_names":[]}
                ]}"#,
        );
        let sample = |at_ms| crate::reaction::sample_reaction(&plan, at_ms).unwrap();
        let start = sample(316);
        assert_eq!(start.bonds.len(), 1);
        assert_eq!(start.molecule_names[0].text, "Hydrogen chloride");
        assert_eq!(start.molecule_names[0].color, "#172e42");
        for at_ms in [317, 500, 625, 749, 849] {
            let product = sample(at_ms);
            assert!(product.bonds.is_empty());
            assert_eq!(product.molecule_names[0].text, "Chloride");
        }
        assert!(plan.sample_times_ms().contains(&850));
        for at_ms in [850, plan.duration_ms()] {
            let frame = serde_json::to_value(sample(at_ms)).unwrap();
            assert!(frame.get("molecule_names").is_none());
        }
    }

    #[test]
    fn authored_events_can_be_closer_than_automatic_samples() {
        let plan = prepare(
            r#"{"schema":"ferrum-reaction-v2",
                "initial":{"cdml_file":"structures/hcl_cleavage.cdml"},
                "timing":{"fps":60,"end_hold_ms":7},
                "steps":[
                    {"duration_ms":100,"animation":{"commit_ms":35},
                     "paths":[{"atom":"hcl/hydrogen","waypoints":[
                         {"at_ms":17,"x":559,"y":320},
                         {"at_ms":24,"x":561,"y":320}
                     ]}]},
                    {"duration_ms":5}
                ]}"#,
        );
        assert_eq!(
            plan.sample_times_ms(),
            [0, 17, 24, 35, 50, 66, 83, 100, 105]
        );
        assert_eq!(plan.duration_ms(), 112);
    }

    #[test]
    fn slow_cadence_keeps_a_chemical_commit_and_energetic_peak() {
        let plan = prepare(
            r#"{"schema":"ferrum-reaction-v2",
                "initial":{"cdml_file":"structures/hcl_cleavage.cdml"},
                "timing":{"fps":1,"end_hold_ms":120},
                "steps":[{"duration_ms":1500,
                          "to":{"cdml_file":"structures/hcl_cleavage_product.cdml"},
                          "animation":{"style":"energetic","intensity":0.8}}]}"#,
        );
        let times = plan.sample_times_ms();
        for required in [0, 750, 825, 1000, 1500] {
            assert!(
                times.contains(&required),
                "missing {required} ms in {times:?}"
            );
        }
        assert!(
            times.windows(2).all(|times| times[1] - times[0] >= 11),
            "{times:?}"
        );
    }
}
