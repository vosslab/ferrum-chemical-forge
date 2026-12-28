use std::collections::BTreeMap;

use ferrum_api::reaction::{self, PreparedReaction, ReactionDocument, ReactionSources};
use resvg::tiny_skia::Pixmap;
use serde_json::json;
use webp_animation::Decoder;

use super::pixels::{self, Pixel, Pixels};
use super::{CANVAS, prepare};

const EXAMPLE_CANVAS: (u32, u32) = (1280, 640);
const HCL_REACTANT: &str =
    include_str!("../../../../../../examples/reactions/structures/hcl_cleavage.cdml");
const HCL_PRODUCT: &str =
    include_str!("../../../../../../examples/reactions/structures/hcl_cleavage_product.cdml");
const ASSOCIATION_REACTANT: &str =
    include_str!("../../../../../../examples/reactions/structures/association.cdml");
const ASSOCIATION_PRODUCT: &str =
    include_str!("../../../../../../examples/reactions/structures/association_product.cdml");

const WATER_AND_HYDROXIDE: &str = r#"
<cdml xmlns="urn:ferrum:cdml" version="1.0">
  <molecule id="water">
    <atom id="donor" name="O" explicit_hydrogens="1"><point x="110" y="155"/></atom>
    <atom id="proton" name="H" explicit_hydrogens="0"><point x="270" y="155"/></atom>
    <bond id="oh" start="donor" end="proton" type="n1"/>
  </molecule>
  <molecule id="hydroxide">
    <atom id="acceptor" name="O" charge="-1" explicit_hydrogens="1"><point x="430" y="155"/></atom>
  </molecule>
</cdml>"#;

#[test]
fn aldolase_opens_quietly_then_splits_with_six_tracked_carbons() {
    let script = include_str!("../../../../../../examples/reactions/glycolysis/04_aldolase.json");
    let ring = include_str!("../../../../../../examples/reactions/glycolysis/04_fbp_ring.cdml");
    let open = include_str!("../../../../../../examples/reactions/glycolysis/04_fbp_open.cdml");
    let sources = BTreeMap::from([
        ("04_fbp_ring.cdml".to_owned(), ring.to_owned()),
        ("04_fbp_open.cdml".to_owned(), open.to_owned()),
    ]);
    let mut input: ReactionDocument = serde_json::from_str(script).unwrap();
    input.steps[3].animation.blast = reaction::BlastStyle::Lightning;
    let size = (input.canvas.width, input.canvas.height);
    input.timing.fps = 2;
    let plan = reaction::prepare_reaction(input, &ReactionSources::new(&sources)).unwrap();
    let [ring, hold, open, ready, products] = plan.endpoints() else {
        panic!("expected a pause before ring opening and before cleavage");
    };
    let order = |frame: &reaction::ReactionFrame, a: &str, b: &str| {
        frame
            .bonds
            .iter()
            .find(|edge| {
                let ids = [edge.bond.a.as_str(), edge.bond.b.as_str()];
                ids.contains(&a) && ids.contains(&b)
            })
            .map_or(0, |edge| edge.order)
    };
    let [_, opening_step, _, cleavage_step] = plan.input().steps.as_slice() else {
        unreachable!();
    };
    let opening = hold.at_ms + opening_step.commit_ms();
    let cleavage = ready.at_ms + cleavage_step.commit_ms();
    assert_eq!(
        opening_step.animation.style,
        reaction::AnimationStyle::Smooth
    );
    let sample = |ms| reaction::sample_reaction(&plan, ms).unwrap();
    let closed = sample(opening - 1);
    let opened = sample(opening);
    let mut splitting = sample(cleavage - 1);
    let cleaved = sample(cleavage);
    assert_eq!(order(&closed, "sugar/c2", "sugar/o5"), 1);
    assert_eq!(order(&opened, "sugar/c2", "sugar/o5"), 0);
    assert_eq!(order(&opened, "sugar/c2", "sugar/o2"), 2);
    assert_eq!(order(&opened, "sugar/c3", "sugar/c4"), 1);
    assert_eq!(order(&splitting, "sugar/c3", "sugar/c4"), 1);
    assert_eq!(order(&cleaved, "sugar/c3", "sugar/c4"), 0);
    assert_eq!(order(&cleaved, "sugar/c4", "sugar/o4"), 2);
    assert_eq!(order(&opened, "sugar/o5", "sugar/h5"), 1);
    assert_eq!(order(&cleaved, "sugar/c3", "sugar/h4"), 1);
    for frame in [ring, &closed] {
        assert_eq!(
            frame
                .bonds
                .iter()
                .filter(|edge| edge.haworth.is_some())
                .count(),
            5
        );
        assert!(
            frame
                .bonds
                .iter()
                .any(|edge| { edge.haworth == Some(reaction::HaworthEdge::FrontStroke) })
        );
    }
    for frame in [&opened, open, &splitting, &cleaved, products] {
        assert!(frame.bonds.iter().all(|edge| edge.haworth.is_none()));
    }
    assert!(closed.accents.is_empty() && opened.accents.is_empty());
    let [main, secondary] = cleaved.accents.as_slice() else {
        panic!("expected C3-C4 cleavage and an O4-H4 break");
    };
    assert_eq!(main.phase, reaction::AccentPhase::Burst);
    assert_eq!(main.blast, reaction::BlastStyle::Lightning);
    assert_eq!(
        [main.bond.a.as_str(), main.bond.b.as_str()],
        ["sugar/c3", "sugar/c4"]
    );
    assert_eq!(secondary.phase, reaction::AccentPhase::Burst);
    assert_eq!(secondary.blast, reaction::BlastStyle::Burst);
    let [opening_flash] = splitting.accents.as_slice() else {
        panic!("only the primary cleavage flashes during the partial split");
    };
    assert_eq!(opening_flash.bond, main.bond);
    assert_eq!(opening_flash.phase, main.phase);
    assert_eq!(opening_flash.blast, main.blast);
    assert_eq!(opening_flash.progress, 0.0);
    assert!(opening_flash.intensity > 0.0 && opening_flash.intensity < main.intensity);

    let with_flash = reaction::render_reaction_rgba(&splitting).unwrap();
    splitting.accents.clear();
    let without_flash = reaction::render_reaction_rgba(&splitting).unwrap();
    assert!(with_flash != without_flash);
    Pixels::new(&with_flash, size).assert_same_dark_geometry(Pixels::new(&without_flash, size));

    let mut follow_through = plan
        .sample_times_ms()
        .into_iter()
        .filter(|&at_ms| at_ms > cleavage)
        .map(sample);
    let aftermath = follow_through.next().expect("playback after cleavage");
    assert!(aftermath.accents.iter().any(|accent| {
        accent.bond == main.bond && accent.phase == reaction::AccentPhase::Burst
    }));
    assert!(
        aftermath
            .accents
            .iter()
            .all(|accent| accent.phase != reaction::AccentPhase::Gather)
    );
    let join_bond = ["sugar/c3", "sugar/h4"];
    let join_stroke = |frame: &reaction::ReactionFrame| {
        frame
            .transitions
            .iter()
            .find(|stroke| [stroke.bond.a.as_str(), stroke.bond.b.as_str()] == join_bond)
            .expect("visible C3-H4 transition")
            .progress
    };
    let has_join_cue = |frame: &reaction::ReactionFrame, phase| {
        frame.accents.iter().any(|accent| {
            [accent.bond.a.as_str(), accent.bond.b.as_str()] == join_bond
                && accent.phase == phase
                && accent.blast == reaction::BlastStyle::Lightning
        })
    };
    let gather = follow_through
        .find(|frame| has_join_cue(frame, reaction::AccentPhase::Gather))
        .expect("C3-H4 should gather after the main split");
    assert!(join_stroke(&gather) < 1.0);
    let contact = follow_through
        .find(|frame| has_join_cue(frame, reaction::AccentPhase::Snap))
        .expect("C3-H4 should glint on contact after gathering");
    assert_eq!(join_stroke(&contact), 1.0);
    for frame in [&sample(ready.at_ms), &sample(plan.duration_ms())] {
        let rgba = reaction::render_reaction_rgba(frame).unwrap();
        let image = Pixels::new(&rgba, size);
        assert_aldolase_carbon_colors(frame);
        for (a, b) in [
            ("sugar/c2", "sugar/c3"),
            ("sugar/c4", "sugar/c5"),
            ("sugar/c5", "sugar/o5"),
        ] {
            assert_continuous_backbone_stroke(image, frame, a, b);
        }
        if frame.at_ms == ready.at_ms {
            assert_continuous_backbone_stroke(image, frame, "sugar/c3", "sugar/c4");
        }
    }
}

fn assert_continuous_backbone_stroke(
    image: Pixels,
    frame: &reaction::ReactionFrame,
    a: &str,
    b: &str,
) {
    let start = atom_position(frame, a);
    let end = atom_position(frame, b);
    for step in 6..=14 {
        let t = f64::from(step) / 20.0;
        let x = start.x + t * (end.x - start.x);
        let y = start.y + t * (end.y - start.y);
        assert!(
            pixels::is_dark(image.get(x as u32, y as u32)),
            "{a}-{b} has a gap near ({x}, {y}) at {} ms",
            frame.at_ms
        );
    }
}

fn assert_aldolase_carbon_colors(frame: &reaction::ReactionFrame) {
    let colors: BTreeMap<_, _> = frame
        .highlights
        .iter()
        .filter_map(|highlight| match highlight {
            reaction::Highlight::Atom { atom, color } => Some((atom.as_str(), color)),
            _ => None,
        })
        .collect();
    assert_eq!(frame.highlights.len(), 6);
    assert_ne!(colors["sugar/c1"], colors["sugar/c4"]);
    for [a, b, c] in [
        ["sugar/c1", "sugar/c2", "sugar/c3"],
        ["sugar/c4", "sugar/c5", "sugar/c6"],
    ] {
        assert_eq!(colors[a], colors[b]);
        assert_eq!(colors[b], colors[c]);
    }
}

#[test]
fn highlight_region_follows_its_anchor_during_motion_and_hold() {
    let sources = BTreeMap::from([("fixture.cdml".to_owned(), WATER_AND_HYDROXIDE.to_owned())]);
    let input = serde_json::from_value(json!({
        "schema": "ferrum-reaction-v2",
        "initial": {"cdml_file": "fixture.cdml"},
        "canvas": {"width": CANVAS.0, "height": CANVAS.1},
        "timing": {"fps": 10, "end_hold_ms": 200},
        "highlights": [{
            "kind": "region", "atom": "water/donor", "color": "#b0dfb9",
            "offsets": [[42, -68], [68, -68], [68, -52], [42, -52]],
        }],
        "steps": [{
            "duration_ms": 1000,
            "motions": [{"kind": "move_atom", "atom": "water/donor", "to": {"x": 110, "y": 245}}],
        }],
    }))
    .unwrap();
    let plan = reaction::prepare_reaction(input, &ReactionSources::new(&sources)).unwrap();
    for (at_ms, y, outside_y) in [(0, 95, 140), (500, 140, 95), (1200, 185, 95)] {
        let frame = reaction::sample_reaction(&plan, at_ms).unwrap();
        let rgba = reaction::render_reaction_rgba(&frame).unwrap();
        let image = Pixels::new(&rgba, CANVAS);
        assert_eq!(image.get(165, y), [176, 223, 185, 255]);
        assert_eq!(image.get(165, outside_y), [255; 4]);
    }
}

#[test]
fn decoded_proton_transfer_shows_bond_and_charge_changes_at_the_authored_boundary() {
    let old_bond = json!({"a": "water/donor", "b": "water/proton"});
    let new_bond = json!({"a": "water/proton", "b": "hydroxide/acceptor"});
    let plan = prepare(
        WATER_AND_HYDROXIDE,
        170,
        json!([{
            "duration_ms": 250,
            "animation": {"style": "instant"},
            "edits": [
                {"kind": "break_bond", "bond": old_bond},
                {"kind": "form_bond", "bond": new_bond, "order": 1},
            {"kind": "set_charge", "atom": "water/donor", "charge": -1},
            {"kind": "set_charge", "atom": "hydroxide/acceptor", "charge": 0}
            ],
        "highlights": [{"kind": "atom", "atom": "hydroxide/acceptor", "color": "#bdedcf"}],
            "arrows": [
                {
                    "from": {"kind": "bond", "bond": old_bond},
                "to": {"kind": "atom", "atom": "water/donor"},
                    "control": {"x": 140, "y": 65}
                },
                {
                "from": {"kind": "atom", "atom": "hydroxide/acceptor"},
                    "to": {"kind": "forming_bond", "bond": new_bond},
                    "control": {"x": 385, "y": 65}
                }
            ]
        }]),
    );
    let (before, before_svg) = decoded_export_pair(&plan, 249);
    let (after, after_svg) = decoded_export_pair(&plan, 250);
    assert_transfer_ink(Pixels::new(&before, CANVAS), Pixels::new(&after, CANVAS));
    assert_transfer_ink(
        Pixels::new(before_svg.data(), CANVAS),
        Pixels::new(after_svg.data(), CANVAS),
    );

    let webp = reaction::encode_reaction_webp(&plan).expect("encode proton transfer animation");
    assert_eq!(loop_count(&webp), 0, "animation loops indefinitely");
    let decoder = Decoder::new(&webp).expect("independent decoder accepts the animation");
    assert_eq!(decoder.dimensions(), CANVAS);
    let mut starts_at = 0;
    let mut saw_boundary = false;
    for frame in decoder {
        let ends_at = frame.timestamp();
        assert!(ends_at > starts_at, "decoded duration is positive");
        if starts_at < 250 {
            assert!(
                ends_at <= 250,
                "reactants cannot play across the edit boundary"
            );
            assert!(
                frame.data() == before,
                "lossless reactant pixels at {starts_at}ms"
            );
        } else {
            saw_boundary |= starts_at == 250;
            assert!(
                frame.data() == after,
                "lossless product pixels at {starts_at}ms"
            );
        }
        starts_at = ends_at;
    }
    assert!(
        saw_boundary,
        "250ms edit boundary falls between regular 10fps samples"
    );
    assert_eq!(
        starts_at, 420,
        "250ms reaction plus 170ms of final product hold"
    );
}

#[test]
fn energetic_transfer_winds_up_before_its_single_release_and_connection() {
    let old_bond = json!({"a": "water/donor", "b": "water/proton"});
    let new_bond = json!({"a": "water/proton", "b": "hydroxide/acceptor"});
    let plan = prepare(
        WATER_AND_HYDROXIDE,
        100,
        json!([{
            "duration_ms": 400,
            "animation": {"style": "energetic", "intensity": 1.0, "commit_ms": 200},
            "edits": [
                {"kind": "break_bond", "bond": old_bond},
                {"kind": "form_bond", "bond": new_bond, "order": 1},
                {"kind": "set_charge", "atom": "water/donor", "charge": -1},
                {"kind": "set_charge", "atom": "hydroxide/acceptor", "charge": 0}
            ]
        }]),
    );

    let initial = reaction::sample_reaction(&plan, 0).expect("sample initial pose");
    let windup = reaction::sample_reaction(&plan, 140).expect("sample compressed wind-up");
    let initial_donor = atom_position(&initial, "water/donor");
    let initial_proton = atom_position(&initial, "water/proton");
    let windup_donor = atom_position(&windup, "water/donor");
    let windup_proton = atom_position(&windup, "water/proton");
    assert_eq!(
        windup_donor, initial_donor,
        "the donor scaffold stays still"
    );
    assert!(
        distance(windup_donor, windup_proton) < distance(initial_donor, initial_proton),
        "the breaking bond compresses during anticipation"
    );
    let windup_split = windup
        .transitions
        .iter()
        .find(|transition| transition.from_order == 1 && transition.to_order == 0)
        .expect("breaking bond has transition facts during wind-up");
    assert_eq!(
        windup_split.progress, 0.0,
        "the breaking stroke stays connected through the wind-up"
    );
    let windup_svg = reaction::render_reaction_svg(&windup).expect("render compressed wind-up");
    assert_eq!(
        painted_spans(&windup_svg).len(),
        1,
        "the compressed bond is one readable connected stroke"
    );

    let breaking = reaction::sample_reaction(&plan, 188).expect("sample release");
    let split = breaking
        .transitions
        .iter()
        .find(|transition| transition.from_order == 1 && transition.to_order == 0)
        .expect("breaking bond has transient visual geometry during release");
    assert!(
        split.progress > 0.0 && split.progress < 1.0,
        "release splits once"
    );
    assert_visible_clipped_halves(
        &breaking,
        CANVAS,
        "the breaking bond releases from its compressed pose",
    );

    let forming = reaction::sample_reaction(&plan, 260).expect("sample growing bond");
    assert!(forming.bonds.iter().any(|bond| {
        (bond.bond.a.0 == "water/proton" && bond.bond.b.0 == "hydroxide/acceptor")
            || (bond.bond.b.0 == "water/proton" && bond.bond.a.0 == "hydroxide/acceptor")
    }));
    let growing = forming
        .transitions
        .iter()
        .find(|transition| transition.from_order == 0 && transition.to_order == 1)
        .expect("forming bond has transient visual geometry");
    assert!(growing.progress > 0.0 && growing.progress < 1.0);
    assert_visible_clipped_halves(
        &forming,
        CANVAS,
        "the forming bond grows from both clipped glyph endpoints",
    );
    let committed = reaction::sample_reaction(&plan, 200).expect("sample commit");
    assert_eq!(
        committed
            .atoms
            .iter()
            .find(|atom| atom.id.0 == "water/donor")
            .expect("donor remains present")
            .charge,
        -1
    );
    assert_eq!(
        committed
            .atoms
            .iter()
            .find(|atom| atom.id.0 == "hydroxide/acceptor")
            .expect("acceptor remains present")
            .charge,
        0
    );
    assert!(committed.highlights.is_empty() && committed.arrows.is_empty());
    assert!(windup.accents.is_empty());
    assert!(breaking.accents.is_empty());
    assert_eq!(committed.accents[0].phase, reaction::AccentPhase::Burst);
    assert_eq!(committed.accents[0].bond, split.bond);
    assert!(!committed.bonds.iter().any(|b| b.bond == split.bond));

    // At 10 fps the contact can fall between regular samples. The export
    // must still show the inward motion and a glint on the connected bond.
    let mut gathered = false;
    let mut snapped = false;
    for ms in plan.sample_times_ms() {
        let frame = reaction::sample_reaction(&plan, ms).unwrap();
        for accent in &frame.accents {
            match accent.phase {
                reaction::AccentPhase::Burst => continue,
                reaction::AccentPhase::Gather => {
                    assert!(!snapped);
                    gathered = true;
                }
                reaction::AccentPhase::Snap => {
                    assert!(gathered);
                    assert!(frame.transitions.iter().any(|transition| {
                        transition.bond == accent.bond && transition.progress == 1.0
                    }));
                    snapped = true;
                }
            }
        }
    }
    assert!(snapped);
    assert!(
        reaction::sample_reaction(&plan, plan.duration_ms())
            .unwrap()
            .accents
            .is_empty()
    );

    // Only the presentation layer changes when the cues are removed.
    for mut frame in [committed, forming] {
        let with_cues = reaction::render_reaction_rgba(&frame).unwrap();
        frame.accents.clear();
        let plain = reaction::render_reaction_rgba(&frame).unwrap();
        assert!(with_cues != plain);
        Pixels::new(&with_cues, CANVAS).assert_same_dark_geometry(Pixels::new(&plain, CANVAS));
    }
}

fn atom_position(frame: &reaction::ReactionFrame, id: &str) -> reaction::Point {
    frame
        .atoms
        .iter()
        .find(|atom| atom.id.0 == id)
        .expect("known atom")
        .position
}

fn distance(left: reaction::Point, right: reaction::Point) -> f64 {
    (left.x - right.x).hypot(left.y - right.y)
}

#[test]
fn real_examples_keep_two_clipped_strokes_visible_adjacent_to_the_commit() {
    let hcl = external_example_plan(
        "hcl_cleavage.cdml",
        [
            ("hcl_cleavage.cdml", HCL_REACTANT),
            ("hcl_cleavage_product.cdml", HCL_PRODUCT),
        ],
        json!({
            "duration_ms": 1500,
            "to": {"cdml_file": "hcl_cleavage_product.cdml"},
            "animation": {"style": "energetic", "intensity": 1.0, "commit_ms": 750}
        }),
    );
    assert!(
        hcl.sample_times_ms().contains(&720),
        "the retained 25 fps playback frame must sample the pre-commit split"
    );
    let breaking = reaction::sample_reaction(&hcl, 720).expect("sample H-Cl split");
    assert_visible_clipped_halves(&breaking, EXAMPLE_CANVAS, "H-Cl split at 720 ms");

    let association = association_plan();
    let commit_ms = association.input().steps[0].commit_ms();
    let first_after_commit = association
        .sample_times_ms()
        .into_iter()
        .find(|&at_ms| at_ms > commit_ms)
        .expect("playback samples the post-commit growth");
    for at_ms in [760, first_after_commit] {
        let forming = reaction::sample_reaction(&association, at_ms).expect("sample N-H growth");
        assert_visible_clipped_halves(
            &forming,
            EXAMPLE_CANVAS,
            &format!("N-H growth at {at_ms} ms"),
        );
    }
}

#[test]
fn decoded_webp_avoids_short_frames_around_an_off_grid_cleavage_commit() {
    const COMMIT_MS: u32 = 980;
    const STEP_MS: u32 = 1960;
    let plan = external_example_plan(
        "hcl_cleavage.cdml",
        [
            ("hcl_cleavage.cdml", HCL_REACTANT),
            ("hcl_cleavage_product.cdml", HCL_PRODUCT),
        ],
        json!({
            "duration_ms": STEP_MS,
            "to": {"cdml_file": "hcl_cleavage_product.cdml"},
            "animation": {"style": "energetic", "intensity": 0.7, "commit_ms": COMMIT_MS}
        }),
    );
    let webp = reaction::encode_reaction_webp(&plan).expect("encode H-Cl cleavage");
    let decoder = Decoder::new(&webp).expect("decode H-Cl cleavage");

    // At 25 fps the split midpoint (919 ms) and recoil peak (1078 ms) nearly
    // coincide with grid samples. Some viewers clamp durations of 10 ms or less.
    let mut starts_at = 0;
    let mut saw_commit = false;
    for frame in decoder {
        let ends_at = frame.timestamp();
        assert!(
            ends_at - starts_at > 10,
            "decoded frame at {starts_at} ms ends at {ends_at} ms"
        );
        saw_commit |= starts_at == COMMIT_MS as i32;
        starts_at = ends_at;
    }
    assert!(saw_commit, "decoded playback must commit at {COMMIT_MS} ms");
    assert_eq!(starts_at as u32, STEP_MS + 900, "step plus final hold");
}

fn association_plan() -> PreparedReaction {
    external_example_plan(
        "association.cdml",
        [
            ("association.cdml", ASSOCIATION_REACTANT),
            ("association_product.cdml", ASSOCIATION_PRODUCT),
        ],
        json!({
            "duration_ms": 1500,
            "to": {"cdml_file": "association_product.cdml"},
            "atom_map": {
                "ammonia/nitrogen": "ammonia/nitrogen",
                "proton/hydrogen": "ammonia/hydrogen"
            },
            "animation": {"style": "energetic", "intensity": 0.9, "commit_ms": 750}
        }),
    )
}

#[test]
fn helix_gathers_before_association_and_tightens_into_the_stroke() {
    let plan = association_plan();
    let sample = |ms| reaction::sample_reaction(&plan, ms).unwrap();
    assert!(sample(0).accents.is_empty());
    let distant = sample(500);
    assert!(distant.bonds.is_empty() && distant.transitions.is_empty());
    let growing = sample(1000);
    let closing = sample(1200);
    let mut strengths = Vec::new();
    let mut heights = Vec::new();
    for frame in [distant, growing, closing] {
        assert_eq!(frame.accents[0].phase, reaction::AccentPhase::Gather);
        // The fixture is horizontal with black ink on white. Only the
        // ice can contribute blue chroma above and below the bond axis.
        let rgba = reaction::render_reaction_rgba(&frame).unwrap();
        let mut strength = 0;
        let mut height = 0;
        for (index, pixel) in rgba.as_chunks::<4>().0.iter().enumerate() {
            let blue = pixel[2].saturating_sub(pixel[0]);
            if blue > 8 {
                let y = index as u32 / EXAMPLE_CANVAS.0;
                height = height.max(y.abs_diff(EXAMPLE_CANVAS.1 / 2));
                strength = strength.max(blue);
            }
        }
        strengths.push(strength);
        heights.push(height);
    }
    assert!(strengths[0] > 0 && strengths[0] < strengths[1]);
    assert!(heights[0] > heights[1] && heights[1] > heights[2]);
    let contact = sample(1250);
    assert_eq!(contact.accents[0].phase, reaction::AccentPhase::Snap);
    assert_eq!(contact.transitions[0].progress, 1.0);
    assert!(sample(1500).accents.is_empty());
}

fn external_example_plan(
    initial: &str,
    sources: [(&str, &str); 2],
    step: serde_json::Value,
) -> PreparedReaction {
    let sources = sources
        .into_iter()
        .map(|(name, source)| (name.to_owned(), source.to_owned()))
        .collect::<BTreeMap<_, _>>();
    let document: ReactionDocument = serde_json::from_value(json!({
        "schema": "ferrum-reaction-v2",
        "initial": {"cdml_file": initial},
        "canvas": {
            "width": EXAMPLE_CANVAS.0,
            "height": EXAMPLE_CANVAS.1,
            "background": "#ffffff"
        },
        "timing": {"fps": 25, "end_hold_ms": 900},
        "steps": [step]
    }))
    .expect("real example fixture decodes");
    reaction::prepare_reaction(document, &ReactionSources::new(&sources))
        .expect("real example fixture prepares")
}

fn assert_visible_clipped_halves(
    frame: &reaction::ReactionFrame,
    canvas: (u32, u32),
    description: &str,
) {
    let transition = frame
        .transitions
        .first()
        .expect("active reaction frame has exactly one visible transition");
    assert!(
        transition.progress > 0.0 && transition.progress < 1.0,
        "{description} has a positive, incomplete visual transition"
    );

    let split_svg = reaction::render_reaction_svg(frame).expect("render transition SVG");
    let mut full_frame = frame.clone();
    full_frame.transitions.clear();
    let full_svg = reaction::render_reaction_svg(&full_frame).expect("render full bond SVG");
    let split = painted_spans(&split_svg);
    let full = painted_spans(&full_svg);
    assert_eq!(full.len(), 1, "{description} has one full native bond line");
    assert_eq!(
        split.len(),
        2,
        "{description} keeps two nonzero glyph-facing transition halves"
    );
    let [
        (left_start, left_end, left_y, _),
        (right_start, right_end, _, right_y),
    ] = split.as_slice()
    else {
        unreachable!("the length assertion above establishes two split lines")
    };
    let [(full_start, full_end, full_y, end_y)] = full.as_slice() else {
        unreachable!("the length assertion above establishes one full line")
    };
    assert_close(*left_start, *full_start, description);
    assert_close(*right_end, *full_end, description);
    assert_close(*left_y, *full_y, description);
    assert_close(*right_y, *end_y, description);
    assert!(
        left_end < right_start,
        "{description} retains an open center between the two halves"
    );
    assert!(
        left_end - left_start >= 4.5 && right_end - right_start >= 4.5,
        "{description} retains resolvable halves instead of dot-length fragments"
    );

    let raster = pixels::decode_svg(&split_svg, canvas, 1);
    let pixels = Pixels::new(raster.data(), canvas);
    let center_start = left_end.ceil() as u32;
    let center_end = right_start.floor() as u32;
    assert!(
        center_start < center_end,
        "{description} needs a visible center gap"
    );
    let line_y = ((full_y + end_y) / 2.0).round() as u32;
    assert_eq!(
        pixels.count(
            center_start..center_end,
            line_y.saturating_sub(1)..line_y + 2,
            pixels::is_dark
        ),
        0,
        "{description} has no raster bridge through its open center"
    );
}

/// Measure the painted limits of the first left-to-right bond, including its caps.
fn painted_spans(svg: &[u8]) -> Vec<(f64, f64, f64, f64)> {
    let svg = std::str::from_utf8(svg).expect("reaction SVG is UTF-8");
    let (_, after_start) = svg
        .split_once("data-ferrum-source-order=\"0\"")
        .expect("reaction SVG retains the first bond batch");
    let batch = after_start
        .split_once("data-ferrum-source-order=\"")
        .map_or(after_start, |(batch, _)| batch);
    batch
        .split("<line ")
        .skip(1)
        .map(|line| {
            let line = line.split_once('>').expect("complete bond line").0;
            assert!(line.contains("stroke-linecap=\"round\""));
            let radius = svg_number(line, "stroke-width") / 2.0;
            (
                svg_number(line, "x1") - radius,
                svg_number(line, "x2") + radius,
                svg_number(line, "y1"),
                svg_number(line, "y2"),
            )
        })
        .collect()
}

fn svg_number(element: &str, name: &str) -> f64 {
    let marker = format!("{name}=\"");
    let (_, value) = element
        .split_once(&marker)
        .expect("SVG line carries required geometry");
    let (value, _) = value
        .split_once('"')
        .expect("SVG line closes the attribute");
    value.parse().expect("SVG geometry is finite")
}

fn assert_close(actual: f64, expected: f64, description: &str) {
    assert!(
        (actual - expected).abs() <= 0.001,
        "{description} changed a native clipped endpoint: {actual} versus {expected}"
    );
}

fn decoded_export_pair(plan: &reaction::PreparedReaction, at_ms: u32) -> (Vec<u8>, Pixmap) {
    let frame = reaction::sample_reaction(plan, at_ms).expect("sample authored reaction time");
    let png = reaction::render_reaction_png(&frame).expect("render native PNG");
    let png = Pixmap::decode_png(&png).expect("independent PNG reader accepts the artifact");
    assert_eq!((png.width(), png.height()), CANVAS);
    let rgba = reaction::render_reaction_rgba(&frame).expect("render native raw RGBA");
    assert!(rgba == png.data(), "raw and PNG pixels agree at {at_ms}ms");

    let svg = reaction::render_reaction_svg(&frame).expect("render native SVG");
    let svg = pixels::decode_svg(&svg, CANVAS, 1);
    Pixels::new(svg.data(), CANVAS).assert_same_dark_geometry(Pixels::new(&rgba, CANVAS));
    (rgba, svg)
}

fn assert_transfer_ink(before: Pixels<'_>, after: Pixels<'_>) {
    let dark = pixels::is_dark;
    // The bond corridors have no atom glyphs or decoration ink. Neither curved
    // arrow traverses the middle of these windows at the baseline.
    assert!(before.count(157..219, 152..159, dark) >= 50);
    assert_eq!(after.count(157..219, 152..159, dark), 0);
    assert_eq!(before.count(320..380, 152..159, dark), 0);
    assert!(after.count(320..380, 152..159, dark) >= 50);
    // Charge-only windows above the donor O cap and past the acceptor's H group.
    assert_eq!(before.count(145..151, 112..118, dark), 0);
    assert!(
        after.count(145..151, 112..118, dark) > 0,
        "new negative charge on donor oxygen"
    );
    assert!(
        before.count(535..570, 111..118, dark) > 0,
        "initial negative charge on acceptor oxygen"
    );
    assert_eq!(after.count(535..570, 111..118, dark), 0);

    let is_blue = |[red, green, blue, _]: Pixel| {
        blue > red.saturating_add(35) && blue > green.saturating_add(24)
    };
    assert!(
        before.count(115..195, 90..145, is_blue) > 25,
        "curved arrow returning the old bond pair"
    );
    assert!(
        before.count(345..423, 90..145, is_blue) > 25,
        "curved arrow donating the new bond pair"
    );
    assert_eq!(
        after.count(0..CANVAS.0, 0..CANVAS.1, is_blue),
        0,
        "step arrows clear in the final hold"
    );

    let background = before.get(0, 0);
    let halo = before.get(430, 155);
    let dark_glyph = (395..409)
        .map(|x| before.get(x, 155))
        .find(|&pixel| dark(pixel))
        .expect("oxygen outline remains visible where the highlight lies underneath it");
    assert_eq!(background, [255, 255, 255, 255]);
    assert_eq!(
        halo,
        [189, 237, 207, 255],
        "the O counter allows the green halo through"
    );
    assert_eq!(
        after.get(430, 155),
        background,
        "the temporary oxygen halo clears"
    );
    assert!(
        pixels::contrast(dark_glyph, halo) >= 5.5,
        "glyph contrast on halo"
    );
    assert!(
        pixels::contrast(dark_glyph, background) >= 5.5,
        "glyph contrast on canvas"
    );
}

// ANIM contains a four-byte background and a little-endian 16-bit loop count.
// Locate it using the RIFF chunk lengths so encoder chunk order is immaterial.
fn loop_count(bytes: &[u8]) -> u16 {
    assert_eq!(&bytes[..4], b"RIFF");
    assert_eq!(&bytes[8..12], b"WEBP");
    let mut remaining = &bytes[12..];
    while let Some((header, body)) = remaining.split_at_checked(8) {
        let size = u32::from_le_bytes(header[4..8].try_into().expect("RIFF chunk length")) as usize;
        let (chunk, next) = body
            .split_at_checked(size + size % 2)
            .expect("RIFF chunk fits the artifact");
        if &header[..4] == b"ANIM" {
            assert_eq!(size, 6);
            return u16::from_le_bytes(chunk[4..6].try_into().expect("loop count bytes"));
        }
        remaining = next;
    }
    panic!("expected a WebP animation header");
}
