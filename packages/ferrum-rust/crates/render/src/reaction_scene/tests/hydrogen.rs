//! Behavior coverage for jointly placed attached-hydrogen labels.

use std::collections::BTreeMap;

use super::*;

fn hydroxyl(id: &str, x: f64, y: f64) -> ReactionSceneAtom {
    let mut oxygen = atom(id, "O", point(x, y));
    oxygen.explicit_hydrogens = 1;
    oxygen
}

fn blank_scene(atoms: Vec<ReactionSceneAtom>) -> ReactionScene {
    ReactionScene {
        width: 400,
        height: 240,
        label_size: 12.5,
        background: rgb("fdf6f0"),
        molecule_names: Vec::new(),
        atoms,
        bonds: Vec::new(),
        highlights: Vec::new(),
        arrows: Vec::new(),
    }
}

fn apply_sides(scene: &mut ReactionScene, sides: &BTreeMap<String, ReactionHydrogenSide>) {
    for atom in &mut scene.atoms {
        atom.hydrogen_side = sides.get(&atom.id).copied();
    }
}

#[test]
fn joint_layout_separates_neighboring_hydroxyl_labels() {
    let mut scene = blank_scene(vec![
        hydroxyl("left_oh", 170.0, 120.0),
        hydroxyl("right_oh", 183.0, 120.0),
    ]);
    let mut layout = ReactionHydrogenLayout::default();
    layout.observe(&scene).expect("joint candidates");
    let sides = layout.solve().expect("admitted joint placement");
    assert_eq!(sides["left_oh"], ReactionHydrogenSide::Left);
    assert_eq!(sides["right_oh"], ReactionHydrogenSide::Right);
    apply_sides(&mut scene, &sides);
    render_reaction_scene(&scene).expect("separated hydroxyl labels render");
}

#[test]
fn joint_layout_holds_stable_side_across_moving_frames() {
    let first = blank_scene(vec![
        hydroxyl("hydroxyl", 170.0, 120.0),
        atom("neighbor", "N", point(192.0, 120.0)),
    ]);
    let second = blank_scene(vec![
        atom("neighbor", "N", point(152.0, 120.0)),
        hydroxyl("hydroxyl", 170.0, 120.0),
    ]);
    assert_eq!(
        reaction_hydrogen_sides(&first).expect("first local preference")["hydroxyl"][0],
        ReactionHydrogenSide::Left
    );
    assert_eq!(
        reaction_hydrogen_sides(&second).expect("second local preference")["hydroxyl"][0],
        ReactionHydrogenSide::Right
    );
    let mut layout = ReactionHydrogenLayout::default();
    layout.observe(&first).expect("first frame candidates");
    layout.observe(&second).expect("second frame candidates");
    let sides = layout.solve().expect("stable label side");
    assert_eq!(sides["hydroxyl"], ReactionHydrogenSide::Right);
    for mut scene in [first, second] {
        apply_sides(&mut scene, &sides);
        render_reaction_scene(&scene).expect("one fixed side remains valid");
    }
}

#[test]
fn internal_hydrogen_stays_clear_of_both_bonds_and_the_canvas_during_cleavage() {
    let mut nitrogen = atom("amine", "N", point(120.0, 8.5));
    nitrogen.explicit_hydrogens = 1;
    let mut start = blank_scene(vec![
        nitrogen,
        atom("left", "C", point(80.0, 8.5)),
        atom("right", "C", point(160.0, 8.5)),
    ]);
    for id in ["left", "right"] {
        start.bonds.push(ReactionSceneBond {
            first: "amine".to_owned(),
            second: id.to_owned(),
            order: 1,
            style: None,
            transition: None,
        });
    }
    let mut end = start.clone();
    end.bonds.pop();
    end.atoms[0].explicit_hydrogens = 2;

    let mut layout = ReactionHydrogenLayout::default();
    layout.observe(&start).unwrap();
    layout.observe(&end).unwrap();
    let sides = layout.solve().expect("H fits below N in both frames");
    assert_eq!(sides["amine"], ReactionHydrogenSide::Below);
    apply_sides(&mut start, &sides);
    apply_sides(&mut end, &sides);
    let plan = render_reaction_scene(&start).expect("complete C-NH-C");
    let pixels = scene_pixels(&start, &plan);
    for x in [100, 140] {
        assert!(
            pixels[(8 * start.width as usize + x) * 4] < 128,
            "missing C-N stroke"
        );
    }
    render_reaction_scene(&end).expect("C-NH2 remains on the chosen side");
}

#[test]
fn joint_layout_reports_infeasible_pinned_sides() {
    let mut left = hydroxyl("left_oh", 170.0, 120.0);
    left.hydrogen_side = Some(ReactionHydrogenSide::Right);
    let mut right = hydroxyl("right_oh", 183.0, 120.0);
    right.hydrogen_side = Some(ReactionHydrogenSide::Left);
    let scene = blank_scene(vec![left, right]);
    let mut layout = ReactionHydrogenLayout::default();
    layout.observe(&scene).expect("pinned candidates lower");
    assert!(matches!(
        layout.solve(),
        Err(ReactionSceneError::InvalidScene(detail))
            if detail.contains("no collision-free fixed hydrogen sides")
    ));
}

#[test]
fn third_party_bond_eliminates_only_the_colliding_hydrogen_side() {
    let mut scene = blank_scene(vec![
        hydroxyl("hydroxyl", 190.0, 120.0),
        atom("bond_top", "C", point(199.0, 80.0)),
        atom("bond_bottom", "C", point(199.0, 160.0)),
    ]);
    scene.bonds.push(ReactionSceneBond {
        first: "bond_top".to_owned(),
        second: "bond_bottom".to_owned(),
        order: 1,
        style: None,
        transition: None,
    });
    let mut layout = ReactionHydrogenLayout::default();
    layout.observe(&scene).expect("bond-aware candidates");
    let sides = layout.solve().expect("one safe hydrogen side");
    assert_eq!(sides["hydroxyl"], ReactionHydrogenSide::Left);
    apply_sides(&mut scene, &sides);
    render_reaction_scene(&scene).expect("third-party bond remains clear of hydrogen");
}

#[test]
fn opposing_hard_constraints_in_different_frames_are_infeasible() {
    let mut layout = ReactionHydrogenLayout::default();
    for (x, y) in [
        (157.0, 120.0),
        (183.0, 120.0),
        (170.0, 107.0),
        (170.0, 133.0),
    ] {
        let scene = blank_scene(vec![
            hydroxyl("oxygen", 170.0, 120.0),
            atom("neighbor", "N", point(x, y)),
        ]);
        render_reaction_scene(&scene).expect("individually feasible pose");
        layout.observe(&scene).unwrap();
    }
    assert!(layout.solve().is_err());
}

#[test]
fn hydroxyl_avoids_its_own_electron_pair_and_canvas_edge() {
    let mut oxygen = hydroxyl("oxygen", 170.0, 120.0);
    oxygen.marks.push(
        AtomMarkRenderFacts::new(
            AtomMarkRenderKind::DottedElectronpair,
            point(8.0, 0.0),
            0.0,
            PositiveFinite::new(4.0).unwrap(),
            false,
            PositiveFinite::new(1.0).unwrap(),
            RenderPaintV3::document_foreground(),
        )
        .unwrap(),
    );
    let mut scene = blank_scene(vec![oxygen]);
    assert_eq!(
        reaction_hydrogen_sides(&scene).unwrap()["oxygen"][0],
        ReactionHydrogenSide::Left
    );
    scene.atoms[0].marks.clear();
    scene.atoms[0].position = point(393.0, 120.0);
    assert_eq!(
        reaction_hydrogen_sides(&scene).unwrap()["oxygen"],
        [ReactionHydrogenSide::Left]
    );
    render_reaction_scene(&scene).expect("H faces inward");
}
