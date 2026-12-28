//! Pose-to-pose choreography for conserved fragments. Prepare extrema
//! once in drawing coordinates, then sample rigid offsets, never glyphs.

use super::{
    AnimationStyle, AtomId, Motion, Point, ReactionBondChange, ReactionFrame, ReactionStep,
    choreography::{self, BreakTiming, ramp},
    trajectory::Trajectory,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    f64::consts::{PI, TAU},
};

const DRAMATIC_EXTENSION: f64 = 0.55;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Poses {
    Hold {
        timing: BreakTiming,
    },
    Depart {
        timing: BreakTiming,
        extended_by: u32,
        compressed: Point,
        tension: Option<Point>,
        extended: Point,
        follow: Point,
        travel_lead: f64,
    },
    Join {
        contact: Point,
        commit: u32,
    },
}

impl Poses {
    pub(super) fn progress(self, elapsed: u32, duration: u32) -> f64 {
        match self {
            Self::Hold { timing } => ramp(elapsed, timing.release, duration),
            Self::Depart {
                timing,
                extended_by,
                travel_lead,
                ..
            } => {
                let progress = ramp(elapsed, timing.release, duration);
                let lead = ramp(elapsed, timing.release, extended_by);
                progress + travel_lead * (lead - progress)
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
                tension,
                extended,
                follow,
                ..
            } => {
                if elapsed <= timing.release {
                    let compression =
                        between(rest, compressed, ramp(elapsed, 0, timing.compressed));
                    let Some(tension) = tension else {
                        return compression;
                    };
                    if elapsed <= timing.compressed || elapsed == timing.release {
                        return compression;
                    }
                    let hold = f64::from(elapsed - timing.compressed)
                        / f64::from(timing.release - timing.compressed);
                    // A single sideways tremble falls back into the release pose
                    // with zero velocity on both sides of the hold.
                    let tremble = (TAU * hold).sin() * (PI * hold).sin().powi(2);
                    Point {
                        x: compression.x + tension.x * tremble,
                        y: compression.y + tension.y * tremble,
                    }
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
    let primary = if step.animation.uses_dramatic_blast() {
        choreography::primary_bond(before, changes, false)
    } else {
        None
    };
    // A fragment can have several broken attachments. Apply the prominent
    // break last so the motion follows the same bond as the blast.
    let is_primary = |change: &ReactionBondChange| Some(&change.bond) == primary;
    for change in changes
        .iter()
        .filter(|change| !is_primary(change))
        .chain(changes.iter().find(|change| is_primary(change)))
    {
        let dramatic = is_primary(change);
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
                    let hold = Poses::Hold {
                        timing: BreakTiming::new(commit, step.duration_ms),
                    };
                    for member in group {
                        if dramatic {
                            poses.insert(member.clone(), hold);
                        } else {
                            poses.entry(member.clone()).or_insert(hold);
                        }
                    }
                }
                continue;
            }
            let p = positions[id];
            let q = positions[anchor];
            let share = if rank(id) == rank(anchor) { 0.5 } else { 1.0 };
            let scale = step.animation.intensity * share;
            let direction = Point {
                x: p.x - q.x,
                y: p.y - q.y,
            };
            let along = |axial: f64, side: f64| Point {
                x: scale * (axial * direction.x - side * direction.y),
                y: scale * (axial * direction.y + side * direction.x),
            };
            let pose = if forming {
                Poses::Join {
                    contact: along(-0.055, 0.0),
                    commit,
                }
            } else {
                let timing = BreakTiming::new(commit, step.duration_ms);
                // A short H bond needs its extension before either split terminal
                // can be drawn, including when its departure is authored.
                let short_hydrogen = before
                    .atoms
                    .iter()
                    .any(|atom| &atom.id == id && atom.element == "H")
                    && direction.x.hypot(direction.y)
                        <= before.label_size
                            * ferrum_geometry::drawing_standard::bond_to_label_ratio_range(true).1;
                let extended_by = if commit < step.commit_ms() || short_hydrogen {
                    BreakTiming::split_start(commit)
                } else {
                    timing.peak
                };
                let (travel_lead, extension) = if dramatic {
                    let progress = ramp(extended_by, timing.release, step.duration_ms);
                    departure_extension(step, group, direction, 1.0 - progress, scale)
                } else {
                    (0.0, 0.12)
                };
                Poses::Depart {
                    timing,
                    extended_by,
                    compressed: along(-0.25, 0.0),
                    tension: dramatic.then(|| along(0.0, 0.065)),
                    extended: along(extension, 0.0),
                    follow: if dramatic {
                        along(extension * 0.4, 0.30)
                    } else {
                        along(0.06, 0.16)
                    },
                    travel_lead,
                }
            };
            for member in group {
                poses.insert(member.clone(), pose);
            }
        }
    }
    poses
}

/// Spend part of the impulse on earlier travel along a straight outbound
/// translation. The balance is a local recoil, scaled in original bond lengths.
fn departure_extension(
    step: &ReactionStep,
    group: &[AtomId],
    direction: Point,
    remaining: f64,
    scale: f64,
) -> (f64, f64) {
    let by = step.motions.iter().find_map(|motion| match motion {
        Motion::TranslateGroup {
            atoms,
            by,
            control: None,
        } if atoms.explicit().is_some_and(|ids| {
            ids.len() == group.len() && ids.iter().all(|id| group.binary_search(id).is_ok())
        }) =>
        {
            Some(by)
        }
        _ => None,
    });
    let Some(by) = by else {
        return (0.0, DRAMATIC_EXTENSION);
    };
    let projection = by.x * direction.x + by.y * direction.y;
    let length_squared = direction.x * direction.x + direction.y * direction.y;
    let available = remaining * projection / length_squared;
    if scale == 0.0 || !available.is_finite() || available <= 0.0 {
        return (0.0, DRAMATIC_EXTENSION);
    }
    // Reserve some authored travel for after the peak, so the fragment keeps
    // moving forward while the extra displacement fades.
    let accelerated = (DRAMATIC_EXTENSION * scale).min(0.72 * available);
    let lead = accelerated / available;
    let extension = (DRAMATIC_EXTENSION - accelerated / scale).max(0.0);
    (lead, extension)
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
            entity_attachment: None,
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
                ..Animation::default()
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

    #[test]
    fn dramatic_departure_accelerates_short_outbound_travel_without_backtracking() {
        let before = frame(
            vec![
                atom("anchor", 20.0, 50.0),
                atom("retained", 20.0, 70.0),
                atom("leaving", 100.0, 50.0),
                atom("unrelated", 70.0, 20.0),
            ],
            vec![bond("anchor", "retained"), bond("anchor", "leaving")],
        );
        let mut after = before.clone();
        after.bonds.pop();
        after.atoms[2].position.x += 65.0;
        let changes = bond_changes(&before, &after);
        let mut step = breaking_step(1.0);
        step.motions.push(Motion::TranslateGroup {
            atoms: vec![AtomId("leaving".into())].into(),
            by: Point { x: 65.0, y: 0.0 },
            control: None,
        });
        let planned =
            |step: &ReactionStep| prepare(&before, &after, step, &changes, &Trajectory::default());
        let leaving = AtomId("leaving".into());
        let standard = planned(&step)[&leaving];
        step.animation.blast = crate::reaction::BlastStyle::Lightning;
        let poses = planned(&step);
        let dramatic = poses[&leaving];
        let timing = BreakTiming::new(500, 1000);
        let travel = |ms| 65.0 * dramatic.progress(ms, 1000) + dramatic.offset(ms, 1000).x;
        assert_eq!(
            dramatic.offset(timing.compressed, 1000),
            standard.offset(timing.compressed, 1000)
        );
        assert!(dramatic.offset(timing.compressed + 20, 1000).y.abs() > 1.0);
        let ordinary_travel_at_peak = 65.0 * standard.progress(timing.peak, 1000);
        assert!((travel(timing.peak) - ordinary_travel_at_peak - 80.0 * 0.55).abs() < 1e-10);
        assert!((timing.release..1000).all(|ms| travel(ms) < travel(ms + 1)));
        assert!(dramatic.offset(750, 1000).y > standard.offset(750, 1000).y);
        assert_eq!(travel(0), 0.0);
        assert_eq!(travel(1000), 65.0);
        assert!(!poses.contains_key(&AtomId("unrelated".into())));

        step.paths.push(AtomPath {
            atom: leaving,
            waypoints: vec![Waypoint {
                at_ms: 450,
                x: 105.0,
                y: 55.0,
            }],
        });
        assert!(planned(&step).is_empty());
    }
}
