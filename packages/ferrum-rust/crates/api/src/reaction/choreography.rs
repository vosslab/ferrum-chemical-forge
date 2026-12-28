//! Deterministic temporal choreography for chemical bond changes.
//!
//! Fragment motion and stroke splitting share one clock. The renderer clips
//! the resulting strokes against the glyphs at each sampled pose.

use std::collections::BTreeSet;

use super::{
    AccentPhase, AnimationStyle, BlastStyle, BondAccent, BondRef, ReactionBondChange,
    ReactionFrame, ReactionStep, trajectory::Trajectory,
};

/// Follow the visible stroke, including early release and delayed arrival on
/// routed hydrogen paths. Leave time for the glint to clear before the hold.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct AccentTiming {
    start: u32,
    pub(super) impact: u32,
    end: u32,
    impact_phase: AccentPhase,
    blast: BlastStyle,
}

impl AccentTiming {
    fn new(
        step: &ReactionStep,
        change: &ReactionBondChange,
        stroke: u32,
        approach: u32,
        blast: BlastStyle,
    ) -> Option<Self> {
        if step.animation.style != AnimationStyle::Energetic || step.animation.intensity == 0.0 {
            return None;
        }
        let tail = step.duration_ms - stroke;
        match (change.before, change.after) {
            (Some(_), None) if stroke > 0 => Some(Self {
                start: if blast == BlastStyle::Burst {
                    stroke
                } else {
                    BreakTiming::split_start(stroke)
                },
                impact: stroke,
                end: stroke + break_tail(step, stroke, blast),
                impact_phase: AccentPhase::Burst,
                blast,
            }),
            (None, Some(_)) if tail >= 3 => {
                let impact = step.duration_ms - tail / 3;
                Some(Self {
                    start: approach.max(impact.saturating_sub(1000)).min(impact - 1),
                    impact,
                    end: impact + (tail / 3).min(180),
                    impact_phase: AccentPhase::Snap,
                    blast,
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
        let intensity = step.animation.intensity;
        let (phase, progress, intensity) = if elapsed >= self.impact {
            (
                self.impact_phase,
                f64::from(elapsed - self.impact) / f64::from(self.end - self.impact),
                intensity,
            )
        } else if self.impact_phase == AccentPhase::Burst {
            // Grow the opening flash with the same easing as the center gap.
            let split = ramp(elapsed, self.start, self.impact);
            (AccentPhase::Burst, 0.0, intensity * split)
        } else {
            (
                AccentPhase::Gather,
                f64::from(elapsed - self.start) / f64::from(self.impact - self.start),
                intensity,
            )
        };
        Some(BondAccent {
            bond: change.bond.clone(),
            phase,
            blast: self.blast,
            progress,
            intensity,
        })
    }

    pub(super) fn dramatic_release(self) -> Option<u32> {
        (self.blast != BlastStyle::Burst && self.impact_phase == AccentPhase::Burst)
            .then_some(self.impact)
    }
}

/// Find the primary break or join, favoring non-hydrogen bonds and then stable atom order.
pub(super) fn primary_bond<'a>(
    before: &ReactionFrame,
    changes: &'a [ReactionBondChange],
    forming: bool,
) -> Option<&'a BondRef> {
    let hydrogens: BTreeSet<_> = before
        .atoms
        .iter()
        .filter(|atom| atom.element == "H")
        .map(|atom| &atom.id)
        .collect();
    changes
        .iter()
        .filter(|change| {
            if forming {
                change.before.is_none()
            } else {
                change.after.is_none()
            }
        })
        .map(|change| &change.bond)
        .min_by_key(|bond| {
            let has_hydrogen = hydrogens.contains(&bond.a) || hydrogens.contains(&bond.b);
            (has_hydrogen, bond.key())
        })
}

/// Time each cue against the native stroke, with a shared focus for export and sampling.
pub(super) fn prepare_accents(
    before: &ReactionFrame,
    step: &ReactionStep,
    changes: &[ReactionBondChange],
    trajectory: &Trajectory,
) -> Vec<Option<AccentTiming>> {
    let has_cleavage = changes.iter().any(|change| change.after.is_none());
    let (primary_break, primary_join) = if step.animation.uses_dramatic_blast() {
        (
            primary_bond(before, changes, false),
            primary_bond(before, changes, true),
        )
    } else {
        (None, None)
    };
    let peak_end = primary_break.map_or(0, |bond| {
        let release = trajectory.stroke_time(step, bond, false);
        // Both dramatic styles put their opening flash in the first fifth.
        release + break_tail(step, release, step.animation.blast).div_ceil(5)
    });
    changes
        .iter()
        .map(|change| {
            let forming = change.before.is_none();
            let stroke = trajectory.stroke_time(step, &change.bond, forming);
            let (blast, delay) = if Some(&change.bond) == primary_join {
                (step.animation.blast, peak_end)
            } else if Some(&change.bond) == primary_break {
                (step.animation.blast, 0)
            } else {
                (BlastStyle::Burst, 0)
            };
            // Separate reactants can gather early. An exchange waits for commit,
            // and the prominent helix also gives the opening flash time to clear.
            let approach = if has_cleavage {
                step.commit_ms()
            } else {
                stroke / 3
            };
            AccentTiming::new(step, change, stroke, approach.max(delay), blast)
        })
        .collect()
}

fn break_tail(step: &ReactionStep, release: u32, blast: BlastStyle) -> u32 {
    const BURST_TAIL_MS: u32 = 220;
    const DRAMATIC_EXTENSION_MS: u32 = 480;
    let extension = if blast == BlastStyle::Burst {
        0
    } else {
        (f64::from(DRAMATIC_EXTENSION_MS) * step.animation.intensity).round() as u32
    };
    (step.duration_ms - release).min(BURST_TAIL_MS + extension)
}

/// Offer optional sample-time candidates around an accent's impact and follow-through.
pub(super) fn accent_landmarks(accents: &[Option<AccentTiming>]) -> impl Iterator<Item = u32> + '_ {
    accents.iter().flatten().flat_map(|timing| {
        let lead = timing.impact - timing.start;
        let tail = timing.end - timing.impact;
        [
            timing.impact,
            timing.start,
            timing.start + lead / 4,
            timing.start + lead / 2,
            timing.start + lead * 3 / 4,
            timing.start + lead * 9 / 10,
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
            self.peak,
            self.compressed,
            self.release,
            Self::split_start(commit),
            Self::split_start(commit) + (commit - Self::split_start(commit)) / 2,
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

/// Return optional transition samples, offering energetic peaks first.
#[must_use]
pub(super) fn landmarks(step: &ReactionStep) -> Vec<u32> {
    if (step.to.is_none() && step.edits.is_empty())
        || step.animation.style == AnimationStyle::Instant
    {
        return Vec::new();
    }
    let duration = step.duration_ms;
    let commit = step.commit_ms();
    let mut times = Vec::new();
    if step.animation.style == AnimationStyle::Energetic {
        BreakTiming::new(commit, duration).add_samples(&mut times, commit);
        if step.to.is_some() {
            let (release, _) = transfer_window(step);
            BreakTiming::new(release, duration).add_samples(&mut times, release);
        }
    }

    // Offer partial states on both sides of the commit at low frame rates.
    let tail = duration - commit;
    add_interior_landmark(&mut times, commit / 2, duration);
    add_interior_landmark(&mut times, commit + tail / 2, duration);
    if step.to.is_some() {
        let (release, arrival) = transfer_window(step);
        add_interior_landmark(&mut times, release / 2, duration);
        add_interior_landmark(&mut times, arrival + (duration - arrival) / 2, duration);
    }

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
                commit_ms,
                ..Animation::default()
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
        assert!(landmarks(&reaction_step).is_empty());
    }

    #[test]
    fn smooth_chemistry_keeps_partial_strokes_visible_at_low_frame_rates() {
        let mut reaction_step = step(AnimationStyle::Smooth, 100, Some(20));
        reaction_step.edits.push(Edit::SetCharge {
            atom: AtomId("a".to_owned()),
            charge: 1,
        });
        assert_eq!(landmarks(&reaction_step), [10, 60]);
    }

    #[test]
    fn instant_chemistry_has_no_intermediate_choreography_pose() {
        let mut reaction_step = step(AnimationStyle::Instant, 1000, Some(1000));
        reaction_step.edits.push(Edit::SetCharge {
            atom: AtomId("a".to_owned()),
            charge: 1,
        });
        assert!(landmarks(&reaction_step).is_empty());
    }
}
