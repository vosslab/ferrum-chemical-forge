//! Owned snapshots evaluated in authored canvas points.

use std::collections::BTreeSet;

use ferrum_render::{ReactionHydrogenLayout, ReactionHydrogenSide};

use super::{
    AnimationStyle, BondTransition, FrameBounds, Highlight, HydrogenSide, PreparedReaction,
    ReactionError, ReactionFrame, ReactionStep, choreography, scene, trajectory,
};

/// Sample the reaction in milliseconds, including the final endpoint and hold.
///
/// Each step's motion and annotations begin at its start time. Its graph changes
/// become visible together at the authored chemistry commit, when its arrows
/// disappear. An [`AnimationStyle::Instant`] step keeps its initial frame until
/// its endpoint. Coordinates are in points and rasterize at one pixel per point.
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
        let prepared = &plan.steps[endpoint_index];
        let trajectory = &prepared.trajectory;
        let changes = &prepared.changes;
        trajectory::apply(trajectory, &mut frame, before, after, step, elapsed_ms)?;
        sample_bonds(&mut frame, &changes.bonds, step, elapsed_ms, trajectory);
        frame.highlights = global_highlights(&frame, &plan.input().highlights);
        frame
            .highlights
            .extend(global_highlights(&frame, &step.highlights));
        if elapsed_ms < commit_ms || changes.is_empty() {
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
    let present_bonds: BTreeSet<_> = frame.bonds.iter().map(|bond| bond.bond.key()).collect();
    highlights
        .iter()
        .filter(|highlight| match highlight {
            Highlight::Atom { .. } | Highlight::Region { .. } => true,
            Highlight::Bond { bond, .. } => present_bonds.contains(&bond.key()),
        })
        .cloned()
        .collect()
}

fn sample_bonds(
    frame: &mut ReactionFrame,
    changes: &[super::ReactionBondChange],
    step: &ReactionStep,
    elapsed_ms: u32,
    trajectory: &trajectory::Trajectory,
) {
    let has_cleavage = changes.iter().any(|change| change.after.is_none());
    for change in changes {
        let from_order = change.before.unwrap_or_default();
        let to_order = change.after.unwrap_or_default();
        let visible = match (from_order == 0, to_order == 0) {
            (false, true) => elapsed_ms < step.commit_ms(),
            (true, false) => elapsed_ms >= step.commit_ms(),
            (false, false) => true,
            (true, true) => false,
        };
        let stroke_time = trajectory.stroke_time(step, &change.bond, from_order == 0);
        let timing = choreography::AccentTiming::new(step, change, stroke_time, has_cleavage);
        if let Some(accent) = timing.and_then(|t| t.sample(step, change, elapsed_ms)) {
            frame.accents.push(accent);
        }
        if visible {
            frame.transitions.push(BondTransition {
                bond: change.bond.clone(),
                from_order,
                to_order,
                progress: choreography::transition_progress(
                    step.animation.style,
                    elapsed_ms,
                    // Finish growth at contact so the glint sits on a continuous line.
                    timing
                        .filter(|_| from_order == 0)
                        .map_or(step.duration_ms, |t| t.impact),
                    stroke_time,
                    from_order,
                    to_order,
                ),
            });
        }
    }
}

/// Solve jointly for one side per stable atom across the playback samples.
pub(super) fn assign_hydrogen_sides(plan: &mut PreparedReaction) -> Result<(), ReactionError> {
    if !plan.endpoints.iter().any(|frame| {
        frame
            .atoms
            .iter()
            .any(|atom| atom.explicit_hydrogens.is_some_and(|count| count > 0))
    }) {
        return Ok(());
    }
    let mut layout = ReactionHydrogenLayout::default();
    for at_ms in plan.sample_times_ms() {
        let frame = sample_reaction(plan, at_ms)?;
        if !frame
            .atoms
            .iter()
            .any(|atom| atom.explicit_hydrogens.is_some_and(|count| count > 0))
        {
            continue;
        }

        let scene = scene::scene_from_frame(&frame)?;
        layout.observe(&scene).map_err(|error| {
            ReactionError::Render(format!(
                "hydrogen label layout at {} ms: {error}",
                frame.at_ms
            ))
        })?;
    }
    let selected = layout
        .solve()
        .map_err(|error| ReactionError::Render(error.to_string()))?;
    for frame in &mut plan.endpoints {
        for atom in &mut frame.atoms {
            atom.hydrogen_side = selected.get(atom.id.as_str()).map(|side| match side {
                ReactionHydrogenSide::Left => HydrogenSide::Left,
                ReactionHydrogenSide::Right => HydrogenSide::Right,
                ReactionHydrogenSide::Above => HydrogenSide::Above,
                ReactionHydrogenSide::Below => HydrogenSide::Below,
            });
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
        super::motion::check_canvas_position(position, &frame.canvas, &atom.id)?;
        bounds.min.x = bounds.min.x.min(position.x);
        bounds.min.y = bounds.min.y.min(position.y);
        bounds.max.x = bounds.max.x.max(position.x);
        bounds.max.y = bounds.max.y.max(position.y);
    }
    frame.bounds = bounds;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reaction::{
        ArrowSource, ArrowTarget, AtomId, BondRef, ElectronArrow, FrameAtom, FrameBond, FrameMark,
        Motion, MotionAtoms, Point, REACTION_SCHEMA_V2, ReactionCanvas, ReactionDocument,
        ReactionTiming, StructureSource, changes::StepChanges, motion, types::PreparedStep,
    };

    fn prepared_step(
        before: &ReactionFrame,
        after: &ReactionFrame,
        step: &ReactionStep,
    ) -> PreparedStep {
        let changes = StepChanges::between(before, after);
        let trajectory = trajectory::prepare(before, after, step, &changes.bonds).unwrap();
        PreparedStep {
            trajectory,
            changes,
        }
    }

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
            label_size: ferrum_geometry::drawing_standard::LABEL_SIZE_PT,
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
                haworth: None,
                bond: bond("a", "b"),
                order: 1,
            }],
            stereo: Vec::new(),
            transitions: Vec::new(),
            entities: Vec::new(),
            molecule_names: Vec::new(),
            accents: Vec::new(),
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
        motion::apply(&mut after, &first, 1.0).unwrap();
        update_bounds(&mut after).unwrap();
        after.at_ms = 100;
        after.bonds = vec![FrameBond {
            haworth: None,
            bond: bond("b", "c"),
            order: 2,
        }];
        after.atoms[0].charge = -1;
        let mut final_frame = after.clone();
        final_frame.at_ms = 200;
        let plan = PreparedReaction {
            label_size: before.label_size,
            input: ReactionDocument {
                entities: Vec::new(),
                molecule_names: Vec::new(),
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
            steps: vec![
                prepared_step(&before, &after, &first),
                prepared_step(&after, &final_frame, &motion_step(Vec::new())),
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
        let group = MotionAtoms::Atoms(vec![atom_id("a"), atom_id("b")]);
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
        motion::apply(&mut translated, &translate, 0.5).unwrap();
        assert_eq!(translated.atoms[0].position, point(65.0, 60.0));
        assert_eq!(translated.atoms[1].position, point(95.0, 60.0));
        assert_eq!(translated.atoms[0].marks, original.atoms[0].marks);

        let mut rotated = original.clone();
        motion::apply(&mut rotated, &rotate, 0.5).unwrap();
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
        motion::apply(&mut completed, &full_turn, 1.0).unwrap();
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
            ferrum_render::reaction_hydrogen_sides(&scene::scene_from_frame(&before).unwrap())
                .unwrap();
        assert_eq!(
            preferred_before["source/a"].first(),
            Some(&ReactionHydrogenSide::Right)
        );

        let step = motion_step(Vec::new());
        let prepared = prepared_step(&before, &after, &step);
        let mut plan = PreparedReaction {
            label_size: before.label_size,
            input: ReactionDocument {
                entities: Vec::new(),
                molecule_names: Vec::new(),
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
            steps: vec![prepared],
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
                    atoms: MotionAtoms::Atoms(Vec::new()),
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
                    atoms: MotionAtoms::Atoms(vec![atom_id("b")]),
                    center: point(10.0, 40.0),
                    degrees: 360.0,
                },
                "outside the 200 x 160 canvas",
            ),
        ] {
            let mut frame = original.clone();
            let step = motion_step(vec![move_a.clone(), invalid]);
            let error = motion::apply(&mut frame, &step, 1.0).unwrap_err();
            assert!(error.to_string().contains(expected), "{error}");
            assert_eq!(frame, original);
        }
    }
}
