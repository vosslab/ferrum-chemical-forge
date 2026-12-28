use super::*;
use crate::reaction::{
    Animation, AnimationStyle, BondRef, BondTransition, FrameBond, FrameBounds, ReactionCanvas,
    StructureSource,
};

fn atom(id: &str, x: f64, y: f64) -> FrameAtom {
    FrameAtom {
        id: AtomId(id.to_owned()),
        element: "C".to_owned(),
        explicit_hydrogens: None,
        charge: 0,
        isotope: None,
        position: Point { x, y },
        marks: Vec::new(),
        hydrogen_side: None,
        entity_attachment: None,
    }
}

fn frame(atoms: Vec<FrameAtom>) -> ReactionFrame {
    ReactionFrame {
        at_ms: 0,
        label_size: ferrum_geometry::drawing_standard::LABEL_SIZE_PT,
        canvas: ReactionCanvas::default(),
        atoms,
        bonds: Vec::new(),
        stereo: Vec::new(),
        transitions: Vec::<BondTransition>::new(),
        entities: Vec::new(),
        molecule_names: Vec::new(),
        accents: Vec::new(),
        highlights: Vec::new(),
        arrows: Vec::new(),
        bounds: FrameBounds {
            min: Point { x: 0.0, y: 0.0 },
            max: Point { x: 1.0, y: 1.0 },
        },
    }
}

fn target_step(paths: Vec<AtomPath>) -> ReactionStep {
    ReactionStep {
        duration_ms: 1000,
        to: Some(StructureSource::Cdml {
            cdml_file: "target.cdml".to_owned(),
        }),
        paths,
        animation: Animation {
            style: AnimationStyle::Smooth,
            intensity: 1.0,
            commit_ms: None,
            ..Animation::default()
        },
        ..ReactionStep::default()
    }
}

#[test]
fn half_turn_reaches_exact_endpoints() {
    let before = frame(vec![atom("a", -10.0, 0.0), atom("b", 10.0, 0.0)]);
    let after = frame(vec![atom("a", 10.0, 0.0), atom("b", -10.0, 0.0)]);
    let step = target_step(Vec::new());
    let trajectory = prepare(&before, &after, &step, &[]).expect("prepare");
    let mut sampled = before.clone();
    apply(&trajectory, &mut sampled, &before, &after, &step, 1000).expect("apply");
    assert_eq!(sampled.atoms[0].position, after.atoms[0].position);
    assert_eq!(sampled.atoms[1].position, after.atoms[1].position);
}

fn hydrogen_exchange() -> (ReactionFrame, ReactionFrame) {
    let bond_to = |partner: &str| FrameBond {
        bond: BondRef {
            a: AtomId(partner.into()),
            b: AtomId("h".into()),
        },
        order: 1,
        haworth: None,
    };
    let mut before = frame(vec![
        atom("donor", 100.0, 100.0),
        atom("h", 118.0, 100.0),
        atom("acceptor", 300.0, 100.0),
    ]);
    before.atoms[1].element = "H".into();
    before.bonds = vec![bond_to("donor")];
    let mut after = before.clone();
    after.bonds = vec![bond_to("acceptor")];
    after.atoms[0].position = Point { x: 120.0, y: 130.0 };
    after.atoms[1].position = Point { x: 297.0, y: 130.0 };
    after.atoms[2].position = Point { x: 315.0, y: 130.0 };
    (before, after)
}

#[test]
fn exchanging_hydrogen_tracks_its_partner_while_the_stroke_is_attached() {
    let (before, after) = hydrogen_exchange();
    let step = target_step(Vec::new());
    let changes = super::super::changes::bond_changes(&before, &after);
    let trajectory = prepare(&before, &after, &step, &changes).unwrap();
    let (release, arrival) = choreography::transfer_window(&step);
    let mut pose = before.clone();
    let mid = step.commit_ms();
    apply(&trajectory, &mut pose, &before, &after, &step, mid).unwrap();
    assert!((pose.atoms[1].position.y - pose.atoms[0].position.y).abs() > before.label_size);
    assert_eq!(
        trajectory.stroke_time(&step, &before.bonds[0].bond, false),
        release
    );
    assert_eq!(
        trajectory.stroke_time(&step, &after.bonds[0].bond, true),
        arrival
    );
    for (t, partner, dx) in [(release, 0, 18.0), (arrival, 2, -18.0)] {
        apply(&trajectory, &mut pose, &before, &after, &step, t).unwrap();
        let host = pose.atoms[partner].position;
        assert_ne!(host.y, before.atoms[partner].position.y);
        assert_ne!(host.y, after.atoms[partner].position.y);
        let h = pose.atoms[1].position;
        assert!((h.x - host.x - dx).abs() < 1e-9 && (h.y - host.y).abs() < 1e-9);
    }
}

#[test]
fn energetic_transfer_clears_an_obstacle_during_donor_recoil() {
    let (mut before, mut after) = hydrogen_exchange();
    for atom in &mut after.atoms {
        atom.position.y = 145.0;
    }
    let obstacle = atom("obstacle", 120.0, 114.0);
    before.atoms.push(obstacle.clone());
    after.atoms.push(obstacle);
    let mut step = target_step(Vec::new());
    step.animation.style = AnimationStyle::Energetic;
    let changes = super::super::changes::bond_changes(&before, &after);
    let trajectory = prepare(&before, &after, &step, &changes).unwrap();
    let (release, arrival) = choreography::transfer_window(&step);
    let mut pose = before.clone();
    for ms in release..=arrival {
        apply(&trajectory, &mut pose, &before, &after, &step, ms).unwrap();
        let h = pose.atoms[1].position;
        let obstacle = pose.atoms[3].position;
        assert!(
            (h.x - obstacle.x).hypot(h.y - obstacle.y) >= before.label_size * 1.1,
            "transfer crossed the obstacle at {ms} ms"
        );
    }
}

#[test]
fn hydrogen_can_depart_and_approach_on_opposite_sides_of_a_branch() {
    let (mut before, mut after) = hydrogen_exchange();
    for frame in [&mut before, &mut after] {
        frame.atoms[0].position = Point { x: 127.0, y: 156.0 };
        frame.atoms[2].position = Point { x: 338.0, y: 156.0 };
        frame.atoms.extend([
            atom("upper", 153.0, 135.0),
            atom("lower", 153.0, 177.0),
            atom("branch_start", 230.0, 90.0),
            atom("branch_end", 230.0, 220.0),
        ]);
        frame.bonds.push(FrameBond {
            bond: BondRef {
                a: AtomId("branch_start".into()),
                b: AtomId("branch_end".into()),
            },
            order: 1,
            haworth: None,
        });
    }
    before.atoms[1].position = Point { x: 145.0, y: 156.0 };
    after.atoms[1].position = Point { x: 320.0, y: 156.0 };
    let step = target_step(Vec::new());
    let changes = super::super::changes::bond_changes(&before, &after);
    let trajectory = prepare(&before, &after, &step, &changes).unwrap();
    let (release, arrival) = choreography::transfer_window(&step);
    assert_eq!(
        trajectory.stroke_time(&step, &before.bonds[0].bond, false),
        release
    );
    assert_eq!(
        trajectory.stroke_time(&step, &after.bonds[0].bond, true),
        arrival
    );
    let mut pose = before.clone();
    for ms in release..=arrival {
        apply(&trajectory, &mut pose, &before, &after, &step, ms).unwrap();
        let h = point2(pose.atoms[1].position).unwrap();
        for atom in pose.atoms.iter().filter(|a| a.element != "H") {
            assert!(h.distance_to(point2(atom.position).unwrap()) >= before.label_size * 1.1);
        }
        let start = point2(pose.atoms[5].position).unwrap();
        let end = point2(pose.atoms[6].position).unwrap();
        assert!(distance_to_segment(h, start, end) >= before.label_size * 0.65);
    }
}

#[test]
fn waypoint_pins_an_authored_position() {
    let before = frame(vec![atom("a", 0.0, 0.0)]);
    let after = frame(vec![atom("a", 100.0, 0.0)]);
    let step = target_step(vec![AtomPath {
        atom: AtomId("a".to_owned()),
        waypoints: vec![Waypoint {
            at_ms: 500,
            x: 30.0,
            y: 40.0,
        }],
    }]);
    let trajectory = prepare(&before, &after, &step, &[]).expect("prepare");
    let mut sampled = before.clone();
    apply(&trajectory, &mut sampled, &before, &after, &step, 500).expect("apply");
    assert_eq!(sampled.atoms[0].position, Point { x: 30.0, y: 40.0 });
}

#[test]
fn crossing_a_stationary_component_uses_a_bounded_route() {
    let before = frame(vec![atom("moving", 0.0, 0.0), atom("fixed", 50.0, 0.0)]);
    let after = frame(vec![atom("moving", 100.0, 0.0), atom("fixed", 50.0, 0.0)]);
    let step = target_step(Vec::new());
    let trajectory = prepare(&before, &after, &step, &[]).expect("prepare");
    let mut sampled = before.clone();
    apply(&trajectory, &mut sampled, &before, &after, &step, 500).expect("apply");
    assert!(sampled.atoms[0].position.y.abs() >= 24.0);
    // The route reserves 48 points plus its one-point margin.
    assert!(sampled.atoms[0].position.y.abs() <= 49.0);
    assert_eq!(sampled.atoms[1].position, Point { x: 50.0, y: 0.0 });
}

#[test]
fn smiles_registration_keeps_the_retained_fragment_fixed() {
    let mut before = frame(vec![
        atom("smiles/1", 296.0, 190.0),
        atom("smiles/2", 344.0, 190.0),
        atom("smiles/3", 320.0, 158.0),
    ]);
    before.bonds.push(FrameBond {
        haworth: None,
        bond: BondRef {
            a: AtomId("smiles/1".to_owned()),
            b: AtomId("smiles/2".to_owned()),
        },
        order: 1,
    });
    let mut after = frame(vec![
        atom("smiles/1", 278.43, 188.0),
        atom("smiles/2", 320.0, 164.0),
        atom("smiles/3", 361.57, 188.0),
    ]);
    after.bonds.extend([
        FrameBond {
            haworth: None,
            bond: BondRef {
                a: AtomId("smiles/1".to_owned()),
                b: AtomId("smiles/2".to_owned()),
            },
            order: 1,
        },
        FrameBond {
            haworth: None,
            bond: BondRef {
                a: AtomId("smiles/2".to_owned()),
                b: AtomId("smiles/3".to_owned()),
            },
            order: 1,
        },
    ]);

    register_smiles(&before, &mut after).expect("register depiction");

    assert!((after.atoms[0].position.x - 296.0).abs() < 0.01);
    assert!((after.atoms[0].position.y - 190.0).abs() < 0.01);
    assert!((after.atoms[1].position.x - 344.0).abs() < 0.01);
    assert!((after.atoms[1].position.y - 190.0).abs() < 0.01);
    assert!(after.atoms[2].position.x > 360.0);
    assert!(after.atoms[2].position.y > 230.0);
}

#[test]
fn route_avoids_every_atom_in_a_retained_smiles_fragment() {
    let paths = [
        (
            Point2::new(24.0, -32.0).expect("relative carbon start"),
            Point2::new(72.0, 42.0).expect("relative carbon end"),
        ),
        (
            Point2::new(-24.0, -32.0).expect("relative oxygen start"),
            Point2::new(24.0, 42.0).expect("relative oxygen end"),
        ),
    ];
    let perpendicular = Vector2::new(-0.84, 0.54).expect("route direction");

    assert_eq!(route_sign(&paths, perpendicular, 37.0), -1.0);
}

#[test]
fn electron_mark_half_turn_stays_outside_the_glyph() {
    let middle = polar_offset(
        Point { x: 12.0, y: 0.0 },
        Point { x: -12.0, y: 0.0 },
        0.5,
        PI,
    );
    assert!((middle.x.hypot(middle.y) - 12.0).abs() < 1e-12);
}
