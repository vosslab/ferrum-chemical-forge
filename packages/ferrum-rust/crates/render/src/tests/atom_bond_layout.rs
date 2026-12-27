use ferrum_core::{Identifier, RecordId, RecordKind};
use ferrum_document_projection::DocumentObjectIdV1;

use crate::atom_bond::build_atom_bond_plan;
use crate::glyph_metrics::GlyphMetrics;
use crate::render_target::RenderPlanEntryContextV1;
use crate::*;

#[path = "atom_bond_layout/carrier_marks.rs"]
mod carrier_marks;
#[path = "atom_bond_layout/haworth_front.rs"]
mod haworth_front;
#[path = "atom_bond_layout/label_clipping.rs"]
mod label_clipping;
#[path = "atom_bond_layout/skeletal_alkenes.rs"]
mod skeletal_alkenes;

fn record_id(kind: RecordKind, id: &str) -> RecordId {
    let identifier = Identifier::new(id).expect("test source identifier is valid");
    RecordId::new(kind, identifier).expect("test record ID")
}

fn document_object_id(entropy: u8) -> DocumentObjectIdV1 {
    DocumentObjectIdV1::from_entropy_bytes([entropy; 16])
}

fn context(entropy: u8, kind: RecordKind, id: &str, paint_order: u32) -> RenderPlanEntryContextV1 {
    RenderPlanEntryContextV1::new(
        RenderTarget::document_object(document_object_id(entropy)),
        record_id(kind, id),
        paint_order,
        Some(DocumentObjectIdV1::from_entropy_bytes([0xb6; 16])),
    )
}

fn point(x: f64, y: f64) -> RenderPoint {
    RenderPoint::new(x, y).expect("test point is finite")
}

fn size(value: f64) -> PositiveFinite {
    PositiveFinite::new(value).expect("test extent is positive and finite")
}

fn atom_bond_font() -> AtomLabelFontProfile {
    AtomLabelFontProfile::new(FontFace::molecule_label(), size(10.0), paint("000000"))
}

fn paint(value: &str) -> RenderPaintV3 {
    RenderPaintV3::authored_rgb24(Rgb24::new(value).expect("test rgb"))
}

fn atom_bond_metrics() -> VerifiedMoleculeLabelGlyphMetrics {
    let environment =
        FerrumFontEnvironment::load().expect("bundled Atkinson Hyperlegible Next is verified");
    VerifiedMoleculeLabelGlyphMetrics::new(&environment)
        .expect("pure-Rust parser opens verified Atkinson Hyperlegible Next")
}

fn atom_target(entropy: u8, id: &str, paint_order: u32, x: f64, y: f64) -> AtomRenderTarget {
    AtomRenderTarget::new(
        context(entropy, RecordKind::Atom, id, paint_order),
        point(x, y),
        AtomLabelFacts::new("N", None, 1, 2).expect("label facts"),
        TargetVisibility::Visible,
    )
    .expect("atom target")
}

fn rendered_bond_operations(style: BondStyle) -> Vec<RenderOp> {
    let first = atom_target(0x11, "line-a1", 1, 0.0, 0.0);
    let second = atom_target(0x12, "line-a2", 3, 40.0, 0.0);
    let bond = BondRenderTarget::new(
        context(0x13, RecordKind::Bond, "line-bond", 2),
        record_id(RecordKind::Atom, "line-a1"),
        record_id(RecordKind::Atom, "line-a2"),
        style,
        TargetVisibility::Visible,
    )
    .expect("bond target");
    let request = AtomBondRenderRequest::new(
        RenderProvenance::new(RenderRevision::new(1).expect("revision"), [7; 32]),
        vec![first, second],
        vec![bond],
        atom_bond_font(),
        size(1.0),
        size(10.0),
        BondInkClearance::new(size(1.25)),
        paint("112233"),
    )
    .expect("request");
    let plan = build_atom_bond_plan(&request, &atom_bond_metrics()).expect("plan");
    assert!(plan.issues().is_empty(), "{:?}", plan.issues());
    plan.batches()[1].operations().to_vec()
}

fn rendered_bond_lines(style: BondStyle) -> Vec<LineOp> {
    rendered_bond_operations(style)
        .into_iter()
        .map(|operation| match operation {
            RenderOp::Line(line) => line.clone(),
            _ => panic!("bond batch must contain only lines"),
        })
        .collect()
}

#[test]
fn styled_single_bonds_share_normal_label_clipping_before_explicit_lowering() {
    let normal = rendered_bond_lines(BondStyle::NormalSingle);
    let normal = normal.first().expect("normal bond line");
    let bold = rendered_bond_lines(BondStyle::Bold);
    assert_eq!(bold.len(), 1);
    let painted_ends = |line: &LineOp| {
        assert_eq!(line.line_cap(), VectorStrokeLineCapV1::Round);
        let radius = line.width().get() / 2.0;
        (line.start().x() - radius, line.end().x() + radius)
    };
    assert_eq!(painted_ends(&bold[0]), painted_ends(normal));
    assert_eq!(bold[0].width().get(), normal.width().get() * 2.0);

    let dashes = rendered_bond_lines(BondStyle::Dashed);
    assert!(dashes.len() > 1);
    assert_eq!(dashes.first().expect("first dash").start(), normal.start());
    assert_eq!(dashes.last().expect("last dash").end(), normal.end());
    for pair in dashes.windows(2) {
        let (start, end) = painted_ends(&pair[0]);
        assert!((end - start - 3.0).abs() < 1.0e-12);
        assert!(painted_ends(&pair[1]).0 - end >= 3.0);
    }

    let wave = rendered_bond_operations(BondStyle::Wavy);
    assert_eq!(wave.len(), 1);
    let RenderOp::Path(path) = &wave[0] else {
        panic!("wavy bond lowers as one explicit path")
    };
    let ScenePathCommandV3::MoveTo(start) = path.commands()[0] else {
        panic!("wave begins at clipped axis")
    };
    let ScenePathCommandV3::CubicTo { end, .. } = path.commands().last().expect("wave end") else {
        panic!("wave ends in cubic")
    };
    assert_eq!(start, normal.start());
    assert_eq!(*end, normal.end());
}

fn rendered_directed_bond_operations(style: BondStyle, reverse: bool) -> Vec<RenderOp> {
    let first = atom_target(0x11, "directed-a", 1, 0.0, 0.0);
    let second = atom_target(0x12, "directed-b", 3, 40.0, 0.0);
    let bond = BondRenderTarget::new(
        context(0x13, RecordKind::Bond, "directed-bond", 2),
        record_id(
            RecordKind::Atom,
            if reverse { "directed-b" } else { "directed-a" },
        ),
        record_id(
            RecordKind::Atom,
            if reverse { "directed-a" } else { "directed-b" },
        ),
        style,
        TargetVisibility::Visible,
    )
    .expect("directed bond target");
    let request = AtomBondRenderRequest::new(
        RenderProvenance::new(RenderRevision::new(1).expect("revision"), [7; 32]),
        vec![first, second],
        vec![bond],
        atom_bond_font(),
        size(1.0),
        size(10.0),
        BondInkClearance::new(size(1.25)),
        paint("112233"),
    )
    .expect("directed request");
    let plan = build_atom_bond_plan(&request, &atom_bond_metrics()).expect("directed plan");
    assert!(plan.issues().is_empty());
    plan.batches()[1].operations().to_vec()
}

fn rendered_haworth_front_batch(style: BondStyle, reverse: bool) -> RenderBatchV4 {
    let first = atom_target(0x11, "haworth-a", 1, 0.0, 0.0);
    let second = atom_target(0x12, "haworth-b", 3, 40.0, 0.0);
    let bond = BondRenderTarget::new(
        context(0x13, RecordKind::Bond, "haworth-bond", 2),
        record_id(
            RecordKind::Atom,
            if reverse { "haworth-b" } else { "haworth-a" },
        ),
        record_id(
            RecordKind::Atom,
            if reverse { "haworth-a" } else { "haworth-b" },
        ),
        style,
        TargetVisibility::Visible,
    )
    .expect("Haworth bond target")
    .with_appearance(size(1.0), size(10.0), size(6.0), paint("224466"));
    let request = AtomBondRenderRequest::new(
        RenderProvenance::new(RenderRevision::new(1).expect("revision"), [6; 32]),
        vec![first, second],
        vec![bond],
        atom_bond_font(),
        size(1.0),
        size(10.0),
        BondInkClearance::new(size(1.25)),
        paint("112233"),
    )
    .expect("Haworth request");
    let plan = build_atom_bond_plan(&request, &atom_bond_metrics()).expect("Haworth plan");
    assert!(plan.issues().is_empty());
    plan.batches()[1].clone()
}

fn assert_near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1.0e-12,
        "{actual} != {expected}"
    );
}

#[test]
fn atom_bond_request_emits_structured_labels_and_metric_clipped_single_bonds() {
    let first = atom_target(0x11, "a1", 2, 0.0, 0.0);
    let second = atom_target(0x12, "a2", 4, 40.0, 0.0);
    let bond = BondRenderTarget::new(
        context(0x13, RecordKind::Bond, "b1", 3),
        record_id(RecordKind::Atom, "a1"),
        record_id(RecordKind::Atom, "a2"),
        BondStyle::NormalSingle,
        TargetVisibility::Visible,
    )
    .expect("bond target");
    let request = AtomBondRenderRequest::new(
        RenderProvenance::new(RenderRevision::new(1).expect("revision"), [1; 32]),
        vec![first, second],
        vec![bond],
        atom_bond_font(),
        size(1.0),
        size(6.0),
        BondInkClearance::new(size(1.25)),
        paint("112233"),
    )
    .expect("request");

    let plan = build_atom_bond_plan(&request, &atom_bond_metrics()).expect("plan");
    assert!(plan.issues().is_empty());
    assert_eq!(plan.batches().len(), 3);
    assert_eq!(plan.batches()[0].paint_order(), 2);
    assert_eq!(plan.batches()[1].paint_order(), 3);
    assert_eq!(plan.batches()[2].paint_order(), 4);
    assert_eq!(
        plan.batches()[0].target().document_object_id(),
        &document_object_id(0x11)
    );

    let RenderOp::Text(label) = &plan.batches()[0].operations()[0] else {
        panic!("first target must render text");
    };
    assert_eq!(label.runs()[0].text(), "N");
    assert_eq!(label.runs()[0].script(), TextScript::Baseline);
    assert_eq!(label.runs()[1].text(), "H");
    assert_eq!(label.runs()[2].text(), "2");
    assert_eq!(label.runs()[2].script(), TextScript::Subscript);
    assert_eq!(label.runs()[3].text(), "+");
    assert_eq!(label.runs()[3].script(), TextScript::Superscript);

    let RenderOp::Line(line) = &plan.batches()[1].operations()[0] else {
        panic!("middle target must render a line");
    };
    assert!(line.start().x() > 0.0);
    assert!(line.end().x() < 40.0);
    assert!(label.runs()[0].origin().x() < 0.0);
    assert_eq!(label.runs()[0].scale(), size(1.0));
    assert!(label.runs()[2].origin().y() > 0.0);
    assert_eq!(label.runs()[2].scale(), size(0.65));
    assert!(label.runs()[3].origin().y() < 0.0);
    assert_eq!(label.runs()[3].scale(), size(0.65));
    assert!(
        label
            .runs()
            .iter()
            .all(|run| run.glyphs().len() == run.text().chars().count())
    );
    assert_eq!(label.z(), 30);
    assert_eq!(line.z(), 10);
}

#[test]
fn visible_atom_number_is_a_separate_explicit_text_operation() {
    let number_font =
        AtomLabelFontProfile::new(FontFace::molecule_label(), size(9.0), paint("0000c8"));
    let atom = atom_target(0x11, "numbered", 1, 10.0, 20.0).with_number_label(
        AtomNumberLabelFacts::new(27, point(8.0, -12.0), number_font)
            .expect("positive number label"),
    );
    let request = AtomBondRenderRequest::new(
        RenderProvenance::new(RenderRevision::new(1).expect("revision"), [8; 32]),
        vec![atom],
        vec![],
        atom_bond_font(),
        size(1.0),
        size(6.0),
        BondInkClearance::new(size(1.25)),
        paint("000000"),
    )
    .expect("request");

    let plan = build_atom_bond_plan(&request, &atom_bond_metrics()).expect("plan");
    assert!(plan.issues().is_empty());
    let operations = plan.batches()[0].operations();
    assert_eq!(operations.len(), 2);
    let RenderOp::Text(number) = &operations[1] else {
        panic!("second atom-local operation must be the number annotation");
    };
    assert_eq!(number.origin(), point(8.0, -12.0));
    assert_eq!(number.size(), size(9.0));
    assert_eq!(number.paint().export_rgb().as_str(), "0000c8");
    assert_eq!(number.z(), 40);
    assert_eq!(number.runs().len(), 1);
    assert_eq!(number.runs()[0].text(), "27");
    assert_eq!(number.runs()[0].script(), TextScript::Baseline);
    assert_eq!(number.runs()[0].glyphs().len(), 2);
}

#[test]
fn atom_marks_lower_to_closed_semantic_primitives_without_toolkit_defaults() {
    let cases = [
        (AtomMarkRenderKind::Plus, vec!["ellipse", "line", "line"]),
        (AtomMarkRenderKind::Radical, vec!["ellipse"]),
        (AtomMarkRenderKind::Biradical, vec!["ellipse", "ellipse"]),
        (AtomMarkRenderKind::Electronpair, vec!["line"]),
        (
            AtomMarkRenderKind::DottedElectronpair,
            vec!["ellipse", "ellipse"],
        ),
        (AtomMarkRenderKind::PzOrbital, vec!["ellipse", "ellipse"]),
    ];
    for (kind, expected) in cases {
        let mark = AtomMarkRenderFacts::new(
            kind,
            point(8.0, -12.0),
            45.0,
            size(10.0),
            true,
            size(1.0),
            paint("112233"),
        )
        .expect("mark facts");
        let atom = atom_target(0x11, "marked", 1, 10.0, 20.0).with_marks(vec![mark]);
        let request = AtomBondRenderRequest::new(
            RenderProvenance::new(RenderRevision::new(1).expect("revision"), [9; 32]),
            vec![atom],
            vec![],
            atom_bond_font(),
            size(1.0),
            size(6.0),
            BondInkClearance::new(size(1.25)),
            paint("000000"),
        )
        .expect("request");
        let plan = build_atom_bond_plan(&request, &atom_bond_metrics()).expect("plan");
        assert!(plan.issues().is_empty());
        let actual = plan.batches()[0].operations()[1..]
            .iter()
            .map(|operation| match operation {
                RenderOp::Line(_) => "line",
                RenderOp::Ellipse(_) => "ellipse",
                RenderOp::Text(_)
                | RenderOp::Mask(_)
                | RenderOp::Path(_)
                | RenderOp::DoubleBondCarrierMark(_) => "unexpected",
            })
            .collect::<Vec<_>>();
        assert_eq!(actual, expected, "{kind:?}");
    }
}

#[test]
fn normal_double_and_triple_bonds_emit_parallel_symmetric_bounded_lines() {
    for (style, expected_offsets) in [
        (BondStyle::Double, &[-5.0, 5.0][..]),
        (BondStyle::Triple, &[-7.0, 0.0, 7.0][..]),
    ] {
        let lines = rendered_bond_lines(style);
        assert_eq!(lines.len(), expected_offsets.len());
        let shared_start = lines[0].start().x();
        let shared_end = lines[0].end().x();
        for (index, (line, expected_offset)) in
            lines.iter().zip(expected_offsets.iter()).enumerate()
        {
            assert_near(line.start().y(), *expected_offset);
            assert_near(line.end().y(), *expected_offset);
            assert_near(line.start().x(), shared_start);
            assert_near(line.end().x(), shared_end);
            assert!(line.start().x() >= 0.0);
            assert!(line.end().x() <= 40.0);
            assert!(line.start().x() < line.end().x());
            assert_eq!(line.width(), size(1.0));
            assert_eq!(line.paint().export_rgb().as_str(), "112233");
            assert_eq!(line.z(), 10 + i32::try_from(index).expect("small index"));
        }
    }
}

#[test]
fn atom_bond_builder_rejects_coincident_and_extreme_bond_geometry_without_partial_lines() {
    let coincident_first = atom_target(0x11, "a1", 1, 0.0, 0.0);
    let coincident_second = atom_target(0x12, "a2", 2, 0.0, 0.0);
    let extreme_first = atom_target(0x13, "a3", 4, -f64::MAX, 0.0);
    let extreme_second = atom_target(0x14, "a4", 5, f64::MAX, 0.0);
    let coincident = BondRenderTarget::new(
        context(0x15, RecordKind::Bond, "b1", 3),
        record_id(RecordKind::Atom, "a1"),
        record_id(RecordKind::Atom, "a2"),
        BondStyle::NormalSingle,
        TargetVisibility::Visible,
    )
    .expect("bond target");
    let extreme = BondRenderTarget::new(
        context(0x16, RecordKind::Bond, "b2", 6),
        record_id(RecordKind::Atom, "a3"),
        record_id(RecordKind::Atom, "a4"),
        BondStyle::NormalSingle,
        TargetVisibility::Visible,
    )
    .expect("bond target");
    let request = AtomBondRenderRequest::new(
        RenderProvenance::new(RenderRevision::new(3).expect("revision"), [4; 32]),
        vec![
            coincident_first,
            coincident_second,
            extreme_first,
            extreme_second,
        ],
        vec![coincident, extreme],
        atom_bond_font(),
        size(1.0),
        size(6.0),
        BondInkClearance::new(size(1.25)),
        paint("000000"),
    )
    .expect("request");

    let plan = build_atom_bond_plan(&request, &atom_bond_metrics()).expect("plan");
    assert_eq!(plan.batches().len(), 4);
    assert_eq!(plan.issues().len(), 2);
    for issue in plan.issues() {
        assert!(matches!(
            issue.kind(),
            RenderIssueKind::UnrenderableTarget { reason }
                if reason.contains("coincident") || reason.contains("not representable")
        ));
    }
}

#[test]
fn styled_bonds_refuse_degenerate_axes_without_a_normal_line_fallback() {
    for style in [BondStyle::Bold, BondStyle::Dashed, BondStyle::Wavy] {
        let first = atom_target(0x31, "styled-coincident-a", 1, 0.0, 0.0);
        let second = atom_target(0x32, "styled-coincident-b", 3, 0.0, 0.0);
        let bond = BondRenderTarget::new(
            context(0x33, RecordKind::Bond, "styled-coincident-bond", 2),
            record_id(RecordKind::Atom, "styled-coincident-a"),
            record_id(RecordKind::Atom, "styled-coincident-b"),
            style.clone(),
            TargetVisibility::Visible,
        )
        .expect("bond target");
        let request = AtomBondRenderRequest::new(
            RenderProvenance::new(RenderRevision::new(12).expect("revision"), [0x31; 32]),
            vec![first, second],
            vec![bond],
            atom_bond_font(),
            size(1.0),
            size(6.0),
            BondInkClearance::new(size(1.25)),
            paint("000000"),
        )
        .expect("request");
        let plan = build_atom_bond_plan(&request, &atom_bond_metrics()).expect("plan");
        assert_eq!(plan.batches().len(), 2, "{style:?}");
        assert!(matches!(
            plan.issues()[0].kind(),
            RenderIssueKind::UnrenderableTarget { reason } if reason.contains("coincident")
        ));
    }
}

#[test]
fn over_cap_styled_bonds_become_target_issues_without_partial_batches() {
    for style in [BondStyle::Dashed, BondStyle::Wavy] {
        let first = atom_target(0x41, "over-cap-a", 1, 0.0, 0.0);
        let second = atom_target(0x42, "over-cap-b", 3, 1.0e100, 0.0);
        let bond = BondRenderTarget::new(
            context(0x43, RecordKind::Bond, "over-cap-bond", 2),
            record_id(RecordKind::Atom, "over-cap-a"),
            record_id(RecordKind::Atom, "over-cap-b"),
            style.clone(),
            TargetVisibility::Visible,
        )
        .expect("bond target");
        let request = AtomBondRenderRequest::new(
            RenderProvenance::new(RenderRevision::new(13).expect("revision"), [0x41; 32]),
            vec![first, second],
            vec![bond],
            atom_bond_font(),
            size(1.0),
            size(6.0),
            BondInkClearance::new(size(1.25)),
            paint("000000"),
        )
        .expect("request");

        let plan = build_atom_bond_plan(&request, &atom_bond_metrics()).expect("plan");
        assert_eq!(plan.batches().len(), 2, "{style:?}");
        assert_eq!(plan.issues().len(), 1, "{style:?}");
        assert!(matches!(
            plan.issues()[0].kind(),
            RenderIssueKind::UnrenderableTarget { reason }
                if reason.contains("primitive") && reason.contains("cap")
        ));
    }
}

#[test]
fn normal_atom_bonds_render_while_missing_compact_group_geometry_is_a_closed_issue() {
    let first = atom_target(0x11, "first", 1, 0.0, 0.0);
    let second = atom_target(0x12, "second", 2, 40.0, 0.0);
    let normal = BondRenderTarget::new(
        context(0x13, RecordKind::Bond, "normal", 3),
        record_id(RecordKind::Atom, "first"),
        record_id(RecordKind::Atom, "second"),
        BondStyle::NormalSingle,
        TargetVisibility::Visible,
    )
    .expect("normal bond target");
    let exterior = BondRenderTarget::new(
        context(0x14, RecordKind::Bond, "exterior", 4),
        record_id(RecordKind::Atom, "second"),
        record_id(RecordKind::Group, "compact"),
        BondStyle::NormalSingle,
        TargetVisibility::Visible,
    )
    .expect("compact exterior bond target");
    let request = AtomBondRenderRequest::new(
        RenderProvenance::new(RenderRevision::new(1).expect("revision"), [9; 32]),
        vec![first, second],
        vec![normal, exterior],
        atom_bond_font(),
        size(1.0),
        size(6.0),
        BondInkClearance::new(size(1.25)),
        paint("000000"),
    )
    .expect("request");
    let plan = build_atom_bond_plan(&request, &atom_bond_metrics()).expect("plan");
    assert!(plan.batches().iter().any(|batch| batch.paint_order() == 3));
    assert!(matches!(
        plan.issues()[0].kind(),
        RenderIssueKind::UnrenderableTarget { reason }
            if reason.contains("second bond endpoint has no renderable geometry")
    ));
}
