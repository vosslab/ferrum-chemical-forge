//! Deterministic temporal choreography for chemical bond changes.
//!
//! The renderer owns visible stroke clipping. This module owns only the scalar
//! progress supplied for a change, so a temporary center gap can never move a
//! bond endpoint away from its atom glyph.

use super::{AnimationStyle, ReactionStep};

// The damped recoil in `effects` reaches its first visible overshoot about
// 3.9% of the time after a chemistry commit. Keep this integer ratio here so
// timeline sampling can preserve that motion without sharing effect internals.
const RECOIL_PEAK_THOUSANDTHS: u32 = 39;

/// Leave the middle of the step for transit. The two outer intervals scale
/// with the authored chemical commit so release and arrival stay on its sides.
pub(super) fn transfer_window(step: &ReactionStep) -> (u32, u32) {
    let commit = step.commit_ms();
    (
        commit / 3,
        step.duration_ms - (step.duration_ms - commit) / 3,
    )
}

/// Return every transition landmark that must survive regular frame sampling.
///
/// The sequence includes the chemical commit, the energetic tension peak, and
/// the settling point. Endpoints are included so callers can union this result
/// with the ordinary frame grid without special cases.
#[must_use]
pub(super) fn landmarks(step: &ReactionStep) -> Vec<u32> {
    let duration = step.duration_ms;
    if step.to.is_none() && step.edits.is_empty() {
        return vec![0, duration];
    }
    if step.animation.style == AnimationStyle::Instant {
        return vec![0, duration];
    }
    let commit = step.commit_ms();
    let tail = duration.saturating_sub(commit);
    let mut times = vec![0, commit, duration];

    // Both stroke halves need an observable partial state even when the frame
    // cadence skips the middle of either side of the commit. These landmarks
    // are independent of rendering resolution and keep the fact timeline and
    // its encoded WebP in agreement.
    add_interior_landmark(&mut times, commit / 2, duration);
    add_interior_landmark(&mut times, commit + tail / 2, duration);
    if step.to.is_some() {
        let (release, arrival) = transfer_window(step);
        add_interior_landmark(&mut times, release / 2, duration);
        add_interior_landmark(&mut times, arrival + (duration - arrival) / 2, duration);
    }

    if step.animation.style == AnimationStyle::Energetic {
        // Tension rises before the split. The renderer supplies glyph clipping,
        // while this landmark supplies a reliably sampled anticipation pose.
        add_interior_landmark(&mut times, commit.saturating_mul(3) / 5, duration);

        // `effects::damped` has its first recoil peak just after the commit.
        // Sampling it explicitly prevents a low-FPS export from skipping the
        // most energetic visible movement.
        add_interior_landmark(
            &mut times,
            commit + tail.saturating_mul(RECOIL_PEAK_THOUSANDTHS) / 1000,
            duration,
        );
    }
    times.sort_unstable();
    times.dedup();
    times
}

fn add_interior_landmark(times: &mut Vec<u32>, at_ms: u32, duration_ms: u32) {
    if at_ms > 0 && at_ms < duration_ms {
        times.push(at_ms);
    }
}

/// Return the visible change fraction for a bond transition at `elapsed_ms`.
///
/// A breaking bond is fully drawn at zero and absent at one. A forming bond is
/// absent at zero and fully drawn at one. A bond-order transition uses the same
/// scalar for its added and removed native lanes.
#[must_use]
pub(super) fn transition_progress(
    style: AnimationStyle,
    elapsed_ms: u32,
    duration_ms: u32,
    commit_ms: u32,
    from_order: u8,
    to_order: u8,
) -> f64 {
    if duration_ms == 0 || style == AnimationStyle::Instant {
        return f64::from(elapsed_ms >= commit_ms);
    }
    let elapsed = elapsed_ms.min(duration_ms);
    match (from_order == 0, to_order == 0) {
        (false, true) => finish_before_commit(style, elapsed, commit_ms),
        (true, false) => begin_after_commit(style, elapsed, duration_ms, commit_ms),
        (false, false) => ease(style, f64::from(elapsed) / f64::from(duration_ms)),
        (true, true) => 1.0,
    }
}

fn finish_before_commit(style: AnimationStyle, elapsed_ms: u32, commit_ms: u32) -> f64 {
    if elapsed_ms >= commit_ms || commit_ms == 0 {
        return 1.0;
    }
    ease(style, f64::from(elapsed_ms) / f64::from(commit_ms))
}

fn begin_after_commit(
    style: AnimationStyle,
    elapsed_ms: u32,
    duration_ms: u32,
    commit_ms: u32,
) -> f64 {
    if elapsed_ms <= commit_ms {
        return 0.0;
    }
    let available = duration_ms.saturating_sub(commit_ms);
    if available == 0 {
        return 1.0;
    }
    ease(
        style,
        f64::from(elapsed_ms - commit_ms) / f64::from(available),
    )
}

fn ease(style: AnimationStyle, progress: f64) -> f64 {
    let progress = progress.clamp(0.0, 1.0);
    match style {
        AnimationStyle::Auto | AnimationStyle::Smooth => smoothstep(progress),
        AnimationStyle::Instant => f64::from(progress == 1.0),
        AnimationStyle::Energetic => {
            // Smoothstep preserves exact end states. Its steeper central slope
            // makes the split and join readable at lecture playback speed.
            smoothstep(smoothstep(progress))
        }
    }
}

fn smoothstep(progress: f64) -> f64 {
    progress * progress * (3.0 - 2.0 * progress)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reaction::{Animation, AtomId, Edit, ReactionStep};

    fn step(style: AnimationStyle, duration_ms: u32, commit_ms: Option<u32>) -> ReactionStep {
        ReactionStep {
            duration_ms,
            animation: Animation {
                style,
                intensity: 1.0,
                commit_ms,
            },
            ..ReactionStep::default()
        }
    }

    #[test]
    fn breaking_stroke_completes_at_the_chemical_commit() {
        let reaction_step = step(AnimationStyle::Energetic, 1000, Some(500));
        assert_eq!(
            transition_progress(
                reaction_step.animation.style,
                0,
                reaction_step.duration_ms,
                reaction_step.commit_ms(),
                1,
                0,
            ),
            0.0
        );
        assert!(
            transition_progress(
                reaction_step.animation.style,
                250,
                reaction_step.duration_ms,
                reaction_step.commit_ms(),
                1,
                0,
            ) > 0.0
        );
        assert_eq!(
            transition_progress(
                reaction_step.animation.style,
                500,
                reaction_step.duration_ms,
                reaction_step.commit_ms(),
                1,
                0,
            ),
            1.0
        );
    }

    #[test]
    fn forming_stroke_starts_at_the_chemical_commit() {
        let reaction_step = step(AnimationStyle::Energetic, 1000, Some(500));
        assert_eq!(
            transition_progress(
                reaction_step.animation.style,
                500,
                reaction_step.duration_ms,
                reaction_step.commit_ms(),
                0,
                1,
            ),
            0.0
        );
        assert_eq!(
            transition_progress(
                reaction_step.animation.style,
                1000,
                reaction_step.duration_ms,
                reaction_step.commit_ms(),
                0,
                1,
            ),
            1.0
        );
    }

    #[test]
    fn energetic_landmarks_include_peak_and_settle() {
        let mut reaction_step = step(AnimationStyle::Energetic, 1000, Some(500));
        reaction_step.edits.push(Edit::SetCharge {
            atom: AtomId("a".to_owned()),
            charge: 1,
        });
        assert_eq!(
            landmarks(&reaction_step),
            [0, 250, 300, 500, 519, 750, 1000]
        );
    }

    #[test]
    fn pose_only_step_uses_the_regular_sampling_cadence() {
        let reaction_step = step(AnimationStyle::Energetic, 1000, None);
        assert_eq!(landmarks(&reaction_step), [0, 1000]);
    }

    #[test]
    fn smooth_chemistry_keeps_partial_strokes_visible_at_low_frame_rates() {
        let mut reaction_step = step(AnimationStyle::Smooth, 100, Some(20));
        reaction_step.edits.push(Edit::SetCharge {
            atom: AtomId("a".to_owned()),
            charge: 1,
        });
        assert_eq!(landmarks(&reaction_step), [0, 10, 20, 60, 100]);
    }

    #[test]
    fn tiny_intervals_keep_only_distinct_interior_landmarks() {
        let mut reaction_step = step(AnimationStyle::Energetic, 2, Some(1));
        reaction_step.edits.push(Edit::SetCharge {
            atom: AtomId("a".to_owned()),
            charge: 1,
        });
        assert_eq!(landmarks(&reaction_step), [0, 1, 2]);
    }

    #[test]
    fn instant_chemistry_has_no_intermediate_choreography_pose() {
        let mut reaction_step = step(AnimationStyle::Instant, 1000, Some(1000));
        reaction_step.edits.push(Edit::SetCharge {
            atom: AtomId("a".to_owned()),
            charge: 1,
        });
        assert_eq!(landmarks(&reaction_step), [0, 1000]);
    }
}
