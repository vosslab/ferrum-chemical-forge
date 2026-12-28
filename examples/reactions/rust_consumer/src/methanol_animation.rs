//! Demonstrate typed preparation, inspection, sampling, and export with methanol.

use std::{collections::BTreeMap, error::Error, fs, io, path::Path};

use ferrum_api::reaction::{
    self, AtomId, Highlight, Point, REACTION_SCHEMA_V2, ReactionCanvas, ReactionDocument,
    ReactionError, ReactionFrame, ReactionSources, ReactionStep, ReactionTiming, StructureSource,
};

const CARBON: &str = "methanol/c1";
const OXYGEN: &str = "methanol/o1";

pub(super) fn run(output_dir: &Path) -> Result<(), Box<dyn Error>> {
    let input = methanol_reaction(OXYGEN);
    let sources = methanol_sources();
    let prepared = reaction::prepare_reaction(input, &ReactionSources::new(&sources))?;
    let inspection = reaction::inspect_reaction(&prepared);

    // Inspect reports the initial pose and the committed endpoint of each step.
    assert_eq!(inspection.schema, REACTION_SCHEMA_V2);
    assert_eq!(inspection.duration_ms, 600);
    assert_eq!(prepared.label_size(), 20.0);
    assert_eq!(inspection.steps.len(), 1);
    let step = &inspection.steps[0];
    assert_eq!((step.start_ms, step.end_ms), (0, 400));
    check_pose(&inspection.initial, 45.0, 85.0, 70.0);
    check_pose(&step.state, 105.0, 145.0, 50.0);

    // Sample halfway to verify automatic target interpolation and a visible highlight.
    let halfway = reaction::sample_reaction(&prepared, 200)?;
    check_pose(&halfway, 75.0, 115.0, 60.0);
    assert_eq!(halfway.highlights, [halo_on(OXYGEN)]);
    let first = reaction::sample_reaction(&prepared, 0)?;
    let endpoint = reaction::sample_reaction(&prepared, step.end_ms)?;
    assert!(endpoint.highlights.is_empty());

    // A mistyped qualified atom ID identifies the step and offending reference.
    let bad_atom = "methanol/missing";
    match reaction::prepare_reaction(methanol_reaction(bad_atom), &ReactionSources::new(&sources)) {
        Err(ReactionError::Invalid(detail))
            if detail.contains("step 1") && detail.contains(bad_atom) =>
        {
            println!("Expected validation error: {detail}");
        }
        outcome => {
            return Err(
                io::Error::other(format!("expected unknown atom error, got {outcome:?}")).into(),
            );
        }
    }

    // Export uses the same prepared plan and caller-owned frame values.
    let first_svg = reaction::render_reaction_svg(&first)?;
    let endpoint_svg = reaction::render_reaction_svg(&endpoint)?;
    let webp = reaction::encode_reaction_webp(&prepared)?;
    assert!(std::str::from_utf8(&first_svg)?.contains("<svg"));
    assert!(std::str::from_utf8(&endpoint_svg)?.contains("<svg"));
    assert_ne!(first_svg, endpoint_svg);
    assert_eq!(webp.get(..4), Some(b"RIFF".as_slice()));
    assert_eq!(webp.get(8..12), Some(b"WEBP".as_slice()));
    // The extended WebP header carries the animation flag.
    assert_eq!(webp.get(12..16), Some(b"VP8X".as_slice()));
    assert!(webp.get(20).is_some_and(|flags| flags & 0x02 != 0));

    fs::create_dir_all(output_dir)?;
    fs::write(output_dir.join("first.svg"), first_svg)?;
    fs::write(output_dir.join("endpoint.svg"), endpoint_svg)?;
    fs::write(output_dir.join("methanol.webp"), webp)?;
    println!(
        "Verified and wrote methanol animation to {}",
        output_dir.display()
    );
    Ok(())
}

fn methanol_reaction(highlight_atom: &str) -> ReactionDocument {
    ReactionDocument {
        entities: Vec::new(),
        molecule_names: Vec::new(),
        schema: REACTION_SCHEMA_V2.to_owned(),
        initial: StructureSource::Cdml {
            cdml_file: "methanol_initial.cdml".to_owned(),
        },
        canvas: ReactionCanvas {
            width: 200,
            height: 120,
            background: "#ffffff".to_owned(),
        },
        timing: ReactionTiming {
            fps: 25,
            end_hold_ms: 200,
        },
        steps: vec![ReactionStep {
            duration_ms: 400,
            to: Some(StructureSource::Cdml {
                cdml_file: "methanol_product.cdml".to_owned(),
            }),
            highlights: vec![halo_on(highlight_atom)],
            ..ReactionStep::default()
        }],
        highlights: vec![],
    }
}

fn methanol_sources() -> BTreeMap<String, String> {
    BTreeMap::from([
        (
            "methanol_initial.cdml".to_owned(),
            include_str!("../../consumer/methanol_initial.cdml").to_owned(),
        ),
        (
            "methanol_product.cdml".to_owned(),
            include_str!("../../consumer/methanol_product.cdml").to_owned(),
        ),
    ])
}

fn halo_on(atom: &str) -> Highlight {
    Highlight::Atom {
        atom: AtomId(atom.to_owned()),
        color: "#00aaff".to_owned(),
    }
}

fn check_pose(frame: &ReactionFrame, carbon_x: f64, oxygen_x: f64, y: f64) {
    assert_eq!(frame.label_size, 20.0);
    assert_eq!(frame.atoms.len(), 2);
    for (id, x) in [(CARBON, carbon_x), (OXYGEN, oxygen_x)] {
        let position = frame
            .atoms
            .iter()
            .find(|atom| atom.id.as_str() == id)
            .map(|atom| atom.position);
        assert_eq!(position, Some(Point { x, y }), "position of {id}");
    }
    let [bond] = frame.bonds.as_slice() else {
        panic!("expected methanol to retain a single carbon-oxygen bond");
    };
    assert_eq!(
        (bond.bond.a.as_str(), bond.bond.b.as_str(), bond.order),
        (CARBON, OXYGEN, 1)
    );
}
