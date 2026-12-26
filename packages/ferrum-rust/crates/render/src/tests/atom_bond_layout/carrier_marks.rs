use super::*;

#[test]
fn ez_carrier_mark_emits_a_distinct_provenance_bearing_render_operation() {
    let first = atom_target(0x11, "carrier-start", 1, 0.0, 0.0);
    let second = atom_target(0x12, "carrier-end", 3, 40.0, 0.0);
    let central = record_id(RecordKind::Bond, "central-double");
    let carrier = BondRenderTarget::new(
        context(0x13, RecordKind::Bond, "carrier-single", 4),
        record_id(RecordKind::Atom, "carrier-start"),
        record_id(RecordKind::Atom, "carrier-end"),
        BondStyle::NormalSingle,
        TargetVisibility::Visible,
    )
    .expect("carrier target")
    .with_double_bond_carrier_mark(DoubleBondCarrierMarkDirectionV1::Up, true, central.clone())
    .expect("ordinary single bond accepts its explicit E/Z mark");
    let request = AtomBondRenderRequest::new(
        RenderProvenance::new(RenderRevision::new(1).expect("revision"), [7; 32]),
        vec![first, second],
        vec![carrier],
        atom_bond_font(),
        size(1.0),
        size(10.0),
        BondInkClearance::new(size(1.25)),
        paint("112233"),
    )
    .expect("carrier request");

    let plan = build_atom_bond_plan(&request, &atom_bond_metrics()).expect("carrier plan");
    let operations = plan
        .batches()
        .iter()
        .find(|batch| batch.paint_order() == 4)
        .expect("carrier target has one render batch")
        .operations();
    assert!(matches!(operations[0], RenderOp::Line(_)));
    let RenderOp::DoubleBondCarrierMark(mark) = &operations[1] else {
        panic!("E/Z carrier is a dedicated operation, not a double lane or wedge");
    };
    assert_eq!(mark.direction(), DoubleBondCarrierMarkDirectionV1::Up);
    assert_eq!(mark.central_double_bond(), &central);
}

#[test]
fn shared_ez_carrier_emits_one_operation_for_each_central_double_bond() {
    let first = atom_target(0x11, "shared-carrier-start", 1, 0.0, 0.0);
    let second = atom_target(0x12, "shared-carrier-end", 3, 40.0, 0.0);
    let first_central = record_id(RecordKind::Bond, "first-central-double");
    let second_central = record_id(RecordKind::Bond, "second-central-double");
    let carrier = BondRenderTarget::new(
        context(0x13, RecordKind::Bond, "shared-carrier-single", 5),
        record_id(RecordKind::Atom, "shared-carrier-start"),
        record_id(RecordKind::Atom, "shared-carrier-end"),
        BondStyle::NormalSingle,
        TargetVisibility::Visible,
    )
    .expect("carrier target")
    .with_double_bond_carrier_mark(
        DoubleBondCarrierMarkDirectionV1::Up,
        true,
        first_central.clone(),
    )
    .expect("first central double bond accepts the shared carrier")
    .with_double_bond_carrier_mark(
        DoubleBondCarrierMarkDirectionV1::Down,
        false,
        second_central.clone(),
    )
    .expect("second central double bond accepts the shared carrier");
    let request = AtomBondRenderRequest::new(
        RenderProvenance::new(RenderRevision::new(1).expect("revision"), [7; 32]),
        vec![first, second],
        vec![carrier],
        atom_bond_font(),
        size(1.0),
        size(10.0),
        BondInkClearance::new(size(1.25)),
        paint("112233"),
    )
    .expect("carrier request");

    let plan = build_atom_bond_plan(&request, &atom_bond_metrics()).expect("carrier plan");
    let operations = plan
        .batches()
        .iter()
        .find(|batch| batch.paint_order() == 5)
        .expect("carrier target has one render batch")
        .operations();
    assert!(matches!(operations[0], RenderOp::Line(_)));
    let RenderOp::DoubleBondCarrierMark(first_mark) = &operations[1] else {
        panic!("first shared carrier association is a dedicated operation");
    };
    let RenderOp::DoubleBondCarrierMark(second_mark) = &operations[2] else {
        panic!("second shared carrier association is a dedicated operation");
    };
    assert_eq!(first_mark.central_double_bond(), &first_central);
    assert_eq!(first_mark.direction(), DoubleBondCarrierMarkDirectionV1::Up);
    assert_eq!(second_mark.central_double_bond(), &second_central);
    assert_eq!(
        second_mark.direction(),
        DoubleBondCarrierMarkDirectionV1::Down
    );
    assert!(first_mark.z() < second_mark.z());
}

#[test]
fn ez_carrier_mark_uses_opposite_signed_normals_for_its_stored_direction() {
    let carrier = LineOp::new(
        point(0.0, 0.0),
        point(40.0, 0.0),
        size(1.0),
        paint("112233"),
        10,
    )
    .expect("carrier line");
    let central = record_id(RecordKind::Bond, "central-double");
    let up = DoubleBondCarrierMarkOp::from_carrier_line(
        &carrier,
        true,
        DoubleBondCarrierMarkDirectionV1::Up,
        central.clone(),
        11,
    )
    .expect("up carrier mark");
    let down = DoubleBondCarrierMarkOp::from_carrier_line(
        &carrier,
        true,
        DoubleBondCarrierMarkDirectionV1::Down,
        central,
        11,
    )
    .expect("down carrier mark");
    assert!(up.accent_start().y() > 0.0);
    assert!(down.accent_start().y() < 0.0);
    assert_eq!(up.accent_start().x(), down.accent_start().x());
    assert_eq!(up.accent_end().x(), down.accent_end().x());
}

#[test]
fn directed_stereo_bonds_widen_toward_the_authored_end() {
    let forward = rendered_directed_bond_operations(BondStyle::SolidWedge, false);
    let reverse = rendered_directed_bond_operations(BondStyle::SolidWedge, true);
    let forward = forward
        .iter()
        .find_map(|operation| match operation {
            RenderOp::Path(path) => Some(path),
            _ => None,
        })
        .expect("solid wedge must lower to a filled scene path");
    let reverse = reverse
        .iter()
        .find_map(|operation| match operation {
            RenderOp::Path(path) => Some(path),
            _ => None,
        })
        .expect("reversed solid wedge must lower to a filled scene path");
    let [
        ScenePathCommandV3::MoveTo(forward_tip),
        ScenePathCommandV3::LineTo(forward_base_a),
        ScenePathCommandV3::LineTo(forward_base_b),
        ScenePathCommandV3::Close,
    ] = forward.commands()
    else {
        panic!("solid wedge must carry a closed directed outline");
    };
    let [ScenePathCommandV3::MoveTo(reverse_tip), ..] = reverse.commands() else {
        panic!("reversed wedge must retain its source-order tip");
    };
    assert!(forward.fill().is_some() && forward_base_a.x() > forward_tip.x());
    assert!(forward_base_b.x() > forward_tip.x() && reverse_tip.x() > forward_tip.x());

    let hashes = rendered_directed_bond_operations(BondStyle::HashedWedge, false);
    let hashes = hashes
        .iter()
        .map(|operation| match operation {
            RenderOp::Line(line) => line,
            _ => panic!("hashed wedge must lower to finite source-owned strokes"),
        })
        .collect::<Vec<_>>();
    let first = hashes
        .first()
        .expect("hashed wedge has a visible tip stroke");
    let last = hashes
        .last()
        .expect("hashed wedge has a visible base stroke");
    assert!(
        first.start().x().is_finite()
            && first.end().x().is_finite()
            && last.start().x().is_finite()
            && last.end().x().is_finite()
    );
    assert!(
        (last.start().y() - last.end().y()).abs() > (first.start().y() - first.end().y()).abs()
    );
}
