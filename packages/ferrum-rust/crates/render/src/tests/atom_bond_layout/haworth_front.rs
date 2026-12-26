use super::*;

#[test]
fn haworth_front_forms_emit_source_owned_paths_with_cap_layer_and_direction() {
    let label = atom_bond_metrics()
        .layout_atom_label(
            &AtomLabelFacts::new("N", None, 1, 2).expect("label facts"),
            &atom_bond_font(),
        )
        .expect("label layout")
        .attachment()
        .core_element_ink_bounds();
    let gap = 1.25;
    let q = rendered_haworth_front_batch(BondStyle::HaworthFrontStroke, false);
    let w = rendered_haworth_front_batch(BondStyle::HaworthFrontWedge, false);
    let reversed_w = rendered_haworth_front_batch(BondStyle::HaworthFrontWedge, true);

    let RenderOp::Path(q_path) = &q.operations()[0] else {
        panic!("q1/front must lower to a selectable scene path");
    };
    assert_eq!(q.display_layer(), RenderDisplayLayerV1::HaworthFrontStroke);
    assert!(matches!(q_path.stroke(), Some(stroke)
        if stroke.width() == size(6.0)
            && stroke.paint().export_rgb().as_str() == "224466"
            && stroke.line_cap() == VectorStrokeLineCapV1::Round));
    let [
        ScenePathCommandV3::MoveTo(q_start),
        ScenePathCommandV3::LineTo(q_end),
    ] = q_path.commands()
    else {
        panic!("q1/front has its explicit padded axis")
    };
    // q1's centerline moves 0.35w back after clipping and its round cap adds
    // another 0.5w. The emitted ink, not merely the pre-lowered axis, ends
    // exactly outside each label's required clearance.
    assert!(q_start.x() - 3.0 >= label.max_x() + gap - 1.0e-12);
    assert!(q_end.x() + 3.0 <= 40.0 + label.min_x() - gap + 1.0e-12);

    let RenderOp::Path(w_path) = &w.operations()[0] else {
        panic!("w1/front must lower to a selectable scene path");
    };
    let RenderOp::Path(reversed_w_path) = &reversed_w.operations()[0] else {
        panic!("reversed w1/front must lower to a selectable scene path");
    };
    let [
        ScenePathCommandV3::MoveTo(tip),
        ScenePathCommandV3::LineTo(base),
        ..,
    ] = w_path.commands()
    else {
        panic!("w1/front must preserve the directed tip-to-base edge");
    };
    let [
        ScenePathCommandV3::MoveTo(reversed_tip),
        ScenePathCommandV3::LineTo(reversed_base),
        ..,
    ] = reversed_w_path.commands()
    else {
        panic!("reversed w1/front must preserve the directed tip-to-base edge");
    };
    assert_eq!(w.display_layer(), RenderDisplayLayerV1::HaworthFrontWedge);
    assert!(
        w_path.fill().is_some()
            && w_path
                .commands()
                .iter()
                .any(|command| matches!(command, ScenePathCommandV3::CubicTo { .. }))
            && tip.x() < base.x()
            && reversed_tip.x() > reversed_base.x()
    );
    // w1's filled base extends 0.25w after clipping. The existing 0.5w
    // isotropic reserve keeps its actual painted endpoints outside the gap.
    assert!(tip.x() >= label.max_x() + gap - 1.0e-12);
    assert!(base.x() <= 40.0 + label.min_x() - gap + 1.0e-12);
}
