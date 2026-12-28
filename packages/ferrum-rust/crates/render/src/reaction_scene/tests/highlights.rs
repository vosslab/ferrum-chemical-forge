//! Rounded atom highlights behind native labels and skeletal positions.

use super::*;

#[test]
fn atom_highlights_cover_full_label_ink_and_round_skeletal_nodes() {
    let mut scene = scene();
    scene.bonds.clear();
    scene.arrows.clear();
    scene.atoms.truncate(2);
    scene.atoms[0].explicit_hydrogens = 2;
    scene.atoms[0].formal_charge = 1;
    scene.atoms[1].skeletal = true;
    scene.highlights = vec![
        ReactionSceneHighlight::Atom {
            atom_id: scene.atoms[0].id.clone(),
            color: rgb("f5c88d"),
        },
        ReactionSceneHighlight::Atom {
            atom_id: scene.atoms[1].id.clone(),
            color: rgb("a8d9ed"),
        },
    ];

    let plan = render_reaction_scene(&scene).expect("charged and skeletal highlighted atoms");
    let [
        _,
        DocumentRenderOutcomeV1::Root(highlights),
        DocumentRenderOutcomeV1::Root(molecule),
    ] = plan.outcomes()
    else {
        panic!("expected highlight and molecule roots");
    };
    let DocumentRenderContentV1::Vector(highlights) = highlights.content() else {
        panic!("expected vector highlights");
    };
    let [label_highlight, node_highlight] = highlights.operations() else {
        panic!("expected one highlight per atom");
    };
    let DocumentRenderContentV1::Molecule(molecule) = molecule.content() else {
        panic!("expected native molecule");
    };
    let RenderBatchContentV4::Atom(label) = molecule.batches()[0].content() else {
        panic!("expected the native charged label");
    };

    let [left, top, right, bottom] = rounded_highlight_bounds(label_highlight);
    let anchor = label.atom_local_anchor();
    let ink = label.label().full_ink_bounds();
    let ink_left = anchor.x() + ink.min_x();
    let ink_top = anchor.y() + ink.min_y();
    let ink_right = anchor.x() + ink.max_x();
    let ink_bottom = anchor.y() + ink.max_y();
    assert!(left < ink_left && top < ink_top && right > ink_right && bottom > ink_bottom);
    assert!((left + right - ink_left - ink_right).abs() < 1e-9);
    assert!((top + bottom - ink_top - ink_bottom).abs() < 1e-9);

    let [left, top, right, bottom] = rounded_highlight_bounds(node_highlight);
    let node = scene.atoms[1].position;
    assert_eq!(node, point((left + right) / 2.0, (top + bottom) / 2.0));

    let pixels = scene_pixels(&scene, &plan);
    let pixel = |x, y| pixels.as_chunks::<4>().0[y * scene.width as usize + x];
    for x in [(ink_left - 2.0).floor(), (ink_right + 2.0).ceil()] {
        for y in [(ink_top - 2.0).floor(), (ink_bottom + 2.0).ceil()] {
            assert_eq!(pixel(x as usize, y as usize), [0xf5, 0xc8, 0x8d, 0xff]);
        }
    }
    assert_eq!(pixel(263, 221), [0xa8, 0xd9, 0xed, 0xff]);
    assert_eq!(pixel(251, 221), [0xfd, 0xf6, 0xf0, 0xff]);
}

fn rounded_highlight_bounds(operation: &DocumentVectorOpV1) -> [f64; 4] {
    use PathCommandV1::{Close, LineTo, MoveTo};

    let Some(
        [
            MoveTo(start),
            LineTo(top),
            _,
            _,
            LineTo(right),
            _,
            _,
            LineTo(bottom),
            _,
            _,
            LineTo(left),
            _,
            _,
            Close,
        ],
    ) = operation.commands()
    else {
        panic!("expected a closed highlight with four straight edges");
    };
    assert!(top.x() - start.x() > 0.25 * (right.x() - left.x()));
    assert!(right.y() - top.y() > 0.0);
    assert!(left.y() < bottom.y());
    [left.x(), top.y(), right.x(), bottom.y()]
}
