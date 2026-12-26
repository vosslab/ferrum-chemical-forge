use super::super::{
    ArrowSource, ArrowTarget, AtomId, Edit, ElectronArrow, Motion, Point, REACTION_SCHEMA_V1,
    ReactionCanvas, ReactionTiming,
};
use super::*;

const STARTING_CDML: &str = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07">
    <molecule id="water">
        <atom id="o" name="O" explicit_hydrogens="1"><point x="90" y="100"/></atom>
        <atom id="h" name="H" isotope="2"><point x="125" y="100"/></atom>
        <bond id="oh" start="o" end="h" type="n1"/>
    </molecule>
    <molecule id="ammonia">
        <atom id="n" name="N" explicit_hydrogens="3"><point x="240" y="100"/></atom>
    </molecule>
</cdml>"#;

fn atom(id: &str) -> AtomId {
    AtomId(id.into())
}

fn bond(a: &str, b: &str) -> BondRef {
    BondRef {
        a: atom(a),
        b: atom(b),
    }
}

fn proton_transfer() -> ReactionDocument {
    ReactionDocument {
        schema: REACTION_SCHEMA_V1.into(),
        document: STARTING_CDML.into(),
        canvas: ReactionCanvas {
            width: 320,
            height: 200,
            background: "#FFF".into(),
        },
        timing: ReactionTiming {
            fps: 10,
            end_hold_ms: 70,
        },
        steps: vec![ReactionStep {
            duration_ms: 225,
            edits: vec![
                Edit::FormBond {
                    bond: bond("ammonia/n", "water/h"),
                    order: 1,
                },
                Edit::SetCharge {
                    atom: atom("water/o"),
                    charge: -1,
                },
                Edit::SetCharge {
                    atom: atom("ammonia/n"),
                    charge: 1,
                },
                Edit::BreakBond {
                    bond: bond("water/h", "water/o"),
                },
            ],
            motions: vec![Motion::MoveAtom {
                atom: atom("water/h"),
                to: Point { x: 200.0, y: 100.0 },
                control: None,
            }],
            highlights: vec![Highlight::Bond {
                bond: bond("water/h", "water/o"),
                color: "#FFC".into(),
            }],
            arrows: Vec::new(),
        }],
        highlights: vec![Highlight::Bond {
            bond: bond("water/h", "ammonia/n"),
            color: "#CCF".into(),
        }],
    }
}

#[test]
fn proton_transfer_commits_simultaneously_and_preserves_source_endpoints() {
    let input = proton_transfer();
    let prepared = prepare_reaction(input.clone()).expect("mapped covalent transfer");
    let [initial, product] = prepared.endpoints() else {
        panic!("expected an initial and a product endpoint");
    };
    assert_eq!(prepared.input().document, input.document);
    assert_eq!(input.canvas.background, "#FFF");
    assert_eq!(initial.canvas.background, "#ffffff");
    assert_eq!(animation_timestamps(&prepared), [0, 100, 200, 225]);
    assert_eq!(prepared.duration_ms(), 295);
    assert!(initial.highlights.is_empty() && product.highlights.is_empty());

    assert_eq!(initial.bonds.len(), 1);
    assert_eq!(initial.bonds[0].bond, bond("water/o", "water/h"));
    assert_eq!(product.bonds.len(), 1);
    assert_eq!(product.bonds[0].bond, bond("ammonia/n", "water/h"));
    let initial_charges: Vec<_> = initial.atoms.iter().map(|atom| atom.charge).collect();
    let product_charges: Vec<_> = product.atoms.iter().map(|atom| atom.charge).collect();
    assert_eq!(initial_charges, [0, 0, 0]);
    assert_eq!(product_charges, [-1, 0, 1]);
    for (before, after) in initial.atoms.iter().zip(&product.atoms) {
        assert_eq!(before.id, after.id);
        assert_eq!(before.element, after.element);
        assert_eq!(before.isotope, after.isotope);
        assert_eq!(before.explicit_hydrogens, after.explicit_hydrogens);
    }
    assert_eq!(initial.atoms[1].isotope, Some(2));
    assert_eq!(initial.atoms[1].position, Point { x: 125.0, y: 100.0 });
    assert_eq!(product.atoms[1].position, Point { x: 200.0, y: 100.0 });
}

#[test]
fn rejects_charge_imbalance_invalid_edit_sets_and_missing_selector() {
    let mut charge_imbalance = proton_transfer();
    charge_imbalance.steps[0].edits.remove(1);
    assert_invalid(charge_imbalance, "total formal charge changes");

    let mut duplicate = proton_transfer();
    duplicate.steps[0].edits.push(Edit::SetBondOrder {
        bond: bond("water/o", "water/h"),
        order: 2,
    });
    assert_invalid(duplicate, "multiple edits for bond water/o-water/h");

    let mut overvalent = proton_transfer();
    overvalent.steps[0].edits.pop();
    assert_invalid(overvalent, "exceeds supported valence");

    let mut unknown = proton_transfer();
    unknown.steps[0].edits.push(Edit::SetCharge {
        atom: atom("other/h"),
        charge: 0,
    });
    assert_invalid(unknown, "unknown atom other/h");

    let mut early_highlight = proton_transfer();
    early_highlight.steps[0].highlights = early_highlight.highlights.clone();
    assert_invalid(early_highlight, "bond water/h-ammonia/n is absent");
}

#[test]
fn reducing_an_alkene_requires_mapped_hydrogens() {
    let mut input = proton_transfer();
    input.document = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07">
        <molecule id="alkene">
            <atom id="a" name="C"><point x="90" y="100"/></atom>
            <atom id="b" name="C"><point x="130" y="100"/></atom>
            <bond id="cc" start="a" end="b" type="n2"/>
        </molecule>
    </cdml>"#
        .into();
    input.highlights.clear();
    input.steps[0].highlights.clear();
    input.steps[0].motions.clear();
    input.steps[0].edits = vec![Edit::SetBondOrder {
        bond: bond("alkene/a", "alkene/b"),
        order: 1,
    }];
    assert_invalid(input, "change its implicit hydrogen count");
}

#[test]
fn rejects_temporal_canvas_and_color_budget_violations() {
    let mut overflow = proton_transfer();
    overflow.steps[0].duration_ms = u32::MAX;
    assert_invalid(overflow, "final hold overflows");

    let mut zero_duration = proton_transfer();
    zero_duration.steps[0].duration_ms = 0;
    assert_invalid(zero_duration, "step 1 duration must be positive");

    let mut zero_hold = proton_transfer();
    zero_hold.timing.end_hold_ms = 0;
    assert_invalid(zero_hold, "final hold must be in");

    let mut oversized = proton_transfer();
    oversized.canvas.width = 4097;
    assert_invalid(oversized, "canvas dimensions");

    let mut rendering_budget = proton_transfer();
    rendering_budget.canvas.width = 4096;
    rendering_budget.canvas.height = 4096;
    rendering_budget.steps[0].duration_ms = 3100;
    assert_invalid(rendering_budget, "total canvas pixels");

    let mut too_dark = proton_transfer();
    too_dark.canvas.background = "#555".into();
    assert_invalid(too_dark, "canvas background #555");

    let mut bad_highlight = proton_transfer();
    bad_highlight.steps[0].highlights = vec![Highlight::Atom {
        atom: atom("water/o"),
        color: "red".into(),
    }];
    assert_invalid(
        bad_highlight,
        "step 1 highlight color must be opaque RGB hex",
    );
}

#[test]
fn playback_validation_catches_a_collision_between_valid_endpoints() {
    let mut input = proton_transfer();
    input.document = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07">
        <molecule id="moving_water">
            <atom id="o" name="O" explicit_hydrogens="2"><point x="80" y="100"/></atom>
        </molecule>
        <molecule id="still_water">
            <atom id="o" name="O" explicit_hydrogens="2"><point x="160" y="100"/></atom>
        </molecule>
    </cdml>"#
        .into();
    input.highlights.clear();
    input.timing.fps = 2;
    input.steps[0] = ReactionStep {
        duration_ms: 1000,
        edits: Vec::new(),
        motions: vec![Motion::MoveAtom {
            atom: atom("moving_water/o"),
            to: Point { x: 240.0, y: 100.0 },
            control: None,
        }],
        highlights: Vec::new(),
        arrows: Vec::new(),
    };

    let plan = prepare_reaction(input).expect("both endpoint poses are renderable");
    let error = validate_reaction(&plan).expect_err("overlapping water labels during motion");
    assert!(error.to_string().contains("step 1 at 500 ms"), "{error}");
    assert!(error.to_string().contains("overlap"), "{error}");
}

#[test]
fn rejects_source_marks_on_saturated_methane() {
    let mut input = proton_transfer();
    input.document = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07">
        <molecule id="methane">
            <atom id="c" name="C" explicit_hydrogens="4">
                <point x="80" y="100"/>
                <mark type="electronpair" x="90" y="86" size="5" line_width="1"/>
            </atom>
        </molecule>
    </cdml>"#
        .into();
    input.highlights.clear();
    input.steps.clear();
    assert_invalid(
        input,
        "atom methane/c displays 1 electron-pair marks but valence permits 0",
    );
}

#[test]
fn product_mark_count_requires_identifying_a_spent_pair() {
    let mut input = proton_transfer();
    input.document = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07">
        <molecule id="carbonyl">
            <atom id="c" name="C" explicit_hydrogens="2"><point x="95" y="100"/></atom>
            <atom id="o" name="O" explicit_hydrogens="0">
                <point x="150" y="100"/>
                <mark type="electronpair" x="164" y="85" size="5" line_width="1"/>
                <mark type="dotted_electronpair" x="164" y="115" size="5" line_width="1"/>
            </atom>
            <bond id="carbonyl_b1" start="c" end="o" type="n2"/>
        </molecule>
        <molecule id="acid">
            <atom id="h" name="H" charge="1"><point x="240" y="100"/></atom>
        </molecule>
    </cdml>"#
        .into();
    input.highlights.clear();
    input.steps[0] = ReactionStep {
        duration_ms: 225,
        edits: vec![
            Edit::FormBond {
                bond: bond("carbonyl/o", "acid/h"),
                order: 1,
            },
            Edit::SetCharge {
                atom: atom("carbonyl/o"),
                charge: 1,
            },
            Edit::SetCharge {
                atom: atom("acid/h"),
                charge: 0,
            },
        ],
        motions: Vec::new(),
        highlights: Vec::new(),
        arrows: vec![ElectronArrow {
            from: ArrowSource::Atom {
                atom: atom("carbonyl/o"),
                mark: None,
            },
            to: ArrowTarget::FormingBond {
                bond: bond("carbonyl/o", "acid/h"),
            },
            control: Point { x: 173.0, y: 71.0 },
        }],
    };

    assert_invalid(
        input.clone(),
        "atom carbonyl/o displays 2 electron-pair marks but valence permits 1",
    );
    input.steps[0].arrows[0].from = ArrowSource::Atom {
        atom: atom("carbonyl/o"),
        mark: Some("electronpair:0".into()),
    };
    let plan = prepare_reaction(input).expect("explicitly spent electron pair");
    assert_eq!(plan.endpoints()[0].atoms[1].marks.len(), 2);
    let remaining = &plan.endpoints()[1].atoms[1].marks;
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].id, "dotted_electronpair:0");
}

fn assert_invalid(input: ReactionDocument, expected: &str) {
    let error = prepare_reaction(input).expect_err("invalid reaction was accepted");
    assert!(
        matches!(&error, ReactionError::Invalid(detail) if detail.contains(expected)),
        "expected {expected:?} in {error}"
    );
}
