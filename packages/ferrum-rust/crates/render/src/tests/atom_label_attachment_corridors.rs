//! Cross-style and cross-orientation atom-label attachment behavior.

use ferrum_core::{Identifier, RecordId, RecordKind};
use ferrum_document_projection::DocumentObjectIdV1;

use crate::atom_bond::build_atom_bond_plan;
use crate::render_target::RenderPlanEntryContextV1;
use crate::*;

fn size(value: f64) -> PositiveFinite {
    PositiveFinite::new(value).expect("test size is positive")
}

fn paint() -> RenderPaintV3 {
    RenderPaintV3::authored_rgb24(Rgb24::new("112233").expect("test paint"))
}

fn record_id(kind: RecordKind, id: &str) -> RecordId {
    RecordId::new(kind, Identifier::new(id).expect("test identifier")).expect("test record")
}

fn context(entropy: u8, kind: RecordKind, id: &str, order: u32) -> RenderPlanEntryContextV1 {
    RenderPlanEntryContextV1::new(
        RenderTarget::document_object(DocumentObjectIdV1::from_entropy_bytes([entropy; 16])),
        record_id(kind, id),
        order,
        Some(DocumentObjectIdV1::from_entropy_bytes([0xb6; 16])),
    )
}

fn atom(
    entropy: u8,
    id: &str,
    order: u32,
    position: (f64, f64),
    label: AtomLabelFacts,
) -> AtomRenderTarget {
    AtomRenderTarget::new(
        context(entropy, RecordKind::Atom, id, order),
        RenderPoint::new(position.0, position.1).expect("test position"),
        label,
        TargetVisibility::Visible,
    )
    .expect("test atom")
}

fn terminal_request(
    label: AtomLabelFacts,
    neighbor: AtomLabelFacts,
    direction: (f64, f64),
    style: BondStyle,
) -> AtomBondRenderRequest {
    let first = atom(0x11, "decorated", 1, (0.0, 0.0), label);
    let second = atom(0x12, "plain", 3, direction, neighbor);
    let bond = BondRenderTarget::new(
        context(0x13, RecordKind::Bond, "bond", 2),
        record_id(RecordKind::Atom, "decorated"),
        record_id(RecordKind::Atom, "plain"),
        style,
        TargetVisibility::Visible,
    )
    .expect("test bond");
    AtomBondRenderRequest::new(
        RenderProvenance::new(RenderRevision::new(1).expect("revision"), [7; 32]),
        vec![first, second],
        vec![bond],
        AtomLabelFontProfile::new(FontFace::molecule_label(), size(12.0), paint()),
        size(1.0),
        size(6.0),
        BondInkClearance::new(size(1.25)),
        paint(),
    )
    .expect("test request")
}

#[test]
fn formal_charges_stay_local_across_bond_angles() {
    let environment = FerrumFontEnvironment::load().expect("Next Regular is verified");
    let metrics = VerifiedMoleculeLabelGlyphMetrics::new(&environment).expect("verified metrics");
    let rotating_bonds = (0..12).map(|step| {
        let angle = f64::from(step) * std::f64::consts::FRAC_PI_6;
        ("C", (24.0 * angle.cos(), 24.0 * angle.sin()))
    });
    let angled_bonds = [("N", (20.0, -20.0 * 3.0_f64.sqrt())), ("P", (36.0, -18.0))];
    for (neighbor, direction) in rotating_bonds.chain(angled_bonds) {
        let request = terminal_request(
            AtomLabelFacts::new("O", None, -1, 0).expect("negative oxygen"),
            AtomLabelFacts::new(neighbor, None, 0, 0).expect("neighbor"),
            direction,
            BondStyle::NormalSingle,
        );
        let plan = build_atom_bond_plan(&request, &metrics).expect("test plan");
        assert!(
            plan.issues().is_empty(),
            "{neighbor} at {direction:?}: {:?}",
            plan.issues()
        );
        assert_eq!(plan.batches().len(), 3);
        let RenderBatchContentV4::Atom(oxygen) = plan.batches()[0].content() else {
            panic!("expected an oxygen label");
        };
        let label = oxygen.label();
        let text = label.text();
        let [_, sign] = text.runs() else {
            panic!("expected an oxygen and a charge");
        };
        let ink = metrics
            .run_ink_bounds_at(text.origin(), text.size(), sign)
            .expect("charge ink");
        let core = label.core_element_ink_bounds();
        assert_eq!(sign.text(), "\u{2212}");
        assert_eq!(sign.script(), TextScript::Superscript);
        assert!(
            (ink.min_x() > core.max_x() || ink.max_x() < core.min_x())
                && (ink.max_y() < 0.0 || ink.min_y() > 0.0),
            "{neighbor} at {direction:?}: {ink:?}"
        );
        if neighbor != "C" {
            // The nitro and phosphate bonds leave toward the upper right.
            assert!(ink.max_x() < core.min_x() && ink.max_y() < 0.0);
        }
    }
    for angle in [44.9, 45.0, 45.1, 46.0] {
        assert_charge_between_diagonal_bonds(&metrics, "N", 1, "+", angle);
        assert_charge_between_diagonal_bonds(&metrics, "S", 2, "2+", angle);
    }
}

fn assert_charge_between_diagonal_bonds(
    metrics: &VerifiedMoleculeLabelGlyphMetrics,
    element: &str,
    charge: i8,
    expected_sign: &str,
    angle_degrees: f64,
) {
    let (dy, dx) = angle_degrees.to_radians().sin_cos();
    let center = atom(
        1,
        "center",
        0,
        (0.0, 0.0),
        AtomLabelFacts::new(element, None, charge, 0).expect("charged center"),
    );
    let mut atoms = vec![center];
    let mut bonds = Vec::new();
    for (index, (x, y)) in (0_u8..4).zip([(dx, dy), (-dx, dy), (-dx, -dy), (dx, -dy)]) {
        let neighbor = format!("carbon_{index}");
        atoms.push(
            AtomRenderTarget::new(
                context(index + 2, RecordKind::Atom, &neighbor, u32::from(index) + 1),
                RenderPoint::new(24.0 * x, 24.0 * y).expect("neighbor center"),
                AtomLabelFacts::new("C", None, 0, 0).expect("carbon label"),
                TargetVisibility::SkeletalCarbon,
            )
            .expect("skeletal carbon"),
        );
        bonds.push(
            BondRenderTarget::new(
                context(
                    index + 6,
                    RecordKind::Bond,
                    &format!("bond_{index}"),
                    u32::from(index) + 5,
                ),
                record_id(RecordKind::Atom, "center"),
                record_id(RecordKind::Atom, &neighbor),
                BondStyle::NormalSingle,
                TargetVisibility::Visible,
            )
            .expect("diagonal bond"),
        );
    }
    let request = AtomBondRenderRequest::new(
        RenderProvenance::new(RenderRevision::new(1).expect("revision"), [7; 32]),
        atoms,
        bonds,
        AtomLabelFontProfile::new(FontFace::molecule_label(), size(12.0), paint()),
        size(1.0),
        size(6.0),
        BondInkClearance::new(size(1.25)),
        paint(),
    )
    .expect("test request");
    let plan = build_atom_bond_plan(&request, metrics).expect("test plan");
    assert!(
        plan.issues().is_empty(),
        "{element} at {angle_degrees}: {:?}",
        plan.issues()
    );
    assert_eq!(plan.batches().len(), 5);
    let RenderBatchContentV4::Atom(center) = plan.batches()[0].content() else {
        panic!("expected the charged center");
    };
    let text = center.label().text();
    let [_, sign] = text.runs() else {
        panic!("expected the element and charge");
    };
    assert_eq!(sign.text(), expected_sign);
    assert_eq!(sign.script(), TextScript::Superscript);
    let ink = metrics
        .run_ink_bounds_at(text.origin(), text.size(), sign)
        .expect("charge ink");
    let core = center.label().core_element_ink_bounds();
    let vertical_gap = (core.min_y() - ink.max_y()).max(ink.min_y() - core.max_y());
    assert!(
        (ink.min_x() + ink.max_x()).abs() < 1.0e-9
            && vertical_gap + 1.0e-9 >= text.size().get() * 0.15
            && vertical_gap < core.max_y() - core.min_y(),
        "{element} at {angle_degrees}: charge ink {ink:?}, core ink {core:?}"
    );
}

#[test]
fn decorated_endpoint_admits_every_supported_style_under_eight_rotations() {
    let environment =
        FerrumFontEnvironment::load().expect("bundled Atkinson Hyperlegible Next is verified");
    let metrics = VerifiedMoleculeLabelGlyphMetrics::new(&environment)
        .expect("verified molecule-label metrics");
    let styles = [
        BondStyle::NormalSingle,
        BondStyle::Double,
        BondStyle::Triple,
        BondStyle::SolidWedge,
        BondStyle::HashedWedge,
        BondStyle::HaworthFrontStroke,
        BondStyle::HaworthFrontWedge,
        BondStyle::Bold,
        BondStyle::Dashed,
        BondStyle::Wavy,
    ];
    let directions = [
        (40.0, 0.0),
        (30.0, 30.0),
        (0.0, 40.0),
        (-30.0, 30.0),
        (-40.0, 0.0),
        (-30.0, -30.0),
        (0.0, -40.0),
        (30.0, -30.0),
    ];
    for style in styles {
        for direction in directions {
            let request = terminal_request(
                AtomLabelFacts::new("P", Some(31), 1, 4).expect("decorated label"),
                AtomLabelFacts::new("I", None, 0, 0).expect("plain label"),
                direction,
                style.clone(),
            );
            let plan = build_atom_bond_plan(&request, &metrics).expect("test plan");
            assert!(
                plan.issues().is_empty(),
                "{style:?} at {direction:?}: {:?}",
                plan.issues()
            );
            assert_eq!(plan.batches().len(), 3, "{style:?} at {direction:?}");
        }
    }
}

#[test]
fn materialized_and_displayed_hydrogen_use_the_same_full_size_baseline_glyph() {
    let environment = FerrumFontEnvironment::load().expect("Next Regular is verified");
    let metrics = VerifiedMoleculeLabelGlyphMetrics::new(&environment).expect("verified metrics");
    let nitrogen = atom(
        0x11,
        "nitrogen",
        1,
        (0.0, 0.0),
        AtomLabelFacts::new("N", None, 1, 3).expect("ammonium label"),
    );
    let hydrogen = atom(
        0x12,
        "hydrogen",
        3,
        (40.0, 0.0),
        AtomLabelFacts::new("H", None, 0, 0).expect("materialized hydrogen label"),
    );
    let bond = BondRenderTarget::new(
        context(0x13, RecordKind::Bond, "bond", 2),
        record_id(RecordKind::Atom, "nitrogen"),
        record_id(RecordKind::Atom, "hydrogen"),
        BondStyle::NormalSingle,
        TargetVisibility::Visible,
    )
    .expect("test bond");
    let request = AtomBondRenderRequest::new(
        RenderProvenance::new(RenderRevision::new(1).expect("revision"), [7; 32]),
        vec![nitrogen, hydrogen],
        vec![bond],
        AtomLabelFontProfile::new(FontFace::molecule_label(), size(12.0), paint()),
        size(1.0),
        size(6.0),
        BondInkClearance::new(size(1.25)),
        paint(),
    )
    .expect("test request");
    let plan = build_atom_bond_plan(&request, &metrics).expect("test plan");
    assert!(plan.issues().is_empty(), "{:?}", plan.issues());
    let [nitrogen, bond, hydrogen] = plan.batches() else {
        panic!("expected both labels and a bond batch");
    };
    assert!(matches!(bond.content(), RenderBatchContentV4::Bond(_)));
    let (RenderBatchContentV4::Atom(nitrogen), RenderBatchContentV4::Atom(hydrogen)) =
        (nitrogen.content(), hydrogen.content())
    else {
        panic!("expected atom batches at the bond endpoints");
    };
    let nitrogen = nitrogen.label().text();
    let hydrogen = hydrogen.label().text();
    let [element, displayed_h, count, charge] = nitrogen.runs() else {
        panic!("expected N, H, hydrogen count and charge");
    };
    let [materialized_h] = hydrogen.runs() else {
        panic!("expected a bare H");
    };
    assert_eq!(element.text(), "N");
    for run in [materialized_h, displayed_h] {
        assert_eq!(run.text(), "H");
        assert_eq!(run.script(), TextScript::Baseline);
        assert_eq!(run.scale(), size(1.0));
    }
    assert_eq!(displayed_h.glyphs(), materialized_h.glyphs());
    assert_eq!(displayed_h.origin().y(), element.origin().y());
    assert_eq!(nitrogen.size(), hydrogen.size());
    assert_eq!(count.text(), "3");
    assert_eq!(count.script(), TextScript::Subscript);
    assert!(count.scale().get() < displayed_h.scale().get());
    assert!(count.origin().y() > displayed_h.origin().y());
    assert_eq!(charge.text(), "+");
    assert_eq!(charge.script(), TextScript::Superscript);
}
