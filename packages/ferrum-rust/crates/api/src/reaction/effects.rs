//! Pose-to-pose choreography for conserved fragments. Prepare extrema
//! once in drawing coordinates, then sample rigid offsets, never glyphs.

use super::{
    AnimationStyle, AtomId, Point, ReactionBondChange, ReactionFrame, ReactionStep,
    choreography::{BreakTiming, ramp},
    trajectory::Trajectory,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Poses {
    Hold {
        timing: BreakTiming,
    },
    Depart {
        timing: BreakTiming,
        extended_by: u32,
        compressed: Point,
        extended: Point,
        follow: Point,
    },
    Join {
        contact: Point,
        commit: u32,
    },
}

impl Poses {
    pub(super) fn progress(self, elapsed: u32, duration: u32) -> f64 {
        match self {
            Self::Hold { timing } | Self::Depart { timing, .. } => {
                ramp(elapsed, timing.release, duration)
            }
            Self::Join { .. } => f64::from(elapsed) / f64::from(duration),
        }
    }

    pub(super) fn offset(self, elapsed: u32, duration: u32) -> Point {
        let rest = Point { x: 0.0, y: 0.0 };
        match self {
            Self::Hold { .. } => rest,
            Self::Depart {
                timing,
                extended_by,
                compressed,
                extended,
                follow,
            } => {
                if elapsed <= timing.release {
                    between(rest, compressed, ramp(elapsed, 0, timing.compressed))
                } else if elapsed < timing.peak {
                    between(
                        compressed,
                        extended,
                        ramp(elapsed, timing.release, extended_by),
                    )
                } else {
                    // A quadratic arc rounds the turn without another bounce.
                    let t = ramp(elapsed, timing.peak, timing.settled);
                    between(between(extended, follow, t), between(follow, rest, t), t)
                }
            }
            Self::Join { contact, commit } => {
                if elapsed < commit {
                    between(rest, contact, ramp(elapsed, 0, commit))
                } else {
                    between(contact, rest, ramp(elapsed, commit, duration))
                }
            }
        }
    }
}

fn between(a: Point, b: Point, t: f64) -> Point {
    Point {
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
    }
}

/// Retain even bonds whose order changes. A ring opening with no
/// detachable fragment changes its stroke in place.
pub(super) fn prepare(
    before: &ReactionFrame,
    after: &ReactionFrame,
    step: &ReactionStep,
    changes: &[ReactionBondChange],
    trajectory: &Trajectory,
) -> BTreeMap<AtomId, Poses> {
    let mut poses = BTreeMap::new();
    if step.animation.style != AnimationStyle::Energetic || step.animation.intensity == 0.0 {
        return poses;
    }
    let groups = super::trajectory::conserved_components(before, after);
    let membership: BTreeMap<_, _> = groups
        .iter()
        .flat_map(|group| group.iter().map(move |id| (id, group)))
        .collect();
    let positions: BTreeMap<_, _> = before
        .atoms
        .iter()
        .map(|atom| (&atom.id, atom.position))
        .collect();
    let protected: BTreeSet<_> = step
        .paths
        .iter()
        .filter(|path| !path.waypoints.is_empty())
        .map(|path| &path.atom)
        .collect();
    let joining: BTreeSet<_> = changes
        .iter()
        .filter(|c| c.before.is_none())
        .flat_map(|c| [&c.bond.a, &c.bond.b])
        .collect();

    // A transfer takes its cue from the departing bond. A second pull from
    // the accepting atom would move the scaffold during the wind-up.
    let departing: BTreeSet<_> = changes
        .iter()
        .filter(|c| c.after.is_none())
        .flat_map(|c| [&c.bond.a, &c.bond.b])
        .collect();
    for change in changes {
        let a = &change.bond.a;
        let b = &change.bond.b;
        let forming = change.before.is_none();
        if change.after.is_some() && !forming {
            continue;
        }
        if forming && (departing.contains(a) || departing.contains(b)) {
            continue;
        }
        let left = membership[a];
        let right = membership[b];
        if left == right || left.iter().chain(right).any(|id| protected.contains(id)) {
            continue;
        }

        // Prefer the smaller fragment. For a tie, favor an atom gaining a
        // new partner. Symmetric cleavages share the displacement equally.
        let rank = |id: &AtomId| (membership[id].len(), !joining.contains(id));
        let commit = trajectory.stroke_time(step, &change.bond, forming);
        for (id, anchor) in [(a, b), (b, a)] {
            let group = membership[id];
            if rank(id) > rank(anchor) {
                // Authored product travel on the other side must wait too.
                // Otherwise it can pull the bond apart during compression.
                if !forming {
                    for member in group {
                        poses.entry(member.clone()).or_insert(Poses::Hold {
                            timing: BreakTiming::new(commit, step.duration_ms),
                        });
                    }
                }
                continue;
            }
            let p = positions[id];
            let q = positions[anchor];
            let share = if rank(id) == rank(anchor) { 0.5 } else { 1.0 };
            let scale = step.animation.intensity * share;
            let along = |axial: f64, side: f64| Point {
                x: scale * (axial * (p.x - q.x) - side * (p.y - q.y)),
                y: scale * (axial * (p.y - q.y) + side * (p.x - q.x)),
            };
            let pose = if forming {
                Poses::Join {
                    contact: along(-0.055, 0.0),
                    commit,
                }
            } else {
                let timing = BreakTiming::new(commit, step.duration_ms);
                // A routed hydrogen releases its stroke before the graph commit.
                // Finish stretching the short bond before drawing its split.
                let extended_by = if commit < step.commit_ms() {
                    BreakTiming::split_start(commit)
                } else {
                    timing.peak
                };
                Poses::Depart {
                    timing,
                    extended_by,
                    compressed: along(-0.25, 0.0),
                    extended: along(0.12, 0.0),
                    follow: along(0.06, 0.16),
                }
            };
            for member in group {
                poses.insert(member.clone(), pose);
            }
        }
    }
    poses
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reaction::changes::bond_changes;
    use crate::reaction::{
        Animation, AtomId, AtomPath, BondRef, FrameAtom, FrameBond, FrameBounds, Point,
        ReactionCanvas, ReactionFrame, ReactionStep, Waypoint,
    };

    fn atom(id: &str, x: f64, y: f64) -> FrameAtom {
        FrameAtom {
            id: AtomId(id.to_owned()),
            element: "C".to_owned(),
            explicit_hydrogens: None,
            charge: 0,
            isotope: None,
            position: Point { x, y },
            marks: Vec::new(),
            hydrogen_side: None,
        }
    }

    fn bond(first: &str, second: &str) -> FrameBond {
        FrameBond {
            haworth: None,
            bond: BondRef {
                a: AtomId(first.to_owned()),
                b: AtomId(second.to_owned()),
            },
            order: 1,
        }
    }

    fn frame(atoms: Vec<FrameAtom>, bonds: Vec<FrameBond>) -> ReactionFrame {
        ReactionFrame {
            at_ms: 0,
            label_size: ferrum_geometry::drawing_standard::LABEL_SIZE_PT,
            canvas: ReactionCanvas {
                width: 200,
                height: 100,
                background: "#fff".to_owned(),
            },
            atoms,
            bonds,
            stereo: Vec::new(),
            transitions: Vec::new(),
            entities: Vec::new(),
            molecule_names: Vec::new(),
            accents: Vec::new(),
            highlights: Vec::new(),
            arrows: Vec::new(),
            bounds: FrameBounds {
                min: Point { x: 0.0, y: 0.0 },
                max: Point { x: 200.0, y: 100.0 },
            },
        }
    }

    fn breaking_step(intensity: f64) -> ReactionStep {
        ReactionStep {
            duration_ms: 1000,
            animation: Animation {
                style: AnimationStyle::Energetic,
                intensity,
                commit_ms: Some(500),
            },
            ..ReactionStep::default()
        }
    }

    #[test]
    fn leaving_fragment_compresses_and_follows_through_as_a_unit() {
        let before = frame(
            vec![
                atom("a", 10.0, 30.0),
                atom("b", 10.0, 70.0),
                atom("c", 40.0, 50.0),
                atom("d", 120.0, 50.0),
                atom("e", 150.0, 70.0),
            ],
            vec![
                bond("a", "c"),
                bond("b", "c"),
                bond("d", "e"),
                bond("c", "d"),
            ],
        );
        let mut after = before.clone();
        after.bonds.pop();
        let changes = bond_changes(&before, &after);
        let mut step = breaking_step(1.0);
        let plan =
            |step: &ReactionStep| prepare(&before, &after, step, &changes, &Trajectory::default());
        let poses = plan(&step);
        let scaffold = poses[&AtomId("c".into())];
        assert_eq!(scaffold.progress(350, 1000), 0.0);
        assert_eq!(scaffold.offset(350, 1000), Point { x: 0.0, y: 0.0 });
        let leaving = poses[&AtomId("d".into())];
        assert_eq!(leaving, poses[&AtomId("e".into())]);
        let at = |ms| leaving.offset(ms, step.duration_ms);
        assert!(at(340).x < 0.0);
        assert_eq!(at(320), at(365));
        assert!(at(500).x > 0.0 && at(550).x > at(500).x);
        assert!(at(750).y.abs() > 0.0);
        assert!((550..1000).all(|ms| at(ms).x >= at(ms + 1).x));
        assert_eq!(at(1000), at(0));

        step.animation.intensity = 0.0;
        assert!(plan(&step).is_empty());
        step.animation.intensity = 1.0;
        step.paths.push(AtomPath {
            atom: AtomId("e".into()),
            waypoints: vec![Waypoint {
                at_ms: 250,
                x: 125.0,
                y: 75.0,
            }],
        });
        assert!(plan(&step).is_empty());
    }
}
