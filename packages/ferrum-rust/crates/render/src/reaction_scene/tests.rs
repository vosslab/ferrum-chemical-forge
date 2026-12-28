use std::io::Cursor;
use std::num::NonZeroU32;

use crate::{
    AtomMarkRenderKind, BondRenderOpV1, LineOp, PngBackgroundV1, PngPixelSizeV1, PositiveFinite,
    RenderBatchContentV4, VectorStrokeLineCapV1, local_png_render_request_v1,
    render_document_plan_to_png_v1, render_document_plan_to_svg_v1,
};

use super::*;

mod hydrogen;

fn point(x: f64, y: f64) -> RenderPoint {
    RenderPoint::new(x, y).expect("finite scene point")
}

fn rgb(value: &str) -> Rgb24 {
    Rgb24::new(value).expect("valid test color")
}

fn atom(id: &str, element: &str, position: RenderPoint) -> ReactionSceneAtom {
    ReactionSceneAtom {
        entity: None,
        skeletal: false,
        id: id.to_owned(),
        element: element.to_owned(),
        explicit_hydrogens: 0,
        formal_charge: 0,
        isotope_mass_number: None,
        position,
        marks: Vec::new(),
        hydrogen_side: None,
    }
}

fn scene() -> ReactionScene {
    let mut oxygen = atom("one/oxygen", "O", point(160.0, 240.0));
    oxygen.explicit_hydrogens = 1;
    oxygen.isotope_mass_number = Some(18);
    let mut nitrogen = atom("two/nitrogen", "N", point(600.0, 250.0));
    nitrogen.marks.push(
        AtomMarkRenderFacts::new(
            AtomMarkRenderKind::DottedElectronpair,
            point(22.0, 0.0),
            0.0,
            PositiveFinite::new(8.0).expect("positive mark extent"),
            false,
            PositiveFinite::new(2.0).expect("positive mark stroke"),
            RenderPaintV3::document_foreground(),
        )
        .expect("valid atom mark"),
    );
    ReactionScene {
        width: 1280,
        height: 640,
        background: rgb("fdf6f0"),
        atoms: vec![
            oxygen,
            atom("one/carbon", "C", point(270.0, 240.0)),
            nitrogen,
        ],
        bonds: vec![ReactionSceneBond {
            first: "one/oxygen".to_owned(),
            second: "one/carbon".to_owned(),
            order: 2,
            style: None,
            transition: None,
        }],
        highlights: vec![
            ReactionSceneHighlight::Atom {
                atom_id: "one/oxygen".to_owned(),
                color: rgb("f5c88d"),
            },
            ReactionSceneHighlight::Bond {
                first: "one/carbon".to_owned(),
                second: "one/oxygen".to_owned(),
                color: rgb("a8d9ed"),
            },
        ],
        arrows: vec![ReactionSceneArrow {
            start: point(160.0, 240.0),
            control: point(350.0, 80.0),
            end: point(600.0, 250.0),
            color: rgb("983388"),
        }],
    }
}

#[test]
fn native_plan_uses_clipped_bonds_outlined_labels_and_ordered_accents() {
    let scene = scene();
    let plan = render_reaction_scene(&scene).expect("renderable reaction");
    assert_eq!(plan.page().width(), f64::from(scene.width));
    let [background, highlights, molecule, arrows] = plan.outcomes() else {
        panic!("four ordered scene layers expected");
    };
    assert_eq!(
        [
            background.paint_order(),
            highlights.paint_order(),
            molecule.paint_order(),
            arrows.paint_order()
        ],
        [0, 1, 2, 3]
    );
    let DocumentRenderOutcomeV1::Root(molecule) = molecule else {
        panic!("expected a paintable molecule root");
    };
    let DocumentRenderContentV1::Molecule(molecule) = molecule.content() else {
        panic!("expected native molecule content");
    };
    let RenderBatchContentV4::Bond(bond) = molecule.batches()[0].content() else {
        panic!("expected native bond first");
    };
    assert_eq!(bond.operations().len(), 2);
    for operation in bond.operations() {
        let BondRenderOpV1::Line(line) = operation else {
            panic!("expected clipped double bond lanes");
        };
        assert!(line.start().x() > 160.0 && line.end().x() < 270.0);
        assert_eq!(line.line_cap(), VectorStrokeLineCapV1::Round);
    }
    let RenderBatchContentV4::Atom(nitrogen) = molecule.batches()[3].content() else {
        panic!("expected native nitrogen label");
    };
    assert_eq!(nitrogen.decorations().len(), 2);

    let DocumentRenderOutcomeV1::Root(arrows) = arrows else {
        panic!("expected a paintable arrow root");
    };
    let DocumentRenderContentV1::Vector(arrows) = arrows.content() else {
        panic!("expected native arrow vector operations");
    };
    let [shaft, head] = arrows.operations() else {
        panic!("expected arrow shaft and head");
    };
    let Some(
        [
            PathCommandV1::MoveTo(start),
            PathCommandV1::CubicTo { end, .. },
        ],
    ) = shaft.commands()
    else {
        panic!("expected quadratic shaft encoded as one cubic segment");
    };
    let Some(PathCommandV1::MoveTo(tip)) = head.commands().and_then(|path| path.first()) else {
        panic!("expected filled terminal head");
    };
    assert_eq!(end, tip);
    assert!(start.x() > 160.0 && start.y() < 240.0);
    assert!(tip.x() < 600.0 && tip.y() < 250.0);

    let svg = render_document_plan_to_svg_v1(&plan).expect("SVG render");
    let svg = svg.artifact().as_str();
    assert!(!svg.contains("<text"));
    let paint_index = |code| svg.find(code).expect("expected scene paint");
    assert!(paint_index("#fdf6f0") < paint_index("#a8d9ed"));
    assert!(paint_index("#f5c88d") < paint_index("#000000"));
    assert!(paint_index("#000000") < paint_index("#983388"));

    let pixels = scene_pixels(&scene, &plan);
    assert_eq!(&pixels[..4], &[0xfd, 0xf6, 0xf0, 0xff]);
    assert!(
        pixels
            .as_chunks::<4>()
            .0
            .contains(&[0x98, 0x33, 0x88, 0xff])
    );
}

#[test]
fn stable_tetrahedral_wedges_use_native_directed_ink() {
    let mut scene = scene();
    scene.highlights.clear();
    scene.arrows.clear();
    scene.bonds[0].order = 1;

    scene.bonds[0].style = Some(ReactionBondStyle::SolidWedge);
    let solid = reaction_bond_operations(&scene);
    assert!(matches!(solid.as_slice(), [BondRenderOpV1::Path(_)]));

    scene.bonds[0].style = Some(ReactionBondStyle::HashedWedge);
    let hashed = reaction_bond_operations(&scene);
    assert!(hashed.len() > 1);
    assert!(
        hashed
            .iter()
            .all(|operation| matches!(operation, BondRenderOpV1::Line(_)))
    );
}

#[test]
fn haworth_front_edges_use_native_paths() {
    let mut scene = scene();
    scene.highlights.clear();
    scene.arrows.clear();
    scene.bonds[0].order = 1;
    scene.atoms[1].skeletal = true;
    scene.atoms[1].explicit_hydrogens = 1;
    assert!(reaction_hydrogen_sides(&scene).is_err());
    scene.atoms[1].explicit_hydrogens = 0;
    for style in [
        ReactionBondStyle::HaworthFrontWedge,
        ReactionBondStyle::HaworthFrontStroke,
    ] {
        scene.bonds[0].style = Some(style);
        assert!(matches!(
            reaction_bond_operations(&scene).as_slice(),
            [BondRenderOpV1::Path(_)]
        ));
    }
}

#[test]
fn bond_highlights_follow_solid_and_hashed_wedge_ink() {
    let mut scene = scene();
    scene.arrows.clear();
    scene
        .highlights
        .retain(|highlight| matches!(highlight, ReactionSceneHighlight::Bond { .. }));
    scene.bonds[0].order = 1;

    scene.bonds[0].style = Some(ReactionBondStyle::SolidWedge);
    let solid = reaction_highlight_operations(&scene);
    assert!(matches!(
        solid.as_slice(),
        [DocumentVectorOpV1::Path { fill: Some(_), .. }]
    ));

    scene.bonds[0].style = Some(ReactionBondStyle::HashedWedge);
    let hashed = reaction_highlight_operations(&scene);
    assert!(hashed.len() > 1);
    assert!(
        hashed
            .iter()
            .all(|operation| matches!(operation, DocumentVectorOpV1::Path { fill: None, .. }))
    );
}

#[test]
fn tetrahedral_wedge_requires_a_stable_single_bond() {
    let mut scene = scene();
    scene.bonds[0].style = Some(ReactionBondStyle::SolidWedge);
    let error = render_reaction_scene(&scene).expect_err("double bond cannot carry a wedge");
    assert!(matches!(
        error,
        ReactionSceneError::InvalidScene(detail)
            if detail.contains("requires a stable single bond")
    ));

    scene.bonds[0].order = 1;
    scene.bonds[0].transition = Some(ReactionBondTransition {
        from_order: 1,
        to_order: 2,
        progress: 0.5,
    });
    let error = render_reaction_scene(&scene).expect_err("transition cannot carry a wedge");
    assert!(matches!(
        error,
        ReactionSceneError::InvalidScene(detail)
            if detail.contains("requires a stable single bond")
    ));
}

fn reaction_bond_operations(scene: &ReactionScene) -> Vec<BondRenderOpV1> {
    let plan = render_reaction_scene(scene).expect("renderable wedge scene");
    let molecule = plan
        .outcomes()
        .iter()
        .find_map(|outcome| {
            let DocumentRenderOutcomeV1::Root(root) = outcome else {
                return None;
            };
            let DocumentRenderContentV1::Molecule(molecule) = root.content() else {
                return None;
            };
            Some(molecule)
        })
        .expect("expected molecule content");
    let Some(bond) = molecule.batches().iter().find_map(|batch| {
        let RenderBatchContentV4::Bond(bond) = batch.content() else {
            return None;
        };
        Some(bond)
    }) else {
        return Vec::new();
    };
    bond.operations().to_vec()
}

fn reaction_highlight_operations(scene: &ReactionScene) -> Vec<DocumentVectorOpV1> {
    let plan = render_reaction_scene(scene).expect("renderable highlighted wedge scene");
    let Some(DocumentRenderOutcomeV1::Root(root)) = plan.outcomes().get(1) else {
        panic!("expected a highlight root");
    };
    let DocumentRenderContentV1::Vector(vector) = root.content() else {
        panic!("expected vector highlights");
    };
    vector.operations().to_vec()
}

fn scene_pixels(scene: &ReactionScene, plan: &DocumentRenderPlanV1) -> Vec<u8> {
    let dimensions = PngPixelSizeV1::new(
        NonZeroU32::new(scene.width).expect("positive pixel width"),
        NonZeroU32::new(scene.height).expect("positive pixel height"),
    );
    let png = render_document_plan_to_png_v1(
        plan,
        local_png_render_request_v1(
            dimensions,
            PngBackgroundV1::Transparent,
            8_000_000,
            4_000_000,
        ),
    )
    .expect("PNG render");
    let mut image = png::Decoder::new(Cursor::new(png.artifact().as_bytes()))
        .read_info()
        .expect("PNG header");
    let mut pixels = vec![0; image.output_buffer_size().expect("PNG frame size")];
    let frame = image.next_frame(&mut pixels).expect("PNG pixels");
    assert_eq!((frame.width, frame.height), (scene.width, scene.height));
    pixels
}

#[test]
fn burst_clears_a_neighboring_oxygen_label() {
    let mut scene = scene();
    scene.arrows.clear();
    scene.bonds.clear();
    scene.highlights.clear();
    scene.atoms = vec![
        atom("left", "P", point(220.0, 240.0)),
        atom("right", "O", point(420.0, 240.0)),
        atom("neighbor", "O", point(320.0, 190.0)),
    ];
    let plain = scene_pixels(&scene, &render_reaction_scene(&scene).unwrap());
    scene.highlights.push(ReactionSceneHighlight::Accent {
        first: "left".to_owned(),
        second: "right".to_owned(),
        phase: ReactionAccent::Burst(0.25),
        intensity: 1.0,
    });
    let accented = scene_pixels(&scene, &render_reaction_scene(&scene).unwrap());
    assert_ne!(plain, accented);
    // Include the empty counter inside the O, where a ray can look like a dot.
    for y in 176..=204 {
        let start = (y * scene.width as usize + 306) * 4;
        assert_eq!(
            plain[start..start + 28 * 4],
            accented[start..start + 28 * 4]
        );
    }
}

#[test]
fn a_bridge_stays_open_when_the_crossing_bond_breaks() {
    let mut scene = scene();
    scene.arrows.clear();
    scene.highlights.clear();
    scene.atoms = vec![
        atom("left", "C", point(140.0, 240.0)),
        atom("right", "C", point(500.0, 240.0)),
        atom("top", "O", point(320.0, 100.0)),
        atom("bottom", "O", point(320.0, 540.0)),
    ];
    let bond = |a: &str, b: &str| ReactionSceneBond {
        first: a.to_owned(),
        second: b.to_owned(),
        order: 1,
        style: None,
        transition: None,
    };
    scene.bonds = vec![bond("left", "right"), bond("top", "bottom")];
    let breaking = ReactionBondTransition {
        from_order: 1,
        to_order: 0,
        progress: 0.15,
    };
    for (order, transition) in [(1, None), (2, None), (1, Some(breaking))] {
        scene.bonds[0].order = order;
        scene.bonds[1].transition = transition;
        let plan = render_reaction_scene(&scene).expect("render crossing");
        let pixels = scene_pixels(&scene, &plan);
        // Scan down the oxygen bond through the crossing. Its two arms
        // and each horizontal lane must be separated by background.
        let column = pixels
            .chunks_exact(scene.width as usize * 4)
            .skip(190)
            .take(100)
            .map(|row| row[320 * 4] < 128)
            .collect::<Vec<_>>();
        let runs = column.chunk_by(|a, b| a == b).filter(|run| run[0]).count();
        assert_eq!(runs, 2 + usize::from(order));
    }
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
fn infeasible_arrows_and_canvas_extents_return_typed_diagnostics() {
    let mut scene = scene();
    scene.arrows[0].control = point(350.0, 240.0);
    assert!(matches!(
        render_reaction_scene(&scene),
        Err(ReactionSceneError::ArrowGeometry { index: 0, .. })
    ));
    scene.arrows.clear();
    scene.atoms[2].position = point(0.0, 240.0);
    assert!(matches!(
        render_reaction_scene(&scene),
        Err(ReactionSceneError::OutsideCanvas {
            width: 1280,
            height: 640
        })
    ));
}

fn scene_bond_lines(scene: &ReactionScene) -> Vec<LineOp> {
    reaction_bond_operations(scene)
        .into_iter()
        .map(|operation| match operation {
            BondRenderOpV1::Line(line) => line,
            _ => panic!("animated normal bond must issue only lines"),
        })
        .collect()
}

fn curved_glyph_scene() -> ReactionScene {
    let mut scene = scene();
    scene.highlights.clear();
    scene.arrows.clear();
    scene.atoms[0].explicit_hydrogens = 0;
    scene.atoms[1] = atom("two/oxygen", "O", point(270.0, 240.0));
    scene.bonds[0].second = "two/oxygen".to_owned();
    scene
}

#[test]
fn entity_clips_to_the_whole_bold_label_and_rejects_attached_hydrogens() {
    let mut scene = curved_glyph_scene();
    scene.bonds[0].order = 1;
    let original = scene_bond_lines(&scene);
    scene.atoms[1].entity = Some("AMP".into());
    let labeled = scene_bond_lines(&scene);
    assert_eq!(original[0].start(), labeled[0].start());
    assert!(labeled[0].end().x() < original[0].end().x() - 15.0);
    let plan = render_reaction_scene(&scene).unwrap();
    let DocumentRenderOutcomeV1::Root(root) = &plan.outcomes()[2] else {
        panic!("missing molecule")
    };
    let DocumentRenderContentV1::Molecule(molecule) = root.content() else {
        panic!("missing molecule content")
    };
    let RenderBatchContentV4::Atom(atom) = molecule.batches()[2].content() else {
        panic!("missing entity")
    };
    assert!(atom.label().text().face().is_entity_label());
    scene.atoms[1].explicit_hydrogens = 1;
    assert!(reaction_hydrogen_sides(&scene).is_err());
}

fn line_length(line: &LineOp) -> f64 {
    point_distance(line.start(), line.end())
}

fn painted_line_length(line: &LineOp) -> f64 {
    let cap_extension = match line.line_cap() {
        VectorStrokeLineCapV1::Butt => 0.0,
        VectorStrokeLineCapV1::Round => line.width().get(),
    };
    line_length(line) + cap_extension
}

fn point_distance(first: RenderPoint, second: RenderPoint) -> f64 {
    (first.x() - second.x()).hypot(first.y() - second.y())
}

fn assert_native_terminal_range(lines: &[LineOp]) {
    for line in lines {
        assert!(
            painted_line_length(line) >= line.width().get() * 2.5,
            "partial fragments must retain a 2.5-stroke painted terminal"
        );
        assert!(
            line.start().x() > 160.0 && line.end().x() < 270.0,
            "every visible terminal must remain inside the native O-glyph clipping corridor"
        );
    }
}

fn painted_center_gap(first: &LineOp, second: &LineOp) -> f64 {
    let centerline_gap = point_distance(first.end(), second.start());
    let cap_overhang = match (first.line_cap(), second.line_cap()) {
        (VectorStrokeLineCapV1::Round, VectorStrokeLineCapV1::Round) => {
            (first.width().get() + second.width().get()) / 2.0
        }
        (VectorStrokeLineCapV1::Butt, VectorStrokeLineCapV1::Butt) => 0.0,
        _ => first.width().get().max(second.width().get()) / 2.0,
    };
    centerline_gap - cap_overhang
}

fn assert_parallel_lanes_have_clear_channels(lines: &[LineOp]) {
    let stroke_width = lines
        .first()
        .expect("parallel lanes include at least one stroke")
        .width()
        .get();
    assert!(
        lines.iter().all(|line| line.width().get() == stroke_width),
        "order transitions retain the native uniform stroke width"
    );
    let mut lane_y = lines
        .iter()
        .map(|line| line.start().y())
        .collect::<Vec<_>>();
    lane_y.sort_by(f64::total_cmp);
    lane_y.dedup_by(|previous, next| (*previous - *next).abs() < 0.000_001);
    for pair in lane_y.windows(2) {
        let clear_channel = pair[1] - pair[0] - stroke_width;
        assert!(
            clear_channel >= stroke_width - 0.000_001,
            "parallel lanes retain at least one stroke width of clear channel"
        );
    }
}

#[test]
fn split_and_growing_bonds_keep_the_native_glyph_endpoints() {
    let mut scene = scene();
    scene.highlights.clear();
    scene.arrows.clear();
    scene.bonds[0].order = 1;
    let full = scene_bond_lines(&scene);

    scene.bonds[0].transition = Some(ReactionBondTransition {
        from_order: 1,
        to_order: 0,
        progress: 0.5,
    });
    let split = scene_bond_lines(&scene);
    assert_eq!(split.len(), 2);
    assert_eq!(split[0].start(), full[0].start());
    assert_eq!(split[1].end(), full[0].end());
    assert!(split[0].end().x() < split[1].start().x());

    scene.bonds[0].transition = Some(ReactionBondTransition {
        from_order: 0,
        to_order: 1,
        progress: 0.5,
    });
    let growing = scene_bond_lines(&scene);
    assert_eq!(growing.len(), 2);
    assert_eq!(growing[0].start(), full[0].start());
    assert_eq!(growing[1].end(), full[0].end());
    assert!(
        growing
            .iter()
            .all(|line| line.line_cap() == VectorStrokeLineCapV1::Round)
    );
}

#[test]
fn positive_split_and_growing_strokes_keep_two_readable_native_tips() {
    let mut scene = curved_glyph_scene();
    scene.bonds[0].order = 1;
    let full = scene_bond_lines(&scene);

    for &(from_order, to_order) in &[(1, 0), (0, 1)] {
        for progress in [0.000_001, 0.01, 0.5, 0.99, 0.999_999] {
            scene.bonds[0].transition = Some(ReactionBondTransition {
                from_order,
                to_order,
                progress,
            });
            let halves = scene_bond_lines(&scene);
            assert_eq!(halves.len(), 2, "positive transition at {progress}");
            assert_eq!(halves[0].start(), full[0].start());
            assert_eq!(halves[1].end(), full[0].end());
            assert!(
                painted_line_length(&halves[0]) >= halves[0].width().get() * 2.5,
                "left terminal must retain 2.5 strokes of final ink at {progress}",
            );
            assert!(
                painted_line_length(&halves[1]) >= halves[1].width().get() * 2.5,
                "right terminal must retain 2.5 strokes of final ink at {progress}",
            );
            assert!(
                painted_center_gap(&halves[0], &halves[1]) >= halves[0].width().get() - 0.000_001,
                "painted center gap must stay open at {progress}",
            );
        }
    }
}

#[test]
fn order_transition_lanes_are_symmetric_and_native_at_endpoints() {
    let mut scene = scene();
    scene.highlights.clear();
    scene.arrows.clear();
    scene.bonds[0].order = 1;
    let single = scene_bond_lines(&scene);

    for &(from, to) in &[(1, 2), (2, 1)] {
        scene.bonds[0].transition = Some(ReactionBondTransition {
            from_order: from,
            to_order: to,
            progress: if from < to { 0.75 } else { 0.25 },
        });
        let double_midpoint = scene_bond_lines(&scene);
        assert_eq!(double_midpoint.len(), 2);
        assert!(double_midpoint[0].start().y() < double_midpoint[1].start().y());
        assert_parallel_lanes_have_clear_channels(&double_midpoint);
    }
    scene.bonds[0].transition = Some(ReactionBondTransition {
        from_order: 1,
        to_order: 2,
        progress: 0.0,
    });
    assert_eq!(scene_bond_lines(&scene), single);

    for &(from, to) in &[(2, 3), (3, 2)] {
        scene.bonds[0].transition = Some(ReactionBondTransition {
            from_order: from,
            to_order: to,
            progress: 0.5,
        });
        let lines = scene_bond_lines(&scene);
        assert!(lines.len() >= 2);
        for line in lines {
            assert!(line.start().x() > 160.0);
            assert!(line.end().x() < 270.0);
        }
        for &(progress, order) in &[(0.0, from), (1.0, to)] {
            scene.bonds[0]
                .transition
                .as_mut()
                .expect("transition")
                .progress = progress;
            let animated = scene_bond_lines(&scene);
            let mut endpoint_scene = scene.clone();
            endpoint_scene.bonds[0].order = order;
            endpoint_scene.bonds[0].transition = None;
            assert_eq!(animated, scene_bond_lines(&endpoint_scene));
        }
    }
}

#[test]
fn dense_transition_sweep_keeps_curved_glyph_tips_clipped_and_lanes_symmetric() {
    for &(from, to) in &[
        (0, 1),
        (1, 0),
        (1, 2),
        (2, 1),
        (1, 3),
        (3, 1),
        (2, 3),
        (3, 2),
    ] {
        let mut animated = curved_glyph_scene();
        animated.bonds[0].order = from.max(to);

        for sample in 0..=100 {
            let progress = f64::from(sample) / 100.0;
            animated.bonds[0].transition = Some(ReactionBondTransition {
                from_order: from,
                to_order: to,
                progress,
            });
            let lines = scene_bond_lines(&animated);

            if sample == 0 || sample == 100 {
                let endpoint_order = if sample == 0 { from } else { to };
                if endpoint_order == 0 {
                    assert!(lines.is_empty(), "an absent endpoint must emit no bond ink");
                    continue;
                }
                let mut endpoint = animated.clone();
                endpoint.bonds[0].order = endpoint_order;
                endpoint.bonds[0].transition = None;
                assert_eq!(lines, scene_bond_lines(&endpoint));
                continue;
            }

            assert_native_terminal_range(&lines);
            if from == 0 || to == 0 {
                assert_eq!(lines.len() % 2, 0, "each partial lane must have two halves");
                let (pairs, []) = lines.as_chunks::<2>() else {
                    panic!("each partial lane must contain exactly two halves");
                };
                for halves in pairs {
                    assert!(
                        painted_center_gap(&halves[0], &halves[1])
                            >= halves[0].width().get() - 0.000_001,
                        "split halves must keep an intentional painted center gap"
                    );
                }
                continue;
            }

            let mut lane_y = lines
                .iter()
                .map(|line| line.start().y())
                .collect::<Vec<_>>();
            lane_y.sort_by(f64::total_cmp);
            let center_lanes = lane_y
                .iter()
                .filter(|lane| (**lane - 240.0).abs() < 0.000_001)
                .count();
            assert!(
                lane_y
                    .first()
                    .zip(lane_y.last())
                    .is_some_and(|(low, high)| { (*low + *high - 480.0).abs() < 0.000_001 }),
                "outer lanes must stay symmetric around the bond axis"
            );
            if from == 1 && to == 2 || from == 2 && to == 1 {
                let lane_progress = if from < to { progress } else { 1.0 - progress };
                if lane_progress <= 0.5 {
                    assert_eq!(lines.len(), 1);
                    assert_eq!(center_lanes, 1);
                } else {
                    assert_eq!(lines.len(), 2);
                    assert_eq!(center_lanes, 0);
                    assert_parallel_lanes_have_clear_channels(&lines);
                }
            } else if from == 1 && to == 3 || from == 3 && to == 1 {
                let lane_progress = if from < to { progress } else { 1.0 - progress };
                if lane_progress <= 5.0 / 7.0 {
                    assert_eq!(lines.len(), 1);
                    assert_eq!(center_lanes, 1);
                } else {
                    assert_eq!(lines.len(), 4);
                    assert_eq!(center_lanes, 2);
                    assert_parallel_lanes_have_clear_channels(&lines);
                }
            } else {
                assert!(
                    center_lanes == 0 || center_lanes >= 2,
                    "the native center lane is either omitted while shorter than a stroke or has both halves"
                );
            }
        }
    }
}

#[test]
fn order_transition_parallel_lanes_snap_to_center_before_revealing_in_both_directions() {
    let mut scene = curved_glyph_scene();
    scene.bonds[0].order = 2;

    let mut separation = |from_order, to_order, progress| {
        scene.bonds[0].transition = Some(ReactionBondTransition {
            from_order,
            to_order,
            progress,
        });
        let lines = scene_bond_lines(&scene);
        let mut lane_positions = lines
            .iter()
            .map(|line| line.start().y())
            .collect::<Vec<_>>();
        lane_positions.sort_by(f64::total_cmp);
        lane_positions
            .last()
            .expect("reaction order transition has a top lane")
            - lane_positions
                .first()
                .expect("reaction order transition has a bottom lane")
    };

    for &(from_order, to_order, increasing) in &[(1, 2, true), (2, 1, false)] {
        let near_start = separation(from_order, to_order, 0.000_001);
        let middle = separation(from_order, to_order, 0.5);
        let near_end = separation(from_order, to_order, 0.999_999);
        if increasing {
            assert!(
                near_start == 0.0 && middle == 0.0 && middle < near_end,
                "{from_order}->{to_order} keeps one centered stroke until its lanes clear"
            );
        } else {
            assert!(
                near_start > middle && middle == 0.0 && middle == near_end,
                "{from_order}->{to_order} merges to one centered stroke before lanes crowd"
            );
        }
    }
}

#[test]
fn order_transitions_keep_clear_channels_or_one_native_centered_stroke_at_every_scale() {
    for &(scale, width, height) in &[(0.5, 640, 320), (1.0, 1280, 640), (2.0, 2560, 1280)] {
        for &(from, to, compact_progress, parallel_progress, parallel_line_count) in &[
            (1, 2, 0.25, 0.75, 2),
            (2, 1, 0.75, 0.25, 2),
            (1, 3, 0.70, 0.75, 4),
            (3, 1, 0.30, 0.25, 4),
        ] {
            let mut scene = curved_glyph_scene();
            scene.width = width;
            scene.height = height;
            scene.bonds[0].order = from.max(to);
            scene.bonds[0].transition = Some(ReactionBondTransition {
                from_order: from,
                to_order: to,
                progress: compact_progress,
            });
            let compact = scene_bond_lines(&scene);
            assert_eq!(compact.len(), 1, "{from}->{to} at scale {scale}");
            assert!((compact[0].start().y() - 240.0).abs() < 0.000_001);

            scene.bonds[0]
                .transition
                .as_mut()
                .expect("transition")
                .progress = parallel_progress;
            let parallel = scene_bond_lines(&scene);
            assert_eq!(
                parallel.len(),
                parallel_line_count,
                "{from}->{to} at scale {scale}"
            );
            for line in &parallel {
                assert!(
                    line.start().x() > 160.0 && line.end().x() < 270.0,
                    "{from}->{to} at scale {scale} retains native glyph clipping"
                );
            }
            assert_parallel_lanes_have_clear_channels(&parallel);
        }
    }
}

#[test]
fn hydrogen_layout_survives_an_omitted_finished_bond_batch() {
    let mut scene = scene();
    scene.highlights.clear();
    scene.arrows.clear();
    scene.bonds[0].order = 1;
    scene.bonds[0].transition = Some(ReactionBondTransition {
        from_order: 1,
        to_order: 0,
        progress: 1.0,
    });
    let sides = reaction_hydrogen_sides(&scene).expect("hydrogen label remains measurable");
    assert!(!sides["one/oxygen"].is_empty());
    render_reaction_scene(&scene).expect("bond-free terminal scene remains renderable");
}
