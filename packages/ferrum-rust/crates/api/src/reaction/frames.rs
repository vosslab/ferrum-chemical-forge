//! Owned snapshots evaluated in the authored canvas coordinates.

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use ferrum_render::{ReactionHydrogenSide, reaction_hydrogen_sides};

use super::{
    AnimationStyle, AtomId, BondRef, BondTransition, FrameBounds, Highlight, HydrogenSide, Motion,
    Point, PreparedReaction, ReactionCanvas, ReactionError, ReactionFrame, ReactionStep,
    choreography, export, inspect, trajectory,
};

/// Sample the reaction in milliseconds, including the final endpoint and hold.
///
/// Each step's motion and annotations begin at its start time. Its graph changes
/// become visible together at the authored chemistry commit, when its arrows
/// disappear. An [`AnimationStyle::Instant`] step keeps its initial frame until
/// its endpoint. Coordinates map to the fixed canvas at one pixel per document
/// unit.
///
/// # Errors
///
/// Returns [`ReactionError::Invalid`] for a timestamp beyond the final hold,
/// non-finite motion coordinates, or motion that takes an atom center outside
/// the canvas.
pub fn sample_reaction(
    plan: &PreparedReaction,
    at_ms: u32,
) -> Result<ReactionFrame, ReactionError> {
    let duration_ms = plan.duration_ms();
    if at_ms > duration_ms {
        return Err(ReactionError::Invalid(format!(
            "sample time {at_ms} ms is beyond the reaction duration of {duration_ms} ms"
        )));
    }

    // Preparation supplies an endpoint at zero and one at each step's end.
    let endpoints = plan.endpoints();
    let endpoint_index = endpoints.partition_point(|frame| frame.at_ms <= at_ms) - 1;
    let before = &endpoints[endpoint_index];
    let start_ms = before.at_ms;
    let mut frame = before.clone();
    frame.at_ms = at_ms;
    frame.arrows.clear();
    frame.transitions.clear();

    if let Some(step) = plan.input().steps.get(endpoint_index) {
        let elapsed_ms = at_ms - start_ms;
        if step.animation.style == AnimationStyle::Instant {
            frame.highlights = global_highlights(&frame, &plan.input().highlights);
            frame
                .highlights
                .extend(global_highlights(&frame, &step.highlights));
            frame.arrows.clone_from(&step.arrows);
            update_bounds(&mut frame)?;
            return Ok(frame);
        }
        let after = &endpoints[endpoint_index + 1];
        let commit_ms = step.commit_ms();
        if elapsed_ms >= commit_ms {
            frame = after.clone();
            frame.at_ms = at_ms;
        }
        trajectory::apply(
            &plan.trajectories[endpoint_index],
            &mut frame,
            before,
            after,
            step,
            elapsed_ms,
        )?;
        if step.animation.style == AnimationStyle::Energetic {
            super::effects::apply(&mut frame, before, after, step, elapsed_ms)?;
        }
        frame.transitions = transitions(before, after, step, elapsed_ms);
        frame.highlights = global_highlights(&frame, &plan.input().highlights);
        frame
            .highlights
            .extend(global_highlights(&frame, &step.highlights));
        let chemical_change = !inspect::bond_changes(before, after).is_empty()
            || !inspect::charge_changes(before, after).is_empty();
        if elapsed_ms < commit_ms || !chemical_change {
            frame.arrows.clone_from(&step.arrows);
        }
        update_bounds(&mut frame)?;
    } else {
        frame.highlights = global_highlights(&frame, &plan.input().highlights);
    }
    Ok(frame)
}

fn global_highlights(frame: &ReactionFrame, highlights: &[Highlight]) -> Vec<Highlight> {
    if highlights.is_empty() {
        return Vec::new();
    }
    let present_bonds: BTreeSet<_> = frame
        .bonds
        .iter()
        .map(|bond| bond_key(&bond.bond))
        .collect();
    highlights
        .iter()
        .filter(|highlight| match highlight {
            Highlight::Atom { .. } => true,
            Highlight::Bond { bond, .. } => present_bonds.contains(&bond_key(bond)),
        })
        .cloned()
        .collect()
}

fn transitions(
    before: &ReactionFrame,
    after: &ReactionFrame,
    step: &ReactionStep,
    elapsed_ms: u32,
) -> Vec<BondTransition> {
    inspect::bond_changes(before, after)
        .into_iter()
        .filter_map(|change| {
            let from_order = change.before.unwrap_or_default();
            let to_order = change.after.unwrap_or_default();
            let visible = match (from_order == 0, to_order == 0) {
                (false, true) => elapsed_ms < step.commit_ms(),
                (true, false) => elapsed_ms >= step.commit_ms(),
                (false, false) => true,
                (true, true) => false,
            };
            visible.then(|| BondTransition {
                bond: change.bond,
                from_order,
                to_order,
                progress: choreography::transition_progress(
                    step.animation.style,
                    elapsed_ms,
                    step.duration_ms,
                    step.commit_ms(),
                    from_order,
                    to_order,
                ),
            })
        })
        .collect()
}

fn bond_key(bond: &BondRef) -> (&AtomId, &AtomId) {
    ((&bond.a).min(&bond.b), (&bond.a).max(&bond.b))
}

/// Keep each displayed hydrogen group on one side of its atom. Earlier
/// endpoints supply the preference, and later endpoints can rule a side out.
pub(super) fn assign_hydrogen_sides(plan: &mut PreparedReaction) -> Result<(), ReactionError> {
    if !plan.endpoints.iter().any(|frame| {
        frame
            .atoms
            .iter()
            .any(|atom| atom.explicit_hydrogens.is_some_and(|count| count > 0))
    }) {
        return Ok(());
    }
    let mut allowed_sides = BTreeMap::<String, Vec<ReactionHydrogenSide>>::new();
    for at_ms in super::engine::animation_timestamps(plan) {
        let frame = sample_reaction(plan, at_ms)?;
        if !frame
            .atoms
            .iter()
            .any(|atom| atom.explicit_hydrogens.is_some_and(|count| count > 0))
        {
            continue;
        }

        let scene = export::scene_from_frame(&frame)?;
        let available = reaction_hydrogen_sides(&scene).map_err(|error| {
            ReactionError::Render(format!(
                "hydrogen label layout at {} ms: {error}",
                frame.at_ms
            ))
        })?;
        for (id, sides) in available {
            let allowed = match allowed_sides.entry(id) {
                std::collections::btree_map::Entry::Vacant(entry) => entry.insert_entry(sides),
                std::collections::btree_map::Entry::Occupied(mut entry) => {
                    entry.get_mut().retain(|side| sides.contains(side));
                    entry
                }
            };
            if allowed.get().is_empty() {
                return Err(ReactionError::Render(format!(
                    "hydrogen label for atom {} has no fixed side through {} ms",
                    allowed.key(),
                    frame.at_ms
                )));
            }
        }
    }

    for frame in &mut plan.endpoints {
        for atom in &mut frame.atoms {
            atom.hydrogen_side = allowed_sides
                .get(atom.id.as_str())
                .and_then(|sides| sides.first())
                .map(|side| match side {
                    ReactionHydrogenSide::Left => HydrogenSide::Left,
                    ReactionHydrogenSide::Right => HydrogenSide::Right,
                });
        }
    }
    Ok(())
}

/// Apply a step's pose relative to its preceding endpoint. Stage all positions
/// and mark offsets before modifying the frame, including on validation calls.
pub(super) fn apply_motion(
    frame: &mut ReactionFrame,
    step: &ReactionStep,
    progress: f64,
) -> Result<(), ReactionError> {
    if !(0.0..=1.0).contains(&progress) {
        return Err(ReactionError::Invalid(
            "motion progress must be between 0 and 1".to_owned(),
        ));
    }
    if step.motions.is_empty() {
        return Ok(());
    }

    let atom_indices = frame
        .atoms
        .iter()
        .enumerate()
        .map(|(index, atom)| (&atom.id, index))
        .collect::<BTreeMap<_, _>>();
    let mut positions = BTreeMap::new();
    for motion in &step.motions {
        let atoms = match motion {
            Motion::MoveAtom { atom, .. } => std::slice::from_ref(atom),
            Motion::TranslateGroup { atoms, .. } | Motion::RotateGroup { atoms, .. } => atoms,
        };
        if atoms.is_empty() {
            return Err(ReactionError::Invalid(
                "motion group must contain at least one atom".to_owned(),
            ));
        }
        for id in atoms {
            let Some(&index) = atom_indices.get(id) else {
                return Err(ReactionError::Invalid(format!(
                    "motion refers to unknown atom {id}"
                )));
            };
            let std::collections::btree_map::Entry::Vacant(pose) = positions.entry(index) else {
                return Err(ReactionError::Invalid(format!(
                    "atom {id} occurs more than once in step motions"
                )));
            };
            let atom = &frame.atoms[index];
            let path = AtomPath::for_motion(motion, atom.position);
            path.validate(&frame.canvas, id)?;
            let position = path.position_at(progress);
            check_canvas_position(position, &frame.canvas, id)?;
            let mark_offsets = match path {
                AtomPath::Rotation { degrees, .. } => {
                    let rotation = Rotation::new(degrees * progress);
                    atom.marks
                        .iter()
                        .map(|mark| rotation.apply(mark.offset))
                        .collect()
                }
                AtomPath::Curve { .. } => Vec::new(),
            };
            for offset in &mark_offsets {
                check_finite(*offset, id)?;
            }
            pose.insert((position, mark_offsets));
        }
    }
    for (index, (position, mark_offsets)) in positions {
        let atom = &mut frame.atoms[index];
        atom.position = position;
        for (mark, offset) in atom.marks.iter_mut().zip(mark_offsets) {
            mark.offset = offset;
        }
    }
    Ok(())
}

/// Recompute the tight atom-center bounds and ensure every atom fits the canvas.
pub(super) fn update_bounds(frame: &mut ReactionFrame) -> Result<(), ReactionError> {
    let Some(first) = frame.atoms.first() else {
        return Err(ReactionError::Invalid(
            "a reaction frame must contain at least one atom".to_owned(),
        ));
    };
    let mut bounds = FrameBounds {
        min: first.position,
        max: first.position,
    };
    for atom in &frame.atoms {
        let position = atom.position;
        check_canvas_position(position, &frame.canvas, &atom.id)?;
        bounds.min.x = bounds.min.x.min(position.x);
        bounds.min.y = bounds.min.y.min(position.y);
        bounds.max.x = bounds.max.x.max(position.x);
        bounds.max.y = bounds.max.y.max(position.y);
    }
    frame.bounds = bounds;
    Ok(())
}

#[derive(Clone, Copy)]
enum AtomPath {
    Curve {
        from: Point,
        to: Point,
        control: Option<Point>,
    },
    Rotation {
        from: Point,
        center: Point,
        degrees: f64,
    },
}

impl AtomPath {
    fn for_motion(motion: &Motion, from: Point) -> Self {
        match *motion {
            Motion::MoveAtom { to, control, .. } => Self::Curve { from, to, control },
            Motion::TranslateGroup { by, control, .. } => Self::Curve {
                from,
                to: add(from, by),
                control: control.map(|offset| add(from, offset)),
            },
            Motion::RotateGroup {
                center, degrees, ..
            } => Self::Rotation {
                from,
                center,
                degrees,
            },
        }
    }

    fn position_at(self, progress: f64) -> Point {
        match self {
            Self::Curve { from, to, control } => match (progress, control) {
                (0.0, _) => from,
                (1.0, _) => to,
                (_, Some(control)) => interpolate(
                    interpolate(from, control, progress),
                    interpolate(control, to, progress),
                    progress,
                ),
                (_, None) => interpolate(from, to, progress),
            },
            Self::Rotation {
                from,
                center,
                degrees,
            } => {
                let angle = (degrees * progress) % 360.0;
                if angle == 0.0 {
                    return from;
                }
                let offset = Point {
                    x: from.x - center.x,
                    y: from.y - center.y,
                };
                add(center, Rotation::new(angle).apply(offset))
            }
        }
    }

    fn validate(self, canvas: &ReactionCanvas, id: &AtomId) -> Result<(), ReactionError> {
        match self {
            Self::Curve { from, to, control } => {
                check_canvas_position(from, canvas, id)?;
                check_canvas_position(to, canvas, id)?;
                if let Some(control) = control {
                    check_finite(control, id)?;
                    // A quadratic can leave the canvas between two in-bounds endpoints.
                    let extrema = [
                        quadratic_extremum(from.x, control.x, to.x),
                        quadratic_extremum(from.y, control.y, to.y),
                    ];
                    for progress in extrema.into_iter().flatten() {
                        check_canvas_position(self.position_at(progress), canvas, id)?;
                    }
                }
            }
            Self::Rotation {
                from,
                center,
                degrees,
            } => {
                check_canvas_position(from, canvas, id)?;
                check_finite(center, id)?;
                if !degrees.is_finite() {
                    return Err(ReactionError::Invalid(format!(
                        "rotation angle for atom {id} must be finite"
                    )));
                }
                check_canvas_position(self.position_at(1.0), canvas, id)?;
                check_rotation_extrema(from, center, degrees, canvas, id)?;
            }
        }
        Ok(())
    }
}

/// The interior parameter at which the derivative of one quadratic axis vanishes.
fn quadratic_extremum(from: f64, control: f64, to: f64) -> Option<f64> {
    // Scaling first avoids overflow for finite controls far beyond the canvas.
    let scale = from.abs().max(control.abs()).max(to.abs()).max(1.0);
    let first = control / scale - from / scale;
    let second = to / scale - control / scale;
    let progress = first / (first - second);
    (progress > 0.0 && progress < 1.0).then_some(progress)
}

fn check_rotation_extrema(
    from: Point,
    center: Point,
    degrees: f64,
    canvas: &ReactionCanvas,
    id: &AtomId,
) -> Result<(), ReactionError> {
    let delta_x = from.x - center.x;
    let delta_y = from.y - center.y;
    let radius = delta_x.hypot(delta_y);
    let start_angle = delta_y.atan2(delta_x);
    let sweep = degrees.abs().to_radians();
    let direction = degrees.signum();
    for (angle, offset) in [
        (0.0, Point { x: radius, y: 0.0 }),
        (FRAC_PI_2, Point { x: 0.0, y: radius }),
        (PI, Point { x: -radius, y: 0.0 }),
        (-FRAC_PI_2, Point { x: 0.0, y: -radius }),
    ] {
        let distance = ((angle - start_angle) * direction).rem_euclid(TAU);
        if distance < sweep {
            check_canvas_position(add(center, offset), canvas, id)?;
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct Rotation {
    sin: f64,
    cos: f64,
}

impl Rotation {
    fn new(degrees: f64) -> Self {
        let (sin, cos) = match degrees % 360.0 {
            0.0 => (0.0, 1.0),
            90.0 | -270.0 => (1.0, 0.0),
            180.0 | -180.0 => (0.0, -1.0),
            270.0 | -90.0 => (-1.0, 0.0),
            angle => angle.to_radians().sin_cos(),
        };
        Self { sin, cos }
    }

    fn apply(self, offset: Point) -> Point {
        Point {
            x: self.cos.mul_add(offset.x, -self.sin * offset.y),
            y: self.sin.mul_add(offset.x, self.cos * offset.y),
        }
    }
}

fn interpolate(from: Point, to: Point, progress: f64) -> Point {
    let remaining = 1.0 - progress;
    Point {
        x: remaining * from.x + progress * to.x,
        y: remaining * from.y + progress * to.y,
    }
}

fn add(point: Point, offset: Point) -> Point {
    Point {
        x: point.x + offset.x,
        y: point.y + offset.y,
    }
}

fn check_finite(point: Point, id: &AtomId) -> Result<(), ReactionError> {
    if !point.x.is_finite() || !point.y.is_finite() {
        return Err(ReactionError::Invalid(format!(
            "geometry for atom {id} must have finite coordinates"
        )));
    }
    Ok(())
}

fn check_canvas_position(
    point: Point,
    canvas: &ReactionCanvas,
    id: &AtomId,
) -> Result<(), ReactionError> {
    check_finite(point, id)?;
    if !(0.0..=f64::from(canvas.width)).contains(&point.x)
        || !(0.0..=f64::from(canvas.height)).contains(&point.y)
    {
        return Err(ReactionError::Invalid(format!(
            "atom {id} at ({}, {}) is outside the {} x {} canvas",
            point.x, point.y, canvas.width, canvas.height
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reaction::{
        ArrowSource, ArrowTarget, ElectronArrow, FrameAtom, FrameBond, FrameMark,
        REACTION_SCHEMA_V2, ReactionDocument, ReactionTiming, StructureSource,
    };

    fn point(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    fn atom_id(local_id: &str) -> AtomId {
        AtomId(format!("source/{local_id}"))
    }

    fn bond(a: &str, b: &str) -> BondRef {
        BondRef {
            a: atom_id(a),
            b: atom_id(b),
        }
    }

    fn atom(local_id: &str, position: Point) -> FrameAtom {
        FrameAtom {
            id: atom_id(local_id),
            element: "O".to_owned(),
            explicit_hydrogens: None,
            charge: 0,
            isotope: None,
            position,
            marks: Vec::new(),
            hydrogen_side: None,
        }
    }

    fn initial_frame() -> ReactionFrame {
        let mut frame = ReactionFrame {
            at_ms: 0,
            canvas: ReactionCanvas {
                width: 200,
                height: 160,
                background: "#ffffff".to_owned(),
            },
            atoms: vec![
                atom("a", point(60.0, 40.0)),
                atom("b", point(90.0, 40.0)),
                atom("c", point(120.0, 40.0)),
            ],
            bonds: vec![FrameBond {
                bond: bond("a", "b"),
                order: 1,
            }],
            transitions: Vec::new(),
            highlights: Vec::new(),
            arrows: Vec::new(),
            bounds: FrameBounds {
                min: point(0.0, 0.0),
                max: point(0.0, 0.0),
            },
        };
        update_bounds(&mut frame).unwrap();
        frame
    }

    fn motion_step(motions: Vec<Motion>) -> ReactionStep {
        ReactionStep {
            duration_ms: 100,
            edits: Vec::new(),
            motions,
            highlights: Vec::new(),
            arrows: Vec::new(),
            ..ReactionStep::default()
        }
    }

    #[test]
    fn sampling_uses_half_open_steps_and_owns_poses_without_moving_the_canvas() {
        let mut before = initial_frame();
        before.atoms[0].hydrogen_side = Some(HydrogenSide::Left);
        let mut first = motion_step(vec![Motion::MoveAtom {
            atom: atom_id("a"),
            to: point(80.0, 60.0),
            control: Some(point(60.0, 80.0)),
        }]);
        let old_bond = Highlight::Bond {
            bond: bond("b", "a"),
            color: "#f0c000".to_owned(),
        };
        let new_bond = Highlight::Bond {
            bond: bond("b", "c"),
            color: "#15abef".to_owned(),
        };
        let atom_highlight = Highlight::Atom {
            atom: atom_id("c"),
            color: "#224488".to_owned(),
        };
        first.highlights = vec![atom_highlight.clone()];
        first.arrows = vec![ElectronArrow {
            from: ArrowSource::Bond {
                bond: bond("a", "b"),
            },
            to: ArrowTarget::Atom { atom: atom_id("c") },
            control: point(85.0, 25.0),
        }];
        let mut after = before.clone();
        apply_motion(&mut after, &first, 1.0).unwrap();
        update_bounds(&mut after).unwrap();
        after.at_ms = 100;
        after.bonds = vec![FrameBond {
            bond: bond("b", "c"),
            order: 2,
        }];
        after.atoms[0].charge = -1;
        let mut final_frame = after.clone();
        final_frame.at_ms = 200;
        let plan = PreparedReaction {
            input: ReactionDocument {
                schema: REACTION_SCHEMA_V2.to_owned(),
                initial: StructureSource::Smiles {
                    smiles: "O".to_owned(),
                },
                canvas: before.canvas.clone(),
                timing: ReactionTiming {
                    fps: 25,
                    end_hold_ms: 40,
                },
                steps: vec![first.clone(), motion_step(Vec::new())],
                highlights: vec![old_bond.clone(), new_bond.clone()],
            },
            endpoints: vec![before.clone(), after.clone(), final_frame.clone()],
            trajectories: vec![
                super::super::trajectory::prepare(&before, &after, &first).unwrap(),
                super::super::trajectory::prepare(&after, &final_frame, &motion_step(Vec::new()))
                    .unwrap(),
            ],
        };

        let start = sample_reaction(&plan, 0).unwrap();
        let mut middle = sample_reaction(&plan, 25).unwrap();
        let before_commit = sample_reaction(&plan, 49).unwrap();
        let commit = sample_reaction(&plan, 50).unwrap();
        let hold = sample_reaction(&plan, 240).unwrap();
        assert_eq!(start.atoms, before.atoms);
        assert_eq!(start.highlights, [old_bond, atom_highlight.clone()]);
        assert_ne!(middle.atoms[0].position, before.atoms[0].position);
        assert_eq!(middle.atoms[1].position, before.atoms[1].position);
        assert_eq!(middle.atoms[0].hydrogen_side, Some(HydrogenSide::Left));
        let mut bounds_check = middle.clone();
        update_bounds(&mut bounds_check).unwrap();
        assert_eq!(middle.bounds, bounds_check.bounds);
        assert_eq!(middle.canvas, before.canvas);
        assert_eq!(before_commit.arrows, plan.input.steps[0].arrows);
        assert_eq!(before_commit.bonds, before.bonds);
        assert_eq!(before_commit.atoms[0].charge, 0);
        assert_eq!(commit.bonds, after.bonds);
        assert_eq!(commit.atoms[0].id, after.atoms[0].id);
        assert_eq!(commit.atoms[0].charge, after.atoms[0].charge);
        assert_eq!(commit.highlights, [new_bond.clone(), atom_highlight]);
        assert!(commit.arrows.is_empty());
        assert_eq!(hold.at_ms, 240);
        assert_eq!(hold.atoms, final_frame.atoms);
        assert_eq!(hold.highlights, [new_bond]);
        assert!(sample_reaction(&plan, 241).is_err());

        middle.atoms[0].position = point(0.0, 0.0);
        assert_eq!(plan.endpoints()[0], before);
        assert_eq!(plan.endpoints()[1], after);
        assert_ne!(
            sample_reaction(&plan, 25).unwrap().atoms[0].position,
            middle.atoms[0].position
        );
    }

    #[test]
    fn group_paths_move_by_the_same_displacement_and_rotate_marks_rigidly() {
        let mut original = initial_frame();
        original.atoms[0].marks.push(FrameMark {
            id: "electronpair:1".to_owned(),
            offset: point(0.0, -8.0),
            size: 3.0,
            stroke_width: 1.0,
            dotted: false,
        });
        let group = vec![atom_id("a"), atom_id("b")];
        let translate = motion_step(vec![Motion::TranslateGroup {
            atoms: group.clone(),
            by: point(10.0, 20.0),
            control: Some(point(5.0, 30.0)),
        }]);
        let rotate = motion_step(vec![Motion::RotateGroup {
            atoms: group.clone(),
            center: point(50.0, 50.0),
            degrees: -180.0,
        }]);
        let mut translated = original.clone();
        apply_motion(&mut translated, &translate, 0.5).unwrap();
        assert_eq!(translated.atoms[0].position, point(65.0, 60.0));
        assert_eq!(translated.atoms[1].position, point(95.0, 60.0));
        assert_eq!(translated.atoms[0].marks, original.atoms[0].marks);

        let mut rotated = original.clone();
        apply_motion(&mut rotated, &rotate, 0.5).unwrap();
        assert_eq!(rotated.atoms[0].position, point(40.0, 40.0));
        assert_eq!(rotated.atoms[1].position, point(40.0, 10.0));
        assert_eq!(rotated.atoms[0].marks[0].offset, point(-8.0, 0.0));
        assert_eq!(rotated.atoms[2], original.atoms[2]);

        let full_turn = motion_step(vec![Motion::RotateGroup {
            atoms: group,
            center: point(50.0, 50.0),
            degrees: 360.0,
        }]);
        let mut completed = original.clone();
        apply_motion(&mut completed, &full_turn, 1.0).unwrap();
        assert_eq!(completed, original);
    }

    #[test]
    fn hydrogen_labels_choose_one_native_side_across_different_bond_directions() {
        let mut before = initial_frame();
        before.atoms[0].explicit_hydrogens = Some(1);
        before.atoms[1].position = point(60.0, 10.0);
        update_bounds(&mut before).unwrap();

        let mut after = before.clone();
        after.at_ms = 100;
        after.atoms[1].position = point(90.0, 40.0);
        update_bounds(&mut after).unwrap();

        let preferred_before =
            reaction_hydrogen_sides(&export::scene_from_frame(&before).unwrap()).unwrap();
        assert_eq!(
            preferred_before["source/a"].first(),
            Some(&ReactionHydrogenSide::Right)
        );

        let step = motion_step(Vec::new());
        let trajectory = super::super::trajectory::prepare(&before, &after, &step).unwrap();
        let mut plan = PreparedReaction {
            input: ReactionDocument {
                schema: REACTION_SCHEMA_V2.to_owned(),
                initial: StructureSource::Smiles {
                    smiles: "O".to_owned(),
                },
                canvas: before.canvas.clone(),
                timing: ReactionTiming::default(),
                steps: vec![step],
                highlights: Vec::new(),
            },
            endpoints: vec![before, after],
            trajectories: vec![trajectory],
        };
        assign_hydrogen_sides(&mut plan).unwrap();
        for frame in plan.endpoints {
            assert_eq!(frame.atoms[0].hydrogen_side, Some(HydrogenSide::Left));
            assert_eq!(frame.atoms[1].hydrogen_side, None);
        }
    }

    #[test]
    fn invalid_motion_rejects_the_entire_step_pose() {
        let original = initial_frame();
        let move_a = Motion::MoveAtom {
            atom: atom_id("a"),
            to: point(70.0, 50.0),
            control: None,
        };
        for (invalid, expected) in [
            (move_a.clone(), "more than once"),
            (
                Motion::TranslateGroup {
                    atoms: Vec::new(),
                    by: point(1.0, 2.0),
                    control: None,
                },
                "at least one atom",
            ),
            (
                Motion::MoveAtom {
                    atom: atom_id("unknown"),
                    to: point(10.0, 10.0),
                    control: None,
                },
                "unknown atom source/unknown",
            ),
            (
                Motion::MoveAtom {
                    atom: atom_id("b"),
                    to: point(70.0, 50.0),
                    control: Some(point(f64::NAN, 8.0)),
                },
                "finite coordinates",
            ),
            (
                Motion::MoveAtom {
                    atom: atom_id("b"),
                    to: point(80.0, 50.0),
                    control: Some(point(70.0, -150.0)),
                },
                "outside the 200 x 160 canvas",
            ),
            (
                Motion::RotateGroup {
                    atoms: vec![atom_id("b")],
                    center: point(10.0, 40.0),
                    degrees: 360.0,
                },
                "outside the 200 x 160 canvas",
            ),
        ] {
            let mut frame = original.clone();
            let step = motion_step(vec![move_a.clone(), invalid]);
            let error = apply_motion(&mut frame, &step, 1.0).unwrap_err();
            assert!(error.to_string().contains(expected), "{error}");
            assert_eq!(frame, original);
        }
    }
}
