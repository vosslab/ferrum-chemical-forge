use std::io::Cursor;
use std::num::NonZeroU32;

use crate::{
    AtomMarkRenderKind, BondRenderOpV1, PngBackgroundV1, PngPixelSizeV1, PositiveFinite,
    RenderBatchContentV4, local_png_render_request_v1, render_document_plan_to_png_v1,
    render_document_plan_to_svg_v1,
};

use super::*;

fn point(x: f64, y: f64) -> RenderPoint {
    RenderPoint::new(x, y).expect("finite scene point")
}

fn rgb(value: &str) -> Rgb24 {
    Rgb24::new(value).expect("valid test color")
}

fn atom(id: &str, element: &str, position: RenderPoint) -> ReactionSceneAtom {
    ReactionSceneAtom {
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

    let dimensions = PngPixelSizeV1::new(
        NonZeroU32::new(scene.width).expect("positive pixel width"),
        NonZeroU32::new(scene.height).expect("positive pixel height"),
    );
    let png = render_document_plan_to_png_v1(
        &plan,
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
    assert_eq!(&pixels[..4], &[0xfd, 0xf6, 0xf0, 0xff]);
    assert!(
        pixels
            .as_chunks::<4>()
            .0
            .contains(&[0x98, 0x33, 0x88, 0xff])
    );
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
