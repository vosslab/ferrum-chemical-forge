//! Opt-in accents paint behind native ink and fit a fixed canvas.

use super::*;

#[test]
fn expressive_blasts_clip_at_the_canvas_edge_and_preserve_molecular_ink() {
    let mut scene = unaccented_pair(62.0);
    let plain = render_reaction_scene(&scene).expect("plain scene");
    for blast in [ReactionBlast::Lightning, ReactionBlast::Tnt] {
        scene.highlights = vec![accent(blast, ReactionAccent::Burst(0.0), 0.0)];
        let muted = render_reaction_scene(&scene).expect("zero intensity scene");
        assert_eq!(muted.outcomes(), plain.outcomes());

        scene.highlights = vec![accent(blast, ReactionAccent::Burst(0.0), 1.0)];
        let accented = render_reaction_scene(&scene).expect("blast clips to the fixed page");
        // The added highlight root sits between the existing background and molecule roots.
        assert_eq!(accented.outcomes().len(), 3);
        assert_eq!(accented.outcomes()[2], plain.outcomes()[1]);
        let operations = reaction_highlight_operations(&scene);
        assert!(polygon_points(&operations).any(|point| point.y() == 0.0));
    }
}

#[test]
fn expressive_join_widens_the_coil_and_contact_flash() {
    let mut scene = unaccented_pair(240.0);
    for phase in [ReactionAccent::Gather(0.5), ReactionAccent::Snap(0.0)] {
        let mut height = |blast| {
            scene.highlights = vec![accent(blast, phase, 1.0)];
            let operations = reaction_highlight_operations(&scene);
            polygon_points(&operations)
                .map(|point| point.y())
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), y| {
                    (min.min(y), max.max(y))
                })
        };
        let (compact_top, compact_bottom) = height(ReactionBlast::Burst);
        let (bright_top, bright_bottom) = height(ReactionBlast::Lightning);
        assert!(bright_top < compact_top && bright_bottom > compact_bottom);
    }
}

#[test]
fn expressive_accents_fade_toward_the_authored_canvas_color() {
    let mut scene = unaccented_pair(240.0);
    // Sample the smoke rim, lightning afterglow, coil rim, and contact flash.
    for (blast, phase, intensity, on_blue, on_white) in [
        (
            ReactionBlast::Tnt,
            ReactionAccent::Burst(0.8),
            1.0,
            "435376",
            "edebee",
        ),
        (
            ReactionBlast::Lightning,
            ReactionAccent::Burst(0.75),
            1.0,
            "3e5273",
            "fffefc",
        ),
        (
            ReactionBlast::Lightning,
            ReactionAccent::Gather(0.1),
            1.0,
            "7087b6",
            "d7e3ff",
        ),
        (
            ReactionBlast::Tnt,
            ReactionAccent::Snap(0.5),
            0.8,
            "7193b6",
            "d8efff",
        ),
    ] {
        scene.highlights = vec![accent(blast, phase, intensity)];
        for (background, expected) in [("31476d", on_blue), ("ffffff", on_white)] {
            scene.background = rgb(background);
            let operations = reaction_highlight_operations(&scene);
            let fill = operations[0].fill().expect("accent polygon fill");
            assert_eq!(
                fill.export_rgb(),
                rgb(expected),
                "{blast:?} {phase:?} on {background}"
            );
        }
    }

    scene.highlights = vec![accent(
        ReactionBlast::Burst,
        ReactionAccent::Gather(0.1),
        1.0,
    )];
    let compact_on_white = reaction_highlight_operations(&scene);
    scene.background = rgb("31476d");
    assert_eq!(reaction_highlight_operations(&scene), compact_on_white);
}

fn unaccented_pair(y: f64) -> ReactionScene {
    let mut scene = scene();
    scene.arrows.clear();
    scene.highlights.clear();
    scene.atoms = vec![
        atom("one/oxygen", "O", point(160.0, y)),
        atom("one/carbon", "C", point(270.0, y)),
    ];
    scene
}

fn accent(blast: ReactionBlast, phase: ReactionAccent, intensity: f64) -> ReactionSceneHighlight {
    ReactionSceneHighlight::Accent {
        first: "one/oxygen".to_owned(),
        second: "one/carbon".to_owned(),
        phase,
        intensity,
        blast,
    }
}

fn polygon_points(operations: &[DocumentVectorOpV1]) -> impl Iterator<Item = RenderPoint> {
    operations
        .iter()
        .flat_map(|operation| operation.commands().expect("polygon commands"))
        .filter_map(|command| match command {
            PathCommandV1::MoveTo(point) | PathCommandV1::LineTo(point) => Some(*point),
            PathCommandV1::Close => None,
            _ => panic!("accent coordinates are defined by straight edges"),
        })
}
