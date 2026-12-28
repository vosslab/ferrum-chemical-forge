use super::*;

#[test]
fn opaque_label_masks_have_explicit_paint_and_fixed_molecule_plane_order() {
    let first = atom_target(0x11, "a1", 1, 0.0, 0.0);
    let request = AtomBondRenderRequest::new(
        RenderProvenance::new(RenderRevision::new(1).expect("revision"), [2; 32]),
        vec![first],
        vec![],
        atom_bond_font().with_label_mask(paint("ffffff")),
        size(1.0),
        size(6.0),
        BondInkClearance::new(size(1.25)),
        paint("000000"),
    )
    .expect("request");

    let plan = build_atom_bond_plan(&request, &atom_bond_metrics()).expect("plan");
    let operations = plan.batches()[0].operations();
    let RenderOp::Mask(mask) = &operations[0] else {
        panic!("opaque label mask must be explicit");
    };
    let RenderOp::Text(text) = &operations[1] else {
        panic!("label text must follow its mask");
    };
    assert_eq!(mask.z(), 20);
    assert_eq!(text.z(), 30);
    assert_eq!(mask.paint().export_rgb().as_str(), "ffffff");
}

#[test]
fn atom_bond_builder_rejects_touching_or_overlapping_core_glyph_clips_in_every_direction() {
    let metrics = atom_bond_metrics();
    // Decorations must not determine attachment, so these deliberately place
    // the *structural core glyphs* too close for a visible bond segment.
    for (suffix, x, y) in [("horizontal", 7.0, 0.0), ("diagonal", 4.0, 4.0)] {
        let first = atom_target(0x11, &format!("a1-{suffix}"), 1, 0.0, 0.0);
        let second = atom_target(0x12, &format!("a2-{suffix}"), 3, x, y);
        let bond = BondRenderTarget::new(
            context(0x13, RecordKind::Bond, &format!("b-{suffix}"), 2),
            record_id(RecordKind::Atom, &format!("a1-{suffix}")),
            record_id(RecordKind::Atom, &format!("a2-{suffix}")),
            BondStyle::NormalSingle,
            TargetVisibility::Visible,
        )
        .expect("bond");
        let request = AtomBondRenderRequest::new(
            RenderProvenance::new(RenderRevision::new(10).expect("revision"), [5; 32]),
            vec![first, second],
            vec![bond],
            atom_bond_font(),
            size(1.0),
            size(6.0),
            BondInkClearance::new(size(1.25)),
            paint("000000"),
        )
        .expect("request");
        let plan = build_atom_bond_plan(&request, &metrics).expect("plan");
        assert_eq!(plan.batches().len(), 2, "{suffix}");
        assert!(matches!(
            plan.issues()[0].kind(),
            RenderIssueKind::UnrenderableTarget { reason }
                if reason.contains("no positive visible bond segment")
        ));
    }
}

#[test]
fn deterministic_layout_bounds_describe_the_same_positioned_runs_for_multi_unit_charge() {
    let label = AtomLabelFacts::new("N", None, -3, 2).expect("facts");
    let layout = atom_bond_metrics()
        .layout_atom_label(&label, &atom_bond_font())
        .expect("layout");
    assert_eq!(layout.runs().len(), 4);
    assert_eq!(layout.runs()[2].text(), "2");
    assert_eq!(layout.runs()[2].script(), TextScript::Subscript);
    assert_eq!(layout.runs()[3].text(), "3\u{2212}");
    assert_eq!(layout.runs()[3].script(), TextScript::Superscript);
    assert!(layout.bounds().min_x() <= 0.0);
    assert!(layout.bounds().max_x() >= 0.0);
    assert!(layout.bounds().min_y() <= 0.0);
    assert!(layout.bounds().max_y() >= 0.0);
    // GlyphBounds contains only the exact visible ink. Superscript and
    // subscript baselines may lie outside their outlines, so run origins are
    // deliberately not bounds facts.
}

#[test]
fn atom_bond_builder_returns_explicit_issues_for_invisible_unsupported_and_unrenderable_targets() {
    let visible = atom_target(0x11, "a1", 1, 0.0, 0.0);
    let hidden = AtomRenderTarget::new(
        context(0x12, RecordKind::Atom, "a2", 2),
        point(10.0, 0.0),
        AtomLabelFacts::new("O", None, 0, 0).expect("label facts"),
        TargetVisibility::Hidden {
            reason: "collapsed group".to_owned(),
        },
    )
    .expect("atom target");
    let unsupported = BondRenderTarget::new(
        context(0x13, RecordKind::Bond, "b1", 3),
        record_id(RecordKind::Atom, "a1"),
        record_id(RecordKind::Atom, "a2"),
        BondStyle::Aromatic,
        TargetVisibility::Visible,
    )
    .expect("bond target");
    let missing_endpoint = BondRenderTarget::new(
        context(0x14, RecordKind::Bond, "b2", 4),
        record_id(RecordKind::Atom, "a1"),
        record_id(RecordKind::Atom, "a3"),
        BondStyle::NormalSingle,
        TargetVisibility::Visible,
    )
    .expect("bond target");
    let request = AtomBondRenderRequest::new(
        RenderProvenance::new(RenderRevision::new(2).expect("revision"), [3; 32]),
        vec![visible, hidden],
        vec![unsupported, missing_endpoint],
        atom_bond_font(),
        size(1.0),
        size(6.0),
        BondInkClearance::new(size(1.25)),
        paint("000000"),
    )
    .expect("request");

    let plan = build_atom_bond_plan(&request, &atom_bond_metrics()).expect("plan");
    assert_eq!(plan.batches().len(), 1);
    assert_eq!(plan.issues().len(), 3);
    assert!(matches!(
        plan.issues()[0].kind(),
        RenderIssueKind::UnsupportedFeature { feature } if feature.contains("invisible atom target")
    ));
    assert!(matches!(
        plan.issues()[1].kind(),
        RenderIssueKind::UnsupportedFeature { feature } if feature == "aromatic bond"
    ));
    assert!(matches!(
        plan.issues()[2].kind(),
        RenderIssueKind::UnrenderableTarget { reason } if reason.contains("second bond endpoint")
    ));
}

#[test]
fn skeletal_carbon_is_an_unlabeled_bond_vertex() {
    let carbon = AtomRenderTarget::new(
        context(0x61, RecordKind::Atom, "carbon", 1),
        point(20.0, 20.0),
        AtomLabelFacts::new("C", None, 0, 0).expect("carbon facts"),
        TargetVisibility::SkeletalCarbon,
    )
    .expect("skeletal carbon");
    let oxygen = AtomRenderTarget::new(
        context(0x62, RecordKind::Atom, "oxygen", 3),
        point(60.0, 20.0),
        AtomLabelFacts::new("O", None, 0, 1).expect("hydroxyl facts"),
        TargetVisibility::Visible,
    )
    .expect("oxygen");
    let bond = BondRenderTarget::new(
        context(0x63, RecordKind::Bond, "carbon-oxygen", 2),
        record_id(RecordKind::Atom, "carbon"),
        record_id(RecordKind::Atom, "oxygen"),
        BondStyle::NormalSingle,
        TargetVisibility::Visible,
    )
    .expect("bond");
    let request = AtomBondRenderRequest::new(
        RenderProvenance::new(RenderRevision::new(9).expect("revision"), [9; 32]),
        vec![carbon, oxygen],
        vec![bond],
        atom_bond_font(),
        size(1.0),
        size(6.0),
        BondInkClearance::new(size(1.25)),
        paint("000000"),
    )
    .expect("request");

    let plan = build_atom_bond_plan(&request, &atom_bond_metrics()).expect("plan");
    assert!(plan.issues().is_empty(), "{:?}", plan.issues());
    assert_eq!(plan.batches().len(), 2, "bond and oxygen label only");
    let RenderBatchContentV4::Bond(bond) = plan.batches()[0].content() else {
        panic!("first batch is the C-O bond")
    };
    let [BondRenderOpV1::Line(line)] = bond.operations() else {
        panic!("ordinary C-O bond")
    };
    assert_eq!(line.start(), point(20.0, 20.0));
    assert!(line.end().x() < 60.0);
    let RenderBatchContentV4::Atom(label) = plan.batches()[1].content() else {
        panic!("second batch is oxygen")
    };
    assert_eq!(label.label().text().runs()[0].text(), "O");
}

#[test]
fn skeletal_carbon_preserves_stereochemical_bond_endpoints() {
    for style in [BondStyle::SolidWedge, BondStyle::HashedWedge] {
        let carbon = AtomRenderTarget::new(
            context(0x71, RecordKind::Atom, "carbon", 1),
            point(20.0, 20.0),
            AtomLabelFacts::new("C", None, 0, 0).expect("carbon facts"),
            TargetVisibility::SkeletalCarbon,
        )
        .expect("skeletal carbon");
        let oxygen = AtomRenderTarget::new(
            context(0x72, RecordKind::Atom, "oxygen", 3),
            point(60.0, 20.0),
            AtomLabelFacts::new("O", None, 0, 0).expect("oxygen facts"),
            TargetVisibility::Visible,
        )
        .expect("oxygen");
        let bond = BondRenderTarget::new(
            context(0x73, RecordKind::Bond, "stereo", 2),
            record_id(RecordKind::Atom, "carbon"),
            record_id(RecordKind::Atom, "oxygen"),
            style.clone(),
            TargetVisibility::Visible,
        )
        .expect("stereo bond");
        let request = AtomBondRenderRequest::new(
            RenderProvenance::new(RenderRevision::new(10).expect("revision"), [10; 32]),
            vec![carbon, oxygen],
            vec![bond],
            atom_bond_font(),
            size(1.0),
            size(6.0),
            BondInkClearance::new(size(1.25)),
            paint("000000"),
        )
        .expect("request");

        let plan = build_atom_bond_plan(&request, &atom_bond_metrics()).expect("plan");
        assert!(plan.issues().is_empty(), "{style:?}: {:?}", plan.issues());
        assert_eq!(plan.batches().len(), 2, "{style:?}");
    }
}

#[test]
fn atom_bond_request_requires_typed_kinds_unique_order_and_explicit_label_facts() {
    assert!(AtomLabelFacts::new("cl", None, 0, 0).is_err());
    assert!(
        AtomRenderTarget::new(
            context(0x11, RecordKind::Bond, "b1", 1),
            point(0.0, 0.0),
            AtomLabelFacts::new("C", None, 0, 0).expect("facts"),
            TargetVisibility::Visible,
        )
        .is_err()
    );

    let first = atom_target(0x11, "a1", 1, 0.0, 0.0);
    let second = atom_target(0x12, "a2", 1, 2.0, 0.0);
    assert!(
        AtomBondRenderRequest::new(
            RenderProvenance::new(RenderRevision::new(1).expect("revision"), [6; 32]),
            vec![first, second],
            vec![],
            atom_bond_font(),
            size(1.0),
            size(6.0),
            BondInkClearance::new(size(1.25)),
            paint("000000"),
        )
        .is_err()
    );
}
