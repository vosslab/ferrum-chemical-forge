//! Atom label choices, overlap checks and entity attachment.

use super::*;

#[test]
fn molecule_name_uses_native_bold_ink_and_a_raised_charge_within_the_canvas() {
    let mut scene = scene();
    scene.molecule_names.push(ReactionSceneMoleculeName {
        text: "Oxidized NAD\u{207a}".into(),
        x: 320.0,
        y: 440.0,
        size: 32.0,
        color: rgb("00675f"),
    });
    let plan = render_reaction_scene(&scene).expect("named molecule fits the canvas");
    let Some(DocumentRenderOutcomeV1::Root(root)) = plan.outcomes().last() else {
        panic!("expected a name root");
    };
    let DocumentRenderContentV1::Text(text) = root.content() else {
        panic!("expected native text");
    };
    let crate::DocumentTextLayoutV1::Presentation(operation) = text.operation() else {
        panic!("expected positioned text runs");
    };
    let [name, charge] = operation.runs() else {
        panic!("expected baseline name and superscript charge");
    };
    assert!(operation.face().is_entity_label());
    assert_eq!(text.anchor().y() + name.origin().y(), 440.0);
    assert_eq!(charge.text(), "+");
    assert!(charge.origin().y() < name.origin().y());
    assert!(charge.scale().get() < name.scale().get());
    let svg = render_document_plan_to_svg_v1(&plan).expect("SVG with molecule name");
    assert!(svg.artifact().as_str().contains("#00675f"));
    let pixels = scene_pixels(&scene, &plan);
    let row_width = scene.width as usize;
    let mut left = row_width;
    let mut right = 0;
    for (i, pixel) in pixels.as_chunks::<4>().0.iter().enumerate() {
        if *pixel == [0, 0x67, 0x5f, 0xff] {
            left = left.min(i % row_width);
            right = right.max(i % row_width);
        }
    }
    assert!(left < 320 && right > 320);
    assert!(left.midpoint(right).abs_diff(320) <= 2);

    scene.molecule_names[0].x = 0.0;
    assert!(matches!(
        render_reaction_scene(&scene),
        Err(ReactionSceneError::OutsideCanvas { .. })
    ));
}

#[test]
fn hydrogen_side_candidates_retain_native_geometry_and_reject_a_blocked_side() {
    let mut scene = scene();
    let preferred = reaction_hydrogen_sides(&scene).expect("native hydrogen choices");
    assert_eq!(preferred["one/oxygen"], [ReactionHydrogenSide::Left]);
    scene.atoms[0].hydrogen_side = Some(ReactionHydrogenSide::Right);
    assert!(matches!(
        render_reaction_scene(&scene),
        Err(ReactionSceneError::MoleculeIssue { .. })
    ));

    scene.bonds.clear();
    scene.highlights.clear();
    scene.atoms[0].hydrogen_side = None;
    let sides = reaction_hydrogen_sides(&scene).expect("isolated hydrogen choices");
    assert_eq!(
        sides["one/oxygen"],
        [ReactionHydrogenSide::Right, ReactionHydrogenSide::Left]
    );
    scene.atoms[0].hydrogen_side = Some(ReactionHydrogenSide::Left);
    render_reaction_scene(&scene).expect("left side remains available on an isolated atom");
}

#[test]
fn unbonded_atom_labels_must_have_separate_ink() {
    let mut scene = ReactionScene {
        atoms: vec![
            atom("left/oxygen", "O", point(160.0, 240.0)),
            atom("right/nitrogen", "N", point(161.0, 240.0)),
        ],
        bonds: Vec::new(),
        highlights: Vec::new(),
        arrows: Vec::new(),
        ..scene()
    };

    let error = render_reaction_scene(&scene).expect_err("overlapping atom labels");
    assert!(matches!(
        error,
        ReactionSceneError::AtomLabelOverlap { first, second }
            if first == "left/oxygen" && second == "right/nitrogen"
    ));

    scene.atoms[1].position = point(195.0, 240.0);
    render_reaction_scene(&scene).expect("separated core element ink fits");

    scene.atoms[0].explicit_hydrogens = 1;
    scene.atoms[0].hydrogen_side = Some(ReactionHydrogenSide::Right);
    let error = render_reaction_scene(&scene).expect_err("attached hydrogen overlaps nitrogen");
    assert!(matches!(
        error,
        ReactionSceneError::AtomLabelOverlap { first, second }
            if first == "left/oxygen" && second == "right/nitrogen"
    ));

    scene.atoms[0].hydrogen_side = Some(ReactionHydrogenSide::Left);
    render_reaction_scene(&scene).expect("hydrogen on the free side fits");
    let sides = reaction_hydrogen_sides(&scene).expect("unblocked native hydrogen choices");
    assert_eq!(sides["left/oxygen"], [ReactionHydrogenSide::Left]);
}

#[test]
fn terminal_entity_attaches_at_the_facing_letter_and_preserves_its_charge() {
    let mut scene = curved_glyph_scene();
    scene.label_size = 55.0;
    scene.bonds[0].order = 1;
    scene.atoms[0].isotope_mass_number = None;
    scene.atoms[1].entity = Some("Q-2".into());
    scene.atoms[1].formal_charge = 1;
    for (neighbor, attachment) in [
        (point(160.0, 240.0), "Q"),
        (point(380.0, 240.0), "2"),
        (point(270.0, 130.0), "Q-2"),
    ] {
        scene.atoms[0].position = neighbor;
        assert!(line_length(&scene_bond_lines(&scene)[0]) > scene.label_size / 2.0);
        let plan = render_reaction_scene(&scene).unwrap();
        let DocumentRenderOutcomeV1::Root(root) = plan.outcomes().last().unwrap() else {
            panic!("missing molecule")
        };
        let DocumentRenderContentV1::Molecule(molecule) = root.content() else {
            panic!("missing molecule content")
        };
        let RenderBatchContentV4::Atom(atom) = molecule.batches()[2].content() else {
            panic!("missing entity")
        };
        let label = atom.label();
        let runs = label.text().runs();
        assert!(label.text().face().is_entity_label());
        assert_eq!(atom.atom_local_anchor(), scene.atoms[1].position);
        assert_eq!(
            runs[label.core_element_run_index() as usize].text(),
            attachment
        );
        assert_eq!(
            runs.iter().map(crate::TextRun::text).collect::<String>(),
            "Q-2+"
        );
        assert_eq!(
            runs.last().unwrap().script(),
            crate::TextScript::Superscript
        );
    }
    scene.atoms[1].explicit_hydrogens = 1;
    assert!(reaction_hydrogen_sides(&scene).is_err());
}
