//! Deterministic temporal choreography for chemical bond changes.
//!
//! Fragment motion and stroke splitting share one clock. The renderer clips
//! the resulting strokes against the glyphs at each sampled pose.

use super::{
    AccentPhase, AnimationStyle, BondAccent, ReactionBondChange, ReactionStep, types::PreparedStep,
};

/// Follow the visible stroke, including early release and delayed arrival on
/// routed hydrogen paths. Leave time for the glint to clear before the hold.
#[derive(Clone, Copy)]
pub(super) struct AccentTiming {
    start: u32,
    pub(super) impact: u32,
    end: u32,
}

impl AccentTiming {
    pub(super) fn new(
        step: &ReactionStep,
        change: &ReactionBondChange,
        stroke: u32,
        has_cleavage: bool,
    ) -> Option<Self> {
        if step.animation.style != AnimationStyle::Energetic || step.animation.intensity == 0.0 {
            return None;
        }
        let tail = step.duration_ms - stroke;
        match (change.before, change.after) {
            (Some(_), None) if stroke > 0 => Some(Self {
                start: stroke,
                impact: stroke,
                end: stroke + tail.min(220),
            }),
            (None, Some(_)) if tail >= 3 => {
                let impact = step.duration_ms - tail / 3;
                // Let the helix draw separate reactants together. During an
                // exchange, wait for release before indicating the new partner.
                let approach = if has_cleavage {
                    step.commit_ms()
                } else {
                    stroke / 3
                };
                Some(Self {
                    start: approach.max(impact.saturating_sub(1000)),
                    impact,
                    end: impact + (tail / 3).min(180),
                })
            }
            _ => None,
        }
    }

    pub(super) fn sample(
        self,
        step: &ReactionStep,
        change: &ReactionBondChange,
        elapsed: u32,
    ) -> Option<BondAccent> {
        if !(self.start..self.end).contains(&elapsed)
            || (elapsed == self.start && elapsed < self.impact)
        {
            return None;
        }
        let (phase, start, end) = if elapsed < self.impact {
            (AccentPhase::Gather, self.start, self.impact)
        } else if change.after.is_none() {
            (AccentPhase::Burst, self.impact, self.end)
        } else {
            (AccentPhase::Snap, self.impact, self.end)
        };
        Some(BondAccent {
            bond: change.bond.clone(),
            phase,
            progress: f64::from(elapsed - start) / f64::from(end - start),
            intensity: step.animation.intensity,
        })
    }
}

/// Keep the impact and its follow-through visible even between slow frame ticks.
pub(super) fn accent_landmarks<'a>(
    step: &'a ReactionStep,
    prepared: &'a PreparedStep,
) -> impl Iterator<Item = u32> + 'a {
    let has_cleavage = prepared
        .changes
        .bonds
        .iter()
        .any(|change| change.after.is_none());
    prepared
        .changes
        .bonds
        .iter()
        .filter_map(move |change| {
            let stroke =
                prepared
                    .trajectory
                    .stroke_time(step, &change.bond, change.before.is_none());
            AccentTiming::new(step, change, stroke, has_cleavage)
        })
        .flat_map(|timing| {
            let lead = timing.impact - timing.start;
            let tail = timing.end - timing.impact;
            [
                timing.start,
                timing.start + lead / 4,
                timing.start + lead / 2,
                timing.start + lead * 3 / 4,
                timing.start + lead * 9 / 10,
                timing.impact,
                timing.impact + tail / 4,
                timing.impact + tail * 2 / 3,
                timing.end,
            ]
        })
}

/// Milliseconds relative to the step start. Keep the stroke whole through
/// the hold and the first half of the push, while the clipped bond may
/// still be too short to fit two round ends and a visible center gap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct BreakTiming {
    pub(super) compressed: u32,
    pub(super) release: u32,
    pub(super) peak: u32,
    pub(super) settled: u32,
}

impl BreakTiming {
    pub(super) fn new(commit: u32, duration: u32) -> Self {
        let release = commit - commit / 4;
        let tail = duration - commit;
        Self {
            compressed: release - release / 5,
            release,
            peak: commit + (commit / 10).min(tail / 4),
            settled: commit + tail.min(commit),
        }
    }

    pub(super) fn split_start(commit: u32) -> u32 {
        commit - commit / 8
    }

    fn add_samples(self, times: &mut Vec<u32>, commit: u32) {
        times.extend([
            self.compressed,
            self.release,
            Self::split_start(commit),
            Self::split_start(commit) + (commit - Self::split_start(commit)) / 2,
            self.peak,
            self.settled,
        ]);
    }
}

pub(super) fn ramp(elapsed: u32, start: u32, end: u32) -> f64 {
    let t = f64::from(elapsed.saturating_sub(start)) / f64::from((end - start).max(1));
    smoothstep(t.min(1.0))
}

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
        BreakTiming::new(commit, duration).add_samples(&mut times, commit);
        if step.to.is_some() {
            let (release, _) = transfer_window(step);
            BreakTiming::new(release, duration).add_samples(&mut times, release);
        }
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
    if style == AnimationStyle::Energetic {
        return ramp(elapsed_ms, BreakTiming::split_start(commit_ms), commit_ms);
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
                450,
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
        let samples = landmarks(&reaction_step);
        let timing = BreakTiming::new(500, 1000);
        assert!(samples.contains(&timing.compressed) && samples.contains(&timing.release));
        assert!(samples.iter().any(|&ms| ms > timing.release && ms < 500));
        assert!(samples.contains(&timing.peak) && samples.contains(&timing.settled));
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
