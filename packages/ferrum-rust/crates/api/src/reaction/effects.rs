//! Deterministic energetic displacement around reaction centers.
//!
//! Effects translate complete conserved fragments only. They deliberately do
//! not alter bond clipping: the renderer recomputes every glyph-aligned bond
//! endpoint from the transformed atom positions.

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;

use super::{AtomId, BondRef, Point, ReactionError, ReactionFrame, ReactionStep, inspect};

const MAX_FRAGMENT_OFFSET: f64 = 14.0;
const MAX_COMBINED_OFFSET: f64 = 18.0;

/// Apply energetic fragment motion after the normal trajectory is sampled.
pub(super) fn apply(
    frame: &mut ReactionFrame,
    before: &ReactionFrame,
    after: &ReactionFrame,
    step: &ReactionStep,
    elapsed_ms: u32,
) -> Result<(), ReactionError> {
    if step.animation.intensity <= 0.0 || elapsed_ms == 0 || elapsed_ms >= step.duration_ms {
        return Ok(());
    }
    let changes = inspect::bond_changes(before, after);
    if changes.is_empty() {
        return Ok(());
    }
    let changed = changes
        .iter()
        .map(|change| bond_key(&change.bond))
        .collect();
    let protected = step
        .paths
        .iter()
        .filter(|path| !path.waypoints.is_empty())
        .map(|path| path.atom.clone())
        .collect::<BTreeSet<_>>();
    let before_components = components(before, &changed)?;
    let after_components = components(after, &changed)?;
    let mut offsets = BTreeMap::<AtomId, Point>::new();
    let intensity = step.animation.intensity.clamp(0.0, 1.0);

    for change in changes {
        let from = change.before.unwrap_or_default();
        let to = change.after.unwrap_or_default();
        let Some((mode, envelope)) =
            effect_amount(elapsed_ms, step.duration_ms, step.commit_ms(), from, to)
        else {
            continue;
        };
        let graph = if from > 0 && to == 0 {
            &before_components
        } else {
            &after_components
        };
        let (Some(left), Some(right)) = (
            graph.component(&change.bond.a),
            graph.component(&change.bond.b),
        ) else {
            continue;
        };
        if left == right
            || left.iter().any(|id| protected.contains(id))
            || right.iter().any(|id| protected.contains(id))
        {
            continue;
        }
        let Some((unit, length)) = axis(frame, &change.bond) else {
            continue;
        };
        let distance = (length * 0.06).clamp(2.0, MAX_FRAGMENT_OFFSET) * intensity * envelope;
        let vector = Point {
            x: unit.x * distance,
            y: unit.y * distance,
        };
        let (left_offset, right_offset) = match mode {
            EffectMode::Separate => (negate(vector), vector),
            EffectMode::Approach => (vector, negate(vector)),
        };
        add_offset(&mut offsets, left, left_offset);
        add_offset(&mut offsets, right, right_offset);
    }
    // Reject an entire equal-offset fragment at the canvas boundary. Applying
    // only its in-bounds atoms would visibly tear a chemically conserved group.
    let mut rejected_offsets = BTreeSet::new();
    for atom in &frame.atoms {
        let Some(offset) = offsets.get(&atom.id).copied() else {
            continue;
        };
        let offset = bounded(offset);
        let candidate = Point {
            x: atom.position.x + offset.x,
            y: atom.position.y + offset.y,
        };
        if !candidate.x.is_finite()
            || !candidate.y.is_finite()
            || !(0.0..=f64::from(frame.canvas.width)).contains(&candidate.x)
            || !(0.0..=f64::from(frame.canvas.height)).contains(&candidate.y)
        {
            rejected_offsets.insert((offset.x.to_bits(), offset.y.to_bits()));
        }
    }
    for atom in &mut frame.atoms {
        let Some(offset) = offsets.get(&atom.id).copied() else {
            continue;
        };
        let offset = bounded(offset);
        if rejected_offsets.contains(&(offset.x.to_bits(), offset.y.to_bits())) {
            continue;
        }
        let candidate = Point {
            x: atom.position.x + offset.x,
            y: atom.position.y + offset.y,
        };
        atom.position = candidate;
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum EffectMode {
    Separate,
    Approach,
}

fn smoothstep(value: f64) -> f64 {
    let value = value.clamp(0.0, 1.0);
    value * value * (3.0 - 2.0 * value)
}

fn effect_amount(
    elapsed: u32,
    duration: u32,
    commit: u32,
    from: u8,
    to: u8,
) -> Option<(EffectMode, f64)> {
    // Endpoints belong exactly to the authored drawings. Keeping all generated
    // displacement strictly inside the open interval also makes repeated
    // sampling stateless.
    if duration == 0 || elapsed == 0 || elapsed >= duration {
        return None;
    }
    let progress = f64::from(elapsed) / f64::from(duration.max(1));
    match (from == 0, to == 0) {
        (false, true) if elapsed < commit => Some((
            EffectMode::Separate,
            smoothstep(f64::from(elapsed) / f64::from(commit.max(1))),
        )),
        (false, true) if elapsed >= commit => {
            Some((EffectMode::Separate, damped(elapsed, duration, commit, 1.0)))
        }
        (true, false) if elapsed < commit => Some((
            EffectMode::Approach,
            0.55 * smoothstep(f64::from(elapsed) / f64::from(commit.max(1))),
        )),
        (true, false) if elapsed >= commit => Some((
            EffectMode::Approach,
            damped(elapsed, duration, commit, 0.55),
        )),
        (false, false) if from != to => Some((
            if to > from {
                EffectMode::Approach
            } else {
                EffectMode::Separate
            },
            0.25 * (PI * progress).sin(),
        )),
        _ => None,
    }
}

// A damped cosine establishes the exact commit displacement; its sine term
// gives outward initial velocity. Unlike a Bézier ease, it visibly recoils.
fn damped(elapsed: u32, duration: u32, commit: u32, initial: f64) -> f64 {
    let local = f64::from(elapsed.saturating_sub(commit))
        / f64::from(duration.saturating_sub(commit).max(1));
    let wave = (3.0 * PI * local).cos() + (3.0 * PI * local).sin();
    initial * (1.0 - local) * (-3.0 * local).exp() * wave
}

struct Components {
    roots: BTreeMap<AtomId, AtomId>,
    members: BTreeMap<AtomId, Vec<AtomId>>,
}

impl Components {
    fn component(&self, atom: &AtomId) -> Option<&[AtomId]> {
        self.roots
            .get(atom)
            .and_then(|root| self.members.get(root))
            .map(Vec::as_slice)
    }
}

fn components(
    frame: &ReactionFrame,
    excluded: &BTreeSet<(AtomId, AtomId)>,
) -> Result<Components, ReactionError> {
    let mut links = frame
        .atoms
        .iter()
        .map(|atom| (atom.id.clone(), Vec::<AtomId>::new()))
        .collect::<BTreeMap<_, _>>();
    for bond in &frame.bonds {
        if excluded.contains(&bond_key(&bond.bond)) {
            continue;
        }
        let Some(left) = links.get_mut(&bond.bond.a) else {
            return Err(ReactionError::Invalid(format!(
                "reaction bond references unknown atom {}",
                bond.bond.a
            )));
        };
        left.push(bond.bond.b.clone());
        let Some(right) = links.get_mut(&bond.bond.b) else {
            return Err(ReactionError::Invalid(format!(
                "reaction bond references unknown atom {}",
                bond.bond.b
            )));
        };
        right.push(bond.bond.a.clone());
    }
    let mut roots = BTreeMap::new();
    let mut members = BTreeMap::new();
    let mut visited = BTreeSet::new();
    for atom in links.keys() {
        if !visited.insert(atom.clone()) {
            continue;
        }
        let mut stack = vec![atom.clone()];
        let mut component = Vec::new();
        while let Some(current) = stack.pop() {
            component.push(current.clone());
            for next in &links[&current] {
                if visited.insert(next.clone()) {
                    stack.push(next.clone());
                }
            }
        }
        component.sort_unstable();
        let root = component
            .first()
            .cloned()
            .expect("component starts from a known atom");
        for member in &component {
            roots.insert(member.clone(), root.clone());
        }
        members.insert(root, component);
    }
    Ok(Components { roots, members })
}

fn axis(frame: &ReactionFrame, bond: &BondRef) -> Option<(Point, f64)> {
    let left = frame.atoms.iter().find(|atom| atom.id == bond.a)?;
    let right = frame.atoms.iter().find(|atom| atom.id == bond.b)?;
    let dx = right.position.x - left.position.x;
    let dy = right.position.y - left.position.y;
    let length = dx.hypot(dy);
    (length.is_finite() && length > f64::EPSILON).then_some((
        Point {
            x: dx / length,
            y: dy / length,
        },
        length,
    ))
}

fn add_offset(offsets: &mut BTreeMap<AtomId, Point>, component: &[AtomId], offset: Point) {
    for atom in component {
        let current = offsets
            .entry(atom.clone())
            .or_insert(Point { x: 0.0, y: 0.0 });
        current.x += offset.x;
        current.y += offset.y;
    }
}

fn bounded(offset: Point) -> Point {
    let length = offset.x.hypot(offset.y);
    if length <= MAX_COMBINED_OFFSET || length == 0.0 {
        return offset;
    }
    let scale = MAX_COMBINED_OFFSET / length;
    Point {
        x: offset.x * scale,
        y: offset.y * scale,
    }
}

fn negate(point: Point) -> Point {
    Point {
        x: -point.x,
        y: -point.y,
    }
}

fn bond_key(bond: &BondRef) -> (AtomId, AtomId) {
    if bond.a <= bond.b {
        (bond.a.clone(), bond.b.clone())
    } else {
        (bond.b.clone(), bond.a.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::{EffectMode, apply, effect_amount};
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
            canvas: ReactionCanvas {
                width: 200,
                height: 100,
                background: "#fff".to_owned(),
            },
            atoms,
            bonds,
            transitions: Vec::new(),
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
                intensity,
                commit_ms: Some(500),
                ..Animation::default()
            },
            ..ReactionStep::default()
        }
    }

    fn position(frame: &ReactionFrame, id: &str) -> Point {
        frame
            .atoms
            .iter()
            .find(|atom| atom.id.as_str() == id)
            .expect("known atom")
            .position
    }

    #[test]
    fn breaking_has_pre_snap_tension_and_post_snap_recoil() {
        let tension = effect_amount(450, 1000, 500, 1, 0).expect("tension");
        let recoil = effect_amount(600, 1000, 500, 1, 0).expect("recoil");
        assert!(matches!(tension.0, EffectMode::Separate));
        assert!(tension.1 > 0.0 && recoil.1 > 0.0);
        assert!(effect_amount(1000, 1000, 500, 1, 0).is_none());
    }

    #[test]
    fn commit_crossing_is_continuous_and_then_recoils() {
        let before = effect_amount(499, 1000, 500, 1, 0).expect("before").1;
        let at = effect_amount(500, 1000, 500, 1, 0).expect("at").1;
        let after = effect_amount(501, 1000, 500, 1, 0).expect("after").1;
        // The damped waveform peaks shortly after the commit. The timeline
        // samples that instant explicitly through `choreography::landmarks`.
        let peak = effect_amount(520, 1000, 500, 1, 0).expect("peak").1;
        assert!((before - at).abs() < 0.001);
        assert!((after - at).abs() < 0.05);
        assert!(peak > at, "post-snap recoil should initially overshoot");

        let formation_before = effect_amount(499, 1000, 500, 0, 1).expect("before").1;
        let formation_at = effect_amount(500, 1000, 500, 0, 1).expect("at").1;
        assert!((formation_before - formation_at).abs() < 0.001);
    }

    #[test]
    fn formation_approaches_then_settles_at_exact_endpoint() {
        let approach = effect_amount(450, 1000, 500, 0, 1).expect("approach");
        let settle = effect_amount(600, 1000, 500, 0, 1).expect("settle");
        assert!(matches!(approach.0, EffectMode::Approach));
        assert!(approach.1 > 0.0 && settle.1.is_finite());
        assert!(effect_amount(1000, 1000, 500, 0, 1).is_none());
    }

    #[test]
    fn order_change_pulse_is_bounded() {
        let (_, amount) = effect_amount(500, 1000, 500, 1, 2).expect("pulse");
        assert!((0.0..=0.25).contains(&amount));
    }

    #[test]
    fn breaking_effect_moves_complete_fragments_and_returns_exactly_to_endpoints() {
        let before = frame(
            vec![atom("left", 60.0, 50.0), atom("right", 140.0, 50.0)],
            vec![bond("left", "right")],
        );
        let after = frame(
            vec![atom("left", 60.0, 50.0), atom("right", 140.0, 50.0)],
            Vec::new(),
        );
        let mut moving = before.clone();
        apply(&mut moving, &before, &after, &breaking_step(1.0), 450).expect("effect applies");
        assert!(position(&moving, "left").x < position(&before, "left").x);
        assert!(position(&moving, "right").x > position(&before, "right").x);

        let mut final_frame = after.clone();
        apply(&mut final_frame, &before, &after, &breaking_step(1.0), 1000)
            .expect("endpoint accepts no generated displacement");
        assert_eq!(final_frame.atoms, after.atoms);
    }

    #[test]
    fn intensity_waypoints_and_canvas_edges_preserve_complete_groups() {
        let before = frame(
            vec![atom("left", 2.0, 50.0), atom("right", 80.0, 50.0)],
            vec![bond("left", "right")],
        );
        let after = frame(
            vec![atom("left", 2.0, 50.0), atom("right", 80.0, 50.0)],
            Vec::new(),
        );
        let mut zero_intensity = before.clone();
        apply(
            &mut zero_intensity,
            &before,
            &after,
            &breaking_step(0.0),
            450,
        )
        .expect("zero intensity is valid");
        assert_eq!(zero_intensity.atoms, before.atoms);

        let mut bounded = before.clone();
        apply(&mut bounded, &before, &after, &breaking_step(1.0), 450)
            .expect("edge frame is valid");
        assert_eq!(position(&bounded, "left"), position(&before, "left"));
        assert!(position(&bounded, "right").x > position(&before, "right").x);

        let mut protected_step = breaking_step(1.0);
        protected_step.paths.push(AtomPath {
            atom: AtomId("left".to_owned()),
            waypoints: vec![Waypoint {
                at_ms: 250,
                x: 20.0,
                y: 50.0,
            }],
        });
        let mut protected = before.clone();
        apply(&mut protected, &before, &after, &protected_step, 450)
            .expect("waypoint protection is valid");
        assert_eq!(protected.atoms, before.atoms);
    }

    #[test]
    fn simultaneous_changes_are_deterministic_and_offsets_stay_bounded() {
        let before = frame(
            vec![
                atom("a", 40.0, 30.0),
                atom("b", 90.0, 30.0),
                atom("c", 40.0, 70.0),
                atom("d", 90.0, 70.0),
            ],
            vec![bond("a", "b"), bond("c", "d")],
        );
        let after = frame(
            vec![
                atom("a", 40.0, 30.0),
                atom("b", 90.0, 30.0),
                atom("c", 40.0, 70.0),
                atom("d", 90.0, 70.0),
            ],
            Vec::new(),
        );
        let step = breaking_step(1.0);
        let mut first = before.clone();
        let mut second = before.clone();
        apply(&mut first, &before, &after, &step, 450).expect("first effect applies");
        apply(&mut second, &before, &after, &step, 450).expect("second effect applies");
        assert_eq!(first.atoms, second.atoms);
        for (original, displaced) in before.atoms.iter().zip(&first.atoms) {
            let distance = (displaced.position.x - original.position.x)
                .hypot(displaced.position.y - original.position.y);
            assert!(distance <= super::MAX_COMBINED_OFFSET);
        }
    }
}
