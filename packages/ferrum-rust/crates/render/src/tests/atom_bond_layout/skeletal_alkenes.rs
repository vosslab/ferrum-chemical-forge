//! Regression coverage for the disconnected C=C junctions in skeletal fatty acids and steroids.

use super::*;

fn carbon(n: u8, id: &str, x: f64, y: f64) -> AtomRenderTarget {
    AtomRenderTarget::new(
        context(n, RecordKind::Atom, id, n.into()),
        point(x, y),
        AtomLabelFacts::new("C", None, 0, 0).expect("neutral carbon"),
        TargetVisibility::SkeletalCarbon,
    )
    .expect("skeletal carbon")
}

fn bond(n: u8, id: &str, a: &str, b: &str, style: BondStyle) -> BondRenderTarget {
    BondRenderTarget::new(
        context(n, RecordKind::Bond, id, n.into()),
        record_id(RecordKind::Atom, a),
        record_id(RecordKind::Atom, b),
        style,
        TargetVisibility::Visible,
    )
    .expect("bond")
}

fn render(atoms: Vec<AtomRenderTarget>, bonds: Vec<BondRenderTarget>) -> Vec<Vec<RenderOp>> {
    let request = AtomBondRenderRequest::new(
        RenderProvenance::new(RenderRevision::new(1).expect("revision"), [0x81; 32]),
        atoms,
        bonds,
        atom_bond_font(),
        size(1.0),
        size(4.0),
        BondInkClearance::new(size(1.25)),
        paint("112233"),
    )
    .expect("skeletal request");
    let plan = build_atom_bond_plan(&request, &atom_bond_metrics()).expect("skeletal plan");
    assert!(plan.issues().is_empty(), "{:?}", plan.issues());
    plan.batches()
        .iter()
        .map(|batch| batch.operations())
        .collect()
}

fn alkene(cis: bool, reversed: bool, center: Option<bool>) -> Vec<Vec<RenderOp>> {
    let atoms = vec![
        carbon(1, "left", -15.0, -20.0),
        carbon(2, "a", 0.0, 0.0),
        carbon(3, "b", 40.0, 0.0),
        carbon(4, "right", 55.0, if cis { -20.0 } else { 20.0 }),
    ];
    let carrier = |n, id, a, b| {
        bond(n, id, a, b, BondStyle::NormalSingle)
            .with_double_bond_carrier_mark(
                DoubleBondCarrierMarkDirectionV1::Down,
                true,
                record_id(RecordKind::Bond, "central"),
            )
            .expect("stereo carrier")
    };
    let (a, b) = if reversed { ("b", "a") } else { ("a", "b") };
    let bonds = vec![
        carrier(5, "first", "a", "left"),
        bond(6, "central", a, b, BondStyle::Double).with_double_bond_centering(center),
        carrier(7, "second", "b", "right"),
    ];
    render(atoms, bonds)
}

fn lanes(ops: &[RenderOp]) -> (&LineOp, &LineOp) {
    let [RenderOp::Line(a), RenderOp::Line(b)] = ops else {
        panic!("a double bond needs exactly two lanes");
    };
    (a, b)
}

#[test]
fn skeletal_alkenes_keep_the_backbone_and_trim_only_same_side_ends() {
    for cis in [true, false] {
        let batches = alkene(cis, false, None);
        for carrier in [&batches[0], &batches[2]] {
            let [RenderOp::Line(line)] = carrier.as_slice() else {
                panic!("a skeletal substituent needs one stroke without a redundant carrier tick");
            };
            assert_eq!(line.line_cap(), VectorStrokeLineCapV1::Round);
        }
        let (axis, offset) = lanes(&batches[1]);
        assert_eq!(axis.start(), point(0.0, 0.0));
        assert_eq!(axis.end(), point(40.0, 0.0));
        assert_eq!(offset.start().y(), offset.end().y());
        let above = offset.start().y() < 0.0;
        assert!(!cis || above);
        assert_eq!(offset.start().x() > 0.0, above);
        assert_eq!(offset.end().x() < 40.0, above == cis);

        let reverse = alkene(cis, true, None);
        let (_, reversed) = lanes(&reverse[1]);
        assert_eq!(offset.start(), reversed.end());
        assert_eq!(offset.end(), reversed.start());
    }
}

#[test]
fn explicit_centering_and_labeled_carbonyls_keep_symmetric_lanes() {
    let centered = alkene(true, false, Some(true));
    for carrier in [&centered[0], &centered[2]] {
        assert!(matches!(
            carrier.as_slice(),
            [RenderOp::Line(_), RenderOp::DoubleBondCarrierMark(_)]
        ));
    }
    let oxygen = AtomRenderTarget::new(
        context(2, RecordKind::Atom, "oxygen", 2),
        point(40.0, 0.0),
        AtomLabelFacts::new("O", None, 0, 0).expect("oxygen facts"),
        TargetVisibility::Visible,
    )
    .expect("visible oxygen");
    let carbonyl = render(
        vec![carbon(1, "carbon", 0.0, 0.0), oxygen],
        vec![bond(3, "carbonyl", "carbon", "oxygen", BondStyle::Double)],
    );
    for operations in [&centered[1], &carbonyl[1]] {
        let (a, b) = lanes(operations);
        assert_eq!(a.start().x(), b.start().x());
        assert_eq!(a.end().x(), b.end().x());
        assert_eq!(a.start().y(), -b.start().y());
        assert_eq!(a.end().y(), -b.end().y());
    }
}

#[test]
fn junction_alkenes_keep_the_primary_lane_on_the_skeleton() {
    let exocyclic = render(
        vec![
            carbon(1, "a", 0.0, 0.0),
            carbon(2, "b", 40.0, 0.0),
            carbon(3, "lower", -20.0, -34.0),
            carbon(4, "upper", 0.0, 40.0),
            carbon(5, "right", 60.0, 40.0),
        ],
        vec![
            bond(6, "central", "a", "b", BondStyle::Double),
            bond(7, "lower", "a", "lower", BondStyle::NormalSingle),
            bond(8, "upper", "a", "upper", BondStyle::SolidWedge),
            bond(9, "right", "b", "right", BondStyle::NormalSingle),
        ],
    );
    let (axis, inset) = lanes(&exocyclic[0]);
    assert_eq!(axis.start(), point(0.0, 0.0));
    assert_eq!(axis.end(), point(40.0, 0.0));
    assert_eq!(inset.start().y(), inset.end().y());
    assert!(inset.start().y() > 0.0);
}
