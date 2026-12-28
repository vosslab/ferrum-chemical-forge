use std::collections::BTreeMap;

use super::super::{
    ArrowSource, ArrowTarget, AtomId, BondRef, Edit, ElectronArrow, Motion, Point,
    REACTION_SCHEMA_V2, ReactionCanvas, ReactionEntity, ReactionMoleculeName, ReactionSources,
    ReactionStep, ReactionTiming, StructureSource,
};
use super::*;

const INITIAL: &str = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07"><molecule id="water"><atom id="o" name="O" explicit_hydrogens="1"><point x="90" y="100"/></atom><atom id="h" name="H" isotope="2"><point x="125" y="100"/></atom><bond id="oh" start="o" end="h" type="n1"/></molecule><molecule id="ammonia"><atom id="n" name="N" explicit_hydrogens="3"><point x="240" y="100"/></atom></molecule></cdml>"#;
const PRODUCT: &str = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07"><molecule id="water"><atom id="o" name="O" charge="-1" explicit_hydrogens="1"><point x="90" y="100"/></atom></molecule><molecule id="ammonia"><atom id="n" name="N" charge="1" explicit_hydrogens="3"><point x="240" y="100"/></atom><atom id="h" name="H" isotope="2"><point x="200" y="100"/></atom><bond id="nh" start="n" end="h" type="n1"/></molecule></cdml>"#;
const CARBON: &str = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07"><molecule id="left"><atom id="a" name="C" explicit_hydrogens="4"><point x="80" y="100"/></atom></molecule></cdml>"#;
const RENAMED_CARBON: &str = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07"><molecule id="right"><atom id="z" name="C" explicit_hydrogens="4"><point x="200" y="100"/></atom></molecule></cdml>"#;
const OXYGEN: &str = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07"><molecule id="right"><atom id="z" name="O" explicit_hydrogens="2"><point x="200" y="100"/></atom></molecule></cdml>"#;

fn atom(id: &str) -> AtomId {
    AtomId(id.to_owned())
}
fn bond(a: &str, b: &str) -> BondRef {
    BondRef {
        a: atom(a),
        b: atom(b),
    }
}
fn sources(rows: &[(&str, &str)]) -> BTreeMap<String, String> {
    rows.iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}
fn document(initial: &str, steps: Vec<ReactionStep>) -> ReactionDocument {
    ReactionDocument {
        entities: Vec::new(),
        molecule_names: Vec::new(),
        schema: REACTION_SCHEMA_V2.to_owned(),
        initial: StructureSource::Cdml {
            cdml_file: initial.to_owned(),
        },
        canvas: ReactionCanvas {
            width: 320,
            height: 200,
            background: "#FFF".to_owned(),
        },
        timing: ReactionTiming {
            fps: 10,
            end_hold_ms: 70,
        },
        steps,
        highlights: Vec::new(),
    }
}

#[test]
fn authored_and_standalone_frames_validate_molecule_names() {
    let source_map = sources(&[("initial.cdml", CARBON)]);
    let resolver = ReactionSources::new(&source_map);
    let mut input = document("initial.cdml", Vec::new());
    let valid: ReactionMoleculeName = serde_json::from_value(serde_json::json!({
        "text": "Methane", "x": 80, "y": 150, "size": 24, "color": "#ABC"
    }))
    .unwrap();
    input.molecule_names.push(valid.clone());
    let plan = prepare_reaction(input.clone(), &resolver).unwrap();
    let mut frame = plan.endpoints()[0].clone();
    assert_eq!(frame.molecule_names[0].color, "#aabbcc");
    for invalid in [
        ReactionMoleculeName {
            text: " \n".into(),
            ..valid.clone()
        },
        ReactionMoleculeName {
            x: f64::NAN,
            ..valid.clone()
        },
        ReactionMoleculeName {
            y: 201.0,
            ..valid.clone()
        },
        ReactionMoleculeName {
            size: 0.0,
            ..valid.clone()
        },
        ReactionMoleculeName {
            color: "teal".into(),
            ..valid.clone()
        },
    ] {
        input.molecule_names[0] = invalid.clone();
        assert!(prepare_reaction(input.clone(), &resolver).is_err());
        frame.molecule_names[0] = invalid;
        assert!(scene::render_plan(&frame).is_err());
    }
}

#[test]
fn authored_bond_median_sets_one_label_size_across_canvases_and_frames() {
    let short = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07"><molecule id="m">
        <atom id="c" name="C"><point x="80" y="100"/></atom>
        <atom id="o" name="O"><point x="112" y="100"/></atom>
        <bond id="co" start="c" end="o" type="n1"/>
    </molecule></cdml>"#;
    let long = short.replace("x=\"112\"", "x=\"120\"");
    let sources = sources(&[("short.cdml", short), ("long.cdml", &long)]);
    let to_long = ReactionStep {
        duration_ms: 300,
        to: Some(StructureSource::Cdml {
            cdml_file: "long.cdml".into(),
        }),
        ..ReactionStep::default()
    };
    let computed = ReactionStep {
        duration_ms: 300,
        motions: vec![Motion::MoveAtom {
            atom: atom("m/o"),
            to: Point { x: 116.0, y: 100.0 },
            control: None,
        }],
        ..ReactionStep::default()
    };
    for width in [320, 640] {
        let mut input = document(
            "short.cdml",
            vec![to_long.clone(), computed.clone(), to_long.clone()],
        );
        input.canvas.width = width;
        input.canvas.height = width;
        let plan = prepare_reaction(input, &ReactionSources::new(&sources)).unwrap();
        // The repeated 40 pt target counts twice. The 36 pt motion-only end is excluded.
        assert_eq!(plan.label_size(), 20.0);
        for at_ms in plan
            .sample_times_ms()
            .into_iter()
            .chain([plan.duration_ms()])
        {
            let frame = frames::sample_reaction(&plan, at_ms).unwrap();
            assert_eq!(frame.label_size, plan.label_size());
            let render = scene::render_plan(&frame).unwrap();
            let molecule = render
                .outcomes()
                .iter()
                .find_map(|outcome| {
                    let ferrum_render::DocumentRenderOutcomeV1::Root(root) = outcome else {
                        return None;
                    };
                    let ferrum_render::DocumentRenderContentV1::Molecule(molecule) = root.content()
                    else {
                        return None;
                    };
                    Some(molecule)
                })
                .expect("rendered molecule");
            for batch in molecule.plan().batches() {
                if let ferrum_render::RenderBatchContentV4::Atom(atom) = batch.content() {
                    assert_eq!(atom.label().text().size().get(), 20.0);
                }
            }
        }
    }
}

#[test]
fn ring_opening_releases_depth_at_commit_and_preserves_a_connected_ring() {
    let drawing = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07">
      <molecule id="m" projection="haworth">
        <atom id="a" name="C"><point x="48" y="100"/></atom>
        <atom id="b" name="C"><point x="100" y="66"/></atom>
        <atom id="c" name="C"><point x="100" y="132"/></atom>
        <atom id="d" name="C"><point x="160" y="132"/></atom>
        <atom id="e" name="C"><point x="220" y="100"/></atom>
        <atom id="f" name="C"><point x="160" y="66"/></atom>
        <atom id="g" name="C"><point x="48" y="166"/></atom>
        <bond id="ab" start="a" end="b" type="n1" haworth_position="back"/>
        <bond id="bc" start="b" end="c" type="q1" haworth_position="front"/>
        <bond id="cg" start="c" end="g" type="w1" haworth_position="front"/>
        <bond id="ga" start="g" end="a" type="n1" haworth_position="back"/>
        <bond id="de" start="d" end="e" type="n1" haworth_position="back"/>
        <bond id="ef" start="e" end="f" type="q1" haworth_position="front"/>
        <bond id="fd" start="f" end="d" type="w1" haworth_position="front"/>
        <bond id="cd" start="c" end="d" type="n1"/>
      </molecule>
      </cdml>"#;
    let sources = sources(&[("rings.cdml", drawing)]);
    let step = ReactionStep {
        duration_ms: 400,
        edits: vec![
            Edit::BreakBond {
                bond: bond("m/b", "m/a"),
            },
            Edit::BreakBond {
                bond: bond("m/c", "m/g"),
            },
            Edit::SetBondOrder {
                bond: bond("m/b", "m/c"),
                order: 2,
            },
            Edit::SetBondOrder {
                bond: bond("m/g", "m/a"),
                order: 2,
            },
        ],
        ..ReactionStep::default()
    };
    let plan = prepare_reaction(
        document("rings.cdml", vec![step]),
        &ReactionSources::new(&sources),
    )
    .unwrap();
    let commit = plan.input().steps[0].commit_ms();
    let before = frames::sample_reaction(&plan, commit - 1).unwrap();
    let after = frames::sample_reaction(&plan, commit).unwrap();
    let marked_bonds = |frame: &ReactionFrame| {
        frame
            .bonds
            .iter()
            .filter_map(|bond| bond.haworth.map(|depth| (bond.bond.clone(), depth)))
            .collect::<Vec<_>>()
    };
    let before_marked = marked_bonds(&before);
    assert_eq!(before_marked.len(), 7);
    assert_eq!(marked_bonds(&after), before_marked[4..]);
    assert_eq!(after.bonds.len(), before.bonds.len() - 2);
    assert_eq!(after.label_size, before.label_size);

    let before_scene = scene::scene_from_frame(&before).unwrap();
    let after_scene = scene::scene_from_frame(&after).unwrap();
    let left_front = |scene: &ferrum_render::ReactionScene| {
        scene
            .bonds
            .iter()
            .find(|bond| bond.first == "m/b" && bond.second == "m/c")
            .unwrap()
            .style
    };
    assert_eq!(
        left_front(&before_scene),
        Some(ferrum_render::ReactionBondStyle::HaworthFrontStroke)
    );
    assert_eq!(left_front(&after_scene), None);
    for (before_atom, after_atom) in before_scene.atoms.iter().zip(&after_scene.atoms) {
        assert!(before_atom.skeletal);
        assert_eq!(
            after_atom.skeletal,
            matches!(after_atom.id.as_str(), "m/d" | "m/e" | "m/f")
        );
    }
}

#[test]
fn entity_follows_its_mapped_anchor_without_changing_the_chemical_frame() {
    let sources = sources(&[("initial.cdml", CARBON), ("target.cdml", RENAMED_CARBON)]);
    let mut input = document(
        "initial.cdml",
        vec![ReactionStep {
            duration_ms: 300,
            to: Some(StructureSource::Cdml {
                cdml_file: "target.cdml".into(),
            }),
            atom_map: BTreeMap::from([(atom("left/a"), atom("right/z"))]),
            ..ReactionStep::default()
        }],
    );
    let entity: ReactionEntity =
        serde_json::from_str(r#"{"label":"NAD","anchor":"left/a"}"#).unwrap();
    input.entities.push(entity);
    let plan = prepare_reaction(input, &ReactionSources::new(&sources)).unwrap();
    for at_ms in [0, 150, 300] {
        let sample = frames::sample_reaction(&plan, at_ms).unwrap();
        let frame: ReactionFrame =
            serde_json::from_slice(&serde_json::to_vec(&sample).unwrap()).unwrap();
        assert_eq!(frame.atoms[0].explicit_hydrogens, Some(4));
        let drawing = scene::scene_from_frame(&frame).unwrap();
        let anchor = &drawing.atoms[0];
        assert_eq!(anchor.entity.as_deref(), Some("NAD"));
        assert_eq!(anchor.position.x(), frame.atoms[0].position.x);
        assert_eq!(anchor.explicit_hydrogens, 0);
        assert!(super::super::render_reaction_svg(&frame).is_ok());
    }
}

#[test]
fn entity_attachment_survives_rotation_and_detachment_in_owned_frames() {
    use ferrum_render::ReactionEntityAttachment::{Center, Last};
    let source_map = sources(&[("initial.cdml", INITIAL), ("product.cdml", PRODUCT)]);
    let rotate = ReactionStep {
        duration_ms: 600,
        motions: vec![Motion::RotateGroup {
            atoms: vec![atom("water/h")].into(),
            center: Point { x: 90.0, y: 100.0 },
            degrees: 90.0,
        }],
        ..ReactionStep::default()
    };
    let release = ReactionStep {
        duration_ms: 600,
        to: Some(StructureSource::Cdml {
            cdml_file: "product.cdml".to_owned(),
        }),
        atom_map: BTreeMap::from([
            (atom("water/o"), atom("water/o")),
            (atom("water/h"), atom("ammonia/h")),
            (atom("ammonia/n"), atom("ammonia/n")),
        ]),
        ..ReactionStep::default()
    };
    for (step, expected) in [(rotate, Center), (release, Last)] {
        let mut input = document("initial.cdml", vec![step]);
        input.entities.push(ReactionEntity {
            label: "AB".into(),
            anchor: atom("water/o"),
            members: Vec::new(),
        });
        let plan = prepare_reaction(input, &ReactionSources::new(&source_map)).unwrap();
        for at_ms in [0, 227, 413, 600] {
            let sample = frames::sample_reaction(&plan, at_ms).unwrap();
            let mut wire = serde_json::to_value(&sample).unwrap();
            let frame: ReactionFrame = serde_json::from_value(wire.clone()).unwrap();
            let scene = scene::scene_from_frame(&frame).unwrap();
            assert_eq!(scene.atoms[0].entity_attachment, Some(expected));
            wire["atoms"][0]
                .as_object_mut()
                .unwrap()
                .remove("entity_attachment");
            let old_frame: ReactionFrame = serde_json::from_value(wire).unwrap();
            assert_eq!(
                scene::scene_from_frame(&old_frame).unwrap().atoms[0].entity_attachment,
                Some(Center)
            );
        }
    }
}

#[test]
fn entity_sums_member_charge_and_rejects_hidden_annotations() {
    let mut frame =
        super::super::input::frame_from_cdml(PRODUCT, &ReactionCanvas::default()).unwrap();
    frame.entities.push(ReactionEntity {
        label: "Group".into(),
        anchor: atom("ammonia/h"),
        members: vec![atom("ammonia/n")],
    });
    let drawing = scene::scene_from_frame(&frame).unwrap();
    assert_eq!((frame.atoms.len(), frame.bonds.len()), (3, 1));
    assert_eq!((drawing.atoms.len(), drawing.bonds.len()), (2, 0));
    let group = &drawing.atoms[1];
    assert_eq!(group.entity.as_deref(), Some("Group"));
    assert_eq!(group.formal_charge, 1);
    assert_eq!(group.isotope_mass_number, None);
    frame.highlights.push(Highlight::Atom {
        atom: atom("ammonia/n"),
        color: "#ffd580".into(),
    });
    assert!(
        scene::scene_from_frame(&frame)
            .unwrap_err()
            .to_string()
            .contains("hidden entity")
    );
}

#[test]
fn entities_require_disjoint_connected_atoms_and_visible_attachments() {
    let mut frame =
        super::super::input::frame_from_cdml(INITIAL, &ReactionCanvas::default()).unwrap();
    for (label, anchor, members, error) in [
        ("NAD+", "water/o", vec![], "label"),
        ("NAD", "water/o", vec!["water/missing"], "unknown entity"),
        ("NAD", "water/o", vec!["water/o"], "repeated entity"),
        ("NAD", "water/o", vec!["ammonia/n"], "connected"),
        ("NAD", "ammonia/n", vec!["water/h"], "external bond"),
    ] {
        frame.entities = vec![ReactionEntity {
            label: label.into(),
            anchor: atom(anchor),
            members: members.into_iter().map(atom).collect(),
        }];
        let message = scene::scene_from_frame(&frame).unwrap_err().to_string();
        assert!(message.contains(error), "{message}");
    }
}

#[test]
fn target_derives_proton_transfer_with_stable_identity() {
    let sources = sources(&[("initial.cdml", INITIAL), ("product.cdml", PRODUCT)]);
    let input = document(
        "initial.cdml",
        vec![ReactionStep {
            duration_ms: 600,
            to: Some(StructureSource::Cdml {
                cdml_file: "product.cdml".to_owned(),
            }),
            atom_map: BTreeMap::from([
                (atom("water/o"), atom("water/o")),
                (atom("water/h"), atom("ammonia/h")),
                (atom("ammonia/n"), atom("ammonia/n")),
            ]),
            ..ReactionStep::default()
        }],
    );
    let plan = prepare_reaction(input, &ReactionSources::new(&sources)).expect("target prepares");
    assert_eq!(plan.label_size(), 25.0); // Median 37.5 pt H bond at 1.5 times label size.
    let [start, product] = plan.endpoints() else {
        panic!("two endpoints")
    };
    assert_eq!(
        start.atoms.iter().map(|atom| &atom.id).collect::<Vec<_>>(),
        product
            .atoms
            .iter()
            .map(|atom| &atom.id)
            .collect::<Vec<_>>()
    );
    assert_eq!(product.bonds.len(), 1);
    assert_eq!(product.bonds[0].bond.a.as_str(), "ammonia/n");
    assert_eq!(product.bonds[0].bond.b.as_str(), "water/h");
    assert_eq!([product.atoms[0].charge, product.atoms[2].charge], [-1, 1]);
}

#[test]
fn mapping_reorders_target_and_rejects_mismatch() {
    let source_map = sources(&[("initial.cdml", CARBON), ("target.cdml", RENAMED_CARBON)]);
    let input = document(
        "initial.cdml",
        vec![ReactionStep {
            duration_ms: 300,
            to: Some(StructureSource::Cdml {
                cdml_file: "target.cdml".to_owned(),
            }),
            atom_map: BTreeMap::from([(atom("left/a"), atom("right/z"))]),
            ..ReactionStep::default()
        }],
    );
    let plan = prepare_reaction(input, &ReactionSources::new(&source_map))
        .expect("mapped target prepares");
    assert_eq!(plan.endpoints()[1].atoms[0].id.as_str(), "left/a");
    assert_eq!(
        plan.endpoints()[1].atoms[0].position,
        Point { x: 200.0, y: 100.0 }
    );

    let sources = sources(&[("initial.cdml", CARBON), ("target.cdml", OXYGEN)]);
    let input = document(
        "initial.cdml",
        vec![ReactionStep {
            duration_ms: 300,
            to: Some(StructureSource::Cdml {
                cdml_file: "target.cdml".to_owned(),
            }),
            atom_map: BTreeMap::from([(atom("left/a"), atom("right/z"))]),
            ..ReactionStep::default()
        }],
    );
    assert!(
        prepare_reaction(input, &ReactionSources::new(&sources))
            .expect_err("mismatch accepted")
            .to_string()
            .contains("changes element")
    );
}

#[test]
fn target_and_authored_edits_cannot_compete() {
    let sources = sources(&[("initial.cdml", INITIAL), ("product.cdml", PRODUCT)]);
    let input = document(
        "initial.cdml",
        vec![ReactionStep {
            duration_ms: 300,
            to: Some(StructureSource::Cdml {
                cdml_file: "product.cdml".to_owned(),
            }),
            edits: vec![Edit::SetCharge {
                atom: atom("water/o"),
                charge: -1,
            }],
            ..ReactionStep::default()
        }],
    );
    assert!(
        prepare_reaction(input, &ReactionSources::new(&sources))
            .expect_err("competing edits accepted")
            .to_string()
            .contains("cannot also contain edits")
    );
    let input = document(
        "initial.cdml",
        vec![ReactionStep {
            duration_ms: 300,
            atom_map: BTreeMap::from([(atom("water/o"), atom("water/o"))]),
            ..ReactionStep::default()
        }],
    );
    assert!(
        prepare_reaction(input, &ReactionSources::new(&sources))
            .expect_err("dangling map accepted")
            .to_string()
            .contains("atom_map requires a target")
    );
}

#[test]
fn authored_proton_transfer_is_simultaneous_and_charge_balanced() {
    let sources = sources(&[("initial.cdml", INITIAL)]);
    let edits = vec![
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
            bond: bond("water/o", "water/h"),
        },
    ];
    let forming = Highlight::Bond {
        bond: bond("ammonia/n", "water/h"),
        color: "#15abef".to_owned(),
    };
    let input = document(
        "initial.cdml",
        vec![ReactionStep {
            duration_ms: 300,
            edits: edits.clone(),
            highlights: vec![forming.clone()],
            ..ReactionStep::default()
        }],
    );
    let plan = prepare_reaction(input, &ReactionSources::new(&sources)).expect("transfer prepares");
    let at = |ms| frames::sample_reaction(&plan, ms).expect("transfer frame");
    assert!(at(149).highlights.is_empty());
    assert_eq!(at(150).highlights, [forming]);
    assert_eq!(
        plan.endpoints()[1].bonds[0].bond,
        bond("ammonia/n", "water/h")
    );

    let input = document(
        "initial.cdml",
        vec![ReactionStep {
            duration_ms: 300,
            edits: edits.into_iter().filter(|edit| !matches!(edit, Edit::SetCharge { atom, .. } if atom.as_str() == "water/o")).collect(),
            ..ReactionStep::default()
        }],
    );
    assert!(prepare_reaction(input, &ReactionSources::new(&sources)).is_err());
}

#[test]
fn rejects_invalid_edits_and_unknown_atom_selectors() {
    let sources = sources(&[("initial.cdml", INITIAL)]);
    let input = document(
        "initial.cdml",
        vec![ReactionStep {
            duration_ms: 300,
            edits: vec![Edit::SetCharge {
                atom: atom("missing/atom"),
                charge: 1,
            }],
            ..ReactionStep::default()
        }],
    );
    assert!(
        prepare_reaction(input, &ReactionSources::new(&sources))
            .expect_err("unknown atom accepted")
            .to_string()
            .contains("unknown atom")
    );
}

#[test]
fn alkene_reduction_requires_mapped_hydrogens() {
    let alkene = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07"><molecule id="alkene"><atom id="a" name="C"><point x="90" y="100"/></atom><atom id="b" name="C"><point x="130" y="100"/></atom><bond id="cc" start="a" end="b" type="n2"/></molecule></cdml>"#;
    let sources = sources(&[("alkene.cdml", alkene)]);
    let input = document(
        "alkene.cdml",
        vec![ReactionStep {
            duration_ms: 300,
            edits: vec![Edit::SetBondOrder {
                bond: bond("alkene/a", "alkene/b"),
                order: 1,
            }],
            ..ReactionStep::default()
        }],
    );
    assert!(prepare_reaction(input, &ReactionSources::new(&sources)).is_err());
}

#[test]
fn rejects_invalid_timing_and_background_budgets() {
    let sources = sources(&[("initial.cdml", INITIAL)]);
    let input = document(
        "initial.cdml",
        vec![ReactionStep {
            duration_ms: 0,
            ..ReactionStep::default()
        }],
    );
    assert!(prepare_reaction(input, &ReactionSources::new(&sources)).is_err());
    let mut input = document("initial.cdml", Vec::new());
    input.canvas.background = "#555".to_owned();
    assert!(prepare_reaction(input, &ReactionSources::new(&sources)).is_err());
}

#[test]
fn rejects_motion_collisions_at_playback_samples() {
    let sources = sources(&[("initial.cdml", INITIAL)]);
    let input = document(
        "initial.cdml",
        vec![ReactionStep {
            duration_ms: 300,
            motions: vec![Motion::MoveAtom {
                atom: atom("ammonia/n"),
                to: Point { x: 40.0, y: 100.0 },
                control: None,
            }],
            ..ReactionStep::default()
        }],
    );
    assert!(prepare_reaction(input, &ReactionSources::new(&sources)).is_err());
}

#[test]
fn saturated_methane_cannot_display_an_unavailable_pair() {
    let methane = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07"><molecule id="methane"><atom id="c" name="C" explicit_hydrogens="4"><point x="100" y="100"/><mark type="electronpair" x="108" y="92" size="4"/></atom></molecule></cdml>"#;
    let sources = sources(&[("methane.cdml", methane)]);
    assert!(
        prepare_reaction(
            document("methane.cdml", Vec::new()),
            &ReactionSources::new(&sources)
        )
        .expect_err("saturated methane mark accepted")
        .to_string()
        .contains("valence permits")
    );
}

#[test]
fn named_donating_mark_is_identified_and_spent() {
    let marked = INITIAL.replace(
        "<point x=\"90\" y=\"100\"/>",
        "<point x=\"90\" y=\"100\"/><mark type=\"electronpair\" x=\"84\" y=\"92\" size=\"4\"/>",
    );
    let sources = sources(&[("marked.cdml", &marked)]);
    let step = ReactionStep {
        duration_ms: 300,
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
                bond: bond("water/o", "water/h"),
            },
        ],
        arrows: vec![
            ElectronArrow {
                from: ArrowSource::Atom {
                    atom: atom("water/o"),
                    mark: Some("electronpair:0".to_owned()),
                },
                to: ArrowTarget::FormingBond {
                    bond: bond("ammonia/n", "water/h"),
                },
                control: Point { x: 155.0, y: 65.0 },
            },
            ElectronArrow {
                from: ArrowSource::Bond {
                    bond: bond("water/o", "water/h"),
                },
                to: ArrowTarget::Atom {
                    atom: atom("water/o"),
                },
                control: Point { x: 105.0, y: 75.0 },
            },
        ],
        ..ReactionStep::default()
    };
    let mut frame = super::super::input::frame_from_cdml(
        sources.get("marked.cdml").expect("marked source"),
        &ReactionCanvas::default(),
    )
    .expect("marked source prepares");
    super::super::arrows::consume_spent_marks(&mut frame, &step);
    let oxygen = frame
        .atoms
        .iter()
        .find(|atom| atom.id.as_str() == "water/o")
        .expect("oxygen");
    assert!(oxygen.marks.is_empty());
}
