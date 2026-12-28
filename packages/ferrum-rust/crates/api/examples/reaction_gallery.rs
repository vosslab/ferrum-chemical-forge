//! Render and verify the authored reaction animation gallery.
//!
//! From the Rust workspace, run `cargo run --release --locked -p ferrum-api
//! --example reaction_gallery -- ../../examples/reactions ../../output_reactions`.

#[path = "support/authored_pose_audit.rs"]
mod authored_pose_audit;

use std::{collections::BTreeSet, error::Error, fs, io, path::Path, time::Instant};

use ferrum_api::reaction::{
    self, ArrowSource, ArrowTarget, BondRef, FrameAtom, Highlight, PreparedReaction,
    ReactionDocument, ReactionFrame, ReactionSources,
};
use resvg::tiny_skia::{IntSize, Pixmap, Transform};
use resvg::usvg::{Options, Resolvers, Tree};
use serde::Serialize;
use webp_animation::Decoder;

use authored_pose_audit::audit_authored_poses;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const CARBONYL_C: &str = "acetaldehyde/carbonyl_carbon";
const CARBONYL_O: &str = "acetaldehyde/carbonyl_oxygen";

#[derive(Serialize)]
struct GallerySummary {
    schema: &'static str,
    examples: Vec<ExampleSummary>,
}

#[derive(Serialize)]
struct ExampleSummary {
    name: &'static str,
    duration_ms: u32,
    sampled_svg_ms: u32,
    decoded_frame_count: usize,
    proof_times_ms: &'static [u32],
    svg: String,
    webp: String,
    proof_directory: String,
}

struct Example {
    name: &'static str,
    svg_ms: u32,
    duration_ms: u32,
    proof_ms: &'static [u32],
    verify: fn(&PreparedReaction) -> Result<()>,
}

const EXAMPLES: &[Example] = &[
    Example {
        name: "highlight_oxygen",
        svg_ms: 1600,
        duration_ms: 4240,
        proof_ms: &[0, 1600, 3240],
        verify: check_oxygen_highlight,
    },
    Example {
        name: "highlight_carbonyl",
        svg_ms: 2200,
        duration_ms: 5120,
        proof_ms: &[0, 1400, 2200, 4120],
        verify: check_carbonyl_highlight,
    },
    Example {
        name: "rigid_water_motion",
        svg_ms: 2960,
        duration_ms: 6560,
        proof_ms: &[0, 2000, 2960, 3680, 5120],
        verify: check_rigid_water,
    },
    Example {
        name: "proton_transfer",
        svg_ms: 3040,
        duration_ms: 6520,
        proof_ms: &[0, 2200, 3040, 3760, 5080],
        verify: check_proton_transfer,
    },
    Example {
        name: "bond_order_change",
        svg_ms: 3760,
        duration_ms: 7040,
        proof_ms: &[0, 2040, 3760, 4320, 5560],
        verify: check_hydrogenation,
    },
    Example {
        name: "carbonyl_hydration",
        svg_ms: 7000,
        duration_ms: 14520,
        proof_ms: &[0, 3000, 3840, 7000, 8160, 10400, 11400, 12720],
        verify: check_hydration,
    },
    Example {
        name: "hemiacetal",
        svg_ms: 5200,
        duration_ms: 9000,
        proof_ms: &[0, 2200, 3520, 4560, 5200, 7000],
        verify: check_hemiacetal,
    },
    Example {
        name: "enolase",
        svg_ms: 4880,
        duration_ms: 6280,
        proof_ms: &[0, 1200, 2040, 2360, 3160, 3460, 3960, 4880],
        verify: check_enolase,
    },
    Example {
        name: "glycolysis",
        svg_ms: 6500,
        duration_ms: 15000,
        proof_ms: &[0, 2000, 4100, 5000, 6040, 6500, 8000, 11200, 14000],
        verify: check_glycolysis,
    },
    Example {
        name: "hcl_cleavage",
        svg_ms: 800,
        duration_ms: 2400,
        proof_ms: &[0, 360, 720, 750, 800, 1500],
        verify: check_target_transition,
    },
    Example {
        name: "association",
        svg_ms: 1000,
        duration_ms: 2400,
        proof_ms: &[0, 500, 720, 800, 1000, 1080, 1200, 1280, 1500],
        verify: check_target_transition,
    },
    Example {
        name: "structure_interpolation",
        svg_ms: 920,
        duration_ms: 2700,
        proof_ms: &[0, 920, 1800],
        verify: check_target_transition,
    },
    Example {
        name: "mapped_proton_transfer",
        svg_ms: 900,
        duration_ms: 4400,
        proof_ms: &[0, 480, 900, 920, 1800, 3200],
        verify: check_target_transition,
    },
];

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [input, output] = args.as_slice() else {
        return Err(
            io::Error::other("usage: reaction_gallery INPUT_DIRECTORY OUTPUT_DIRECTORY").into(),
        );
    };
    let input = Path::new(input);
    let output = Path::new(output);
    let summary_path = output.join("summary.json");
    if summary_path.exists() {
        fs::remove_file(&summary_path)?;
    }
    let prepared = prepare_examples(input)?;
    fs::create_dir_all(output)?;
    let examples = prepared
        .iter()
        .map(|(example, reaction)| write_example(example, reaction, output))
        .collect::<Result<_>>()?;
    let summary = GallerySummary {
        schema: "ferrum-reaction-gallery-summary-v1",
        examples,
    };
    fs::write(summary_path, serde_json::to_vec_pretty(&summary)?)?;
    Ok(())
}

fn prepare_examples(input: &Path) -> Result<Vec<(&'static Example, PreparedReaction)>> {
    let read = |name: &str| {
        fs::read_to_string(input.join(name))
            .map_err(|error| reaction::ReactionError::Invalid(format!("{name}: {error}")))
    };
    let sources = ReactionSources::new(&read);
    let mut prepared = Vec::with_capacity(EXAMPLES.len());
    let mut violations = 0;
    for example in EXAMPLES {
        eprintln!("Checking {}", example.name);
        let json = fs::read(input.join(format!("{}.json", example.name)))?;
        let document: ReactionDocument = serde_json::from_slice(&json)?;
        let reaction = reaction::prepare_reaction(document, &sources)?;
        let (_, outliers) = audit_authored_poses(example.name, input, &reaction);
        violations += outliers;
        prepared.push((example, reaction));
    }
    if violations != 0 {
        return Err(
            io::Error::other(format!("{violations} authored bond ratios outside range")).into(),
        );
    }
    Ok(prepared)
}

fn write_example(
    example: &Example,
    reaction: &PreparedReaction,
    output: &Path,
) -> Result<ExampleSummary> {
    let start = Instant::now();
    reaction::validate_reaction(reaction)?;
    let inspection = reaction::inspect_reaction(reaction);
    assert_eq!(inspection.duration_ms, example.duration_ms);
    assert_eq!(inspection.canvas.background, "#ffffff");
    check_atom_conservation(reaction);
    (example.verify)(reaction)?;

    let frame = reaction::sample_reaction(reaction, example.svg_ms)?;
    let svg = reaction::render_reaction_svg(&frame)?;
    let independent_svg = rasterize_svg(&svg)?;
    let webp = reaction::encode_reaction_webp(reaction)?;
    let frames = decode_proof_frames(example, reaction, &webp, &independent_svg, output)?;
    fs::write(output.join(format!("{}.svg", example.name)), svg)?;
    fs::write(output.join(format!("{}.webp", example.name)), webp)?;
    println!(
        "{}: {} ms, {frames} decoded frames, {} landmark PNGs ({:.2}s)",
        example.name,
        inspection.duration_ms,
        example.proof_ms.len(),
        start.elapsed().as_secs_f64(),
    );
    Ok(ExampleSummary {
        name: example.name,
        duration_ms: example.duration_ms,
        sampled_svg_ms: example.svg_ms,
        decoded_frame_count: frames,
        proof_times_ms: example.proof_ms,
        svg: format!("{}.svg", example.name),
        webp: format!("{}.webp", example.name),
        proof_directory: format!("proof/{}", example.name),
    })
}

fn rasterize_svg(svg: &[u8]) -> Result<Pixmap> {
    let text = std::str::from_utf8(svg)?;
    assert!(text.contains("<path"), "missing vector chemistry");
    assert!(
        !text.contains("<text") && !text.contains("<image"),
        "expected outlines"
    );
    let tree = Tree::from_data(svg, &Options::default(), &Resolvers::default())?;
    let (width, height) = tree.size().to_int_size().dimensions();
    let mut pixmap =
        Pixmap::new(width, height).ok_or_else(|| io::Error::other("allocate SVG raster"))?;
    resvg::render(&tree, Transform::identity(), &mut pixmap.as_mut());
    Ok(pixmap)
}

fn decode_proof_frames(
    example: &Example,
    reaction: &PreparedReaction,
    webp: &[u8],
    svg: &Pixmap,
    output: &Path,
) -> Result<usize> {
    assert_eq!(loop_count(webp), Some(0), "indefinite WebP loop");
    let decoder = Decoder::new(webp)?;
    let canvas = &reaction.input().canvas;
    let dimensions = (canvas.width, canvas.height);
    assert_eq!(decoder.dimensions(), dimensions);
    assert_eq!((svg.width(), svg.height()), dimensions);
    let size = IntSize::from_wh(canvas.width, canvas.height)
        .ok_or_else(|| io::Error::other("proof canvas dimensions"))?;
    let proof_dir = output.join("proof").join(example.name);
    fs::create_dir_all(&proof_dir)?;
    let mut landmarks = example.proof_ms.iter().copied().peekable();
    let mut previous_end_ms = 0;
    let mut frames = 0;
    for decoded in decoder {
        let end_ms = u32::try_from(decoded.timestamp())?;
        assert!(
            previous_end_ms < end_ms,
            "WebP frame must have positive duration"
        );
        // Bond commits and authored waypoints can fall between regular samples.
        assert!(
            end_ms <= reaction.duration_ms(),
            "WebP frame end must not exceed the reaction duration"
        );
        assert_eq!(decoded.dimensions(), dimensions);
        while let Some(at_ms) = landmarks.next_if(|at_ms| *at_ms < end_ms) {
            assert!(at_ms >= previous_end_ms);
            let expected_frame = reaction::sample_reaction(reaction, at_ms)?;
            let expected_pixels = reaction::render_reaction_rgba(&expected_frame)?;
            assert!(
                decoded.data() == expected_pixels,
                "decoded WebP disagrees at {at_ms} ms"
            );
            let (pixels, remainder) = decoded.data().as_chunks::<4>();
            assert!(remainder.is_empty() && pixels.iter().all(|pixel| pixel[3] == 255));
            check_overlay_pixels(&expected_frame, pixels);
            if at_ms == example.svg_ms {
                let (svg_pixels, remainder) = svg.data().as_chunks::<4>();
                assert!(remainder.is_empty());
                check_shared_ink(svg_pixels, pixels);
            }
            let png = Pixmap::from_vec(decoded.data().to_vec(), size)
                .ok_or_else(|| io::Error::other("decoded canvas must contain RGBA pixels"))?;
            png.save_png(proof_dir.join(format!("{at_ms:05}ms.png")))?;
        }
        previous_end_ms = end_ms;
        frames += 1;
    }
    assert_eq!(
        previous_end_ms, example.duration_ms,
        "decoded loop duration"
    );
    assert!(landmarks.next().is_none(), "missed a proof frame");
    assert!(
        frames > 1,
        "animated examples need more than one decoded frame"
    );
    Ok(frames)
}

fn check_overlay_pixels(frame: &ReactionFrame, pixels: &[[u8; 4]]) {
    for (color, rgba) in [
        ("#a8d9ed", [168, 217, 237, 255]),
        ("#f5c88d", [245, 200, 141, 255]),
    ] {
        let expected = frame.highlights.iter().any(|highlight| match highlight {
            Highlight::Region {
                color: authored, ..
            }
            | Highlight::Atom {
                color: authored, ..
            }
            | Highlight::Bond {
                color: authored, ..
            } => authored == color,
        });
        let present = pixels.contains(&rgba);
        // Highlight fills can be entirely covered by a later opaque bond or
        // glyph at a valid choreography landmark. The frame model and the
        // byte-for-byte WebP/RGBA comparison above establish its presence;
        // only an unrequested highlight color is an observable error here.
        assert!(
            expected || !present,
            "unexpected halo color {color} at {} ms",
            frame.at_ms
        );
    }
    let arrow_ink = pixels.contains(&[36, 61, 118, 255]);
    assert_eq!(
        arrow_ink,
        !frame.arrows.is_empty(),
        "decoded arrow ink at {} ms",
        frame.at_ms
    );
}

// Compare interior ink so that minor differences in edge antialiasing do not
// obscure missing labels, bonds, or other displaced chemistry.
fn check_shared_ink(svg: &[[u8; 4]], webp: &[[u8; 4]]) {
    fn dark(pixel: &[u8; 4]) -> bool {
        pixel[3] == 255 && pixel[..3].iter().all(|channel| *channel < 120)
    }

    assert_eq!(svg.len(), webp.len());
    let mut shared = 0;
    let mut union = 0;
    for (svg, webp) in svg.iter().zip(webp) {
        let (svg, webp) = (dark(svg), dark(webp));
        shared += usize::from(svg && webp);
        union += usize::from(svg || webp);
    }
    assert!(
        union > 0 && shared * 100 >= union * 90,
        "dark SVG and WebP ink overlap {shared}/{union}"
    );
}

// ANIM holds a four-byte background followed by the RIFF loop count.
fn loop_count(webp: &[u8]) -> Option<u16> {
    if webp.get(..4)? != b"RIFF" || webp.get(8..12)? != b"WEBP" {
        return None;
    }
    let mut chunks = webp.get(12..)?;
    while let Some(header) = chunks.get(..8) {
        let size = u32::from_le_bytes(header[4..8].try_into().ok()?) as usize;
        let payload = chunks.get(8..8 + size)?;
        if &header[..4] == b"ANIM" {
            return Some(u16::from_le_bytes(payload.get(4..6)?.try_into().ok()?));
        }
        chunks = chunks.get(8 + size + size % 2..)?;
    }
    None
}

fn check_atom_conservation(reaction: &PreparedReaction) {
    let [initial, endpoints @ ..] = reaction.endpoints() else {
        panic!("a prepared reaction has an initial state");
    };
    let atoms = atom_inventory(initial);
    let charge = net_charge(initial);
    for endpoint in endpoints {
        assert_eq!(
            atom_inventory(endpoint),
            atoms,
            "atoms and attached H counts changed"
        );
        assert_eq!(net_charge(endpoint), charge, "net formal charge changed");
    }
}

fn atom_inventory(frame: &ReactionFrame) -> BTreeSet<(&str, &str, Option<u32>)> {
    frame
        .atoms
        .iter()
        .map(|atom| {
            (
                atom.id.as_str(),
                atom.element.as_str(),
                atom.explicit_hydrogens,
            )
        })
        .collect()
}

fn net_charge(frame: &ReactionFrame) -> i32 {
    frame.atoms.iter().map(|atom| atom.charge).sum()
}

fn atom<'a>(frame: &'a ReactionFrame, id: &str) -> &'a FrameAtom {
    frame
        .atoms
        .iter()
        .find(|atom| atom.id.as_str() == id)
        .unwrap_or_else(|| panic!("missing {id} at {} ms", frame.at_ms))
}

fn bond_matches(bond: &BondRef, a: &str, b: &str) -> bool {
    let (left, right) = (bond.a.as_str(), bond.b.as_str());
    (left, right) == (a, b) || (left, right) == (b, a)
}

fn check_bond(frame: &ReactionFrame, a: &str, b: &str, order: Option<u8>) {
    let found = frame
        .bonds
        .iter()
        .find(|bond| bond_matches(&bond.bond, a, b))
        .map(|bond| bond.order);
    assert_eq!(found, order, "{a} to {b} at {} ms", frame.at_ms);
}

fn check_oxygen_highlight(reaction: &PreparedReaction) -> Result<()> {
    let initial = reaction::sample_reaction(reaction, 0)?;
    let marked = reaction::sample_reaction(reaction, 1600)?;
    assert!(initial.highlights.is_empty());
    assert!(
        matches!(&marked.highlights[..], [Highlight::Atom { atom, .. }] if atom.as_str() == "ethanol/oxygen")
    );
    assert_eq!(marked.bonds, initial.bonds);
    Ok(())
}

fn check_carbonyl_highlight(reaction: &PreparedReaction) -> Result<()> {
    let oxygen = reaction::sample_reaction(reaction, 1400)?;
    let group = reaction::sample_reaction(reaction, 2200)?;
    assert!(
        matches!(&oxygen.highlights[..], [Highlight::Atom { atom, .. }] if atom.as_str() == CARBONYL_O)
    );
    assert!(
        matches!(&group.highlights[..], [Highlight::Atom { atom, .. }, Highlight::Bond { bond, .. }]
        if atom.as_str() == CARBONYL_O && bond_matches(bond, CARBONYL_C, CARBONYL_O))
    );
    check_bond(&group, CARBONYL_C, CARBONYL_O, Some(2));
    Ok(())
}

fn check_rigid_water(reaction: &PreparedReaction) -> Result<()> {
    const O: &str = "water/oxygen";
    const H1: &str = "water/left_hydrogen";
    const H2: &str = "water/right_hydrogen";
    let initial = reaction::sample_reaction(reaction, 0)?;
    let moving = reaction::sample_reaction(reaction, 2000)?;
    let translated = reaction::sample_reaction(reaction, 3680)?;
    let rotated = reaction::sample_reaction(reaction, 5120)?;
    for state in [&moving, &translated, &rotated] {
        assert_eq!(state.bonds, initial.bonds);
        for (a, b) in [(O, H1), (O, H2), (H1, H2)] {
            let distance = |frame: &ReactionFrame| {
                let (a, b) = (atom(frame, a).position, atom(frame, b).position);
                (a.x - b.x).hypot(a.y - b.y)
            };
            assert!(
                (distance(state) - distance(&initial)).abs() < 1e-6,
                "water lost rigid geometry"
            );
        }
    }
    assert!(
        atom(&moving, O).position.y < atom(&translated, O).position.y - 40.0,
        "curved path must depart from the endpoint line"
    );
    assert_eq!(atom(&translated, O).position, atom(&rotated, O).position);
    assert_ne!(atom(&translated, H1).position, atom(&rotated, H1).position);
    Ok(())
}

fn check_proton_transfer(reaction: &PreparedReaction) -> Result<()> {
    const DONOR: &str = "hydronium/oxygen";
    const PROTON: &str = "hydronium/transferred_hydrogen";
    const ACCEPTOR: &str = "methoxide/alkoxide_oxygen";
    let before = &reaction.endpoints()[2];
    let after = &reaction.endpoints()[3];
    check_bond(before, DONOR, PROTON, Some(1));
    check_bond(before, ACCEPTOR, PROTON, None);
    check_bond(after, DONOR, PROTON, None);
    check_bond(after, ACCEPTOR, PROTON, Some(1));
    assert_eq!(
        (atom(before, DONOR).charge, atom(before, ACCEPTOR).charge),
        (1, -1)
    );
    assert_eq!(
        (atom(after, DONOR).charge, atom(after, ACCEPTOR).charge),
        (0, 0)
    );
    assert_eq!(atom(after, PROTON).element, "H");
    assert_eq!(atom(after, DONOR).explicit_hydrogens, Some(2));
    Ok(())
}

fn check_hydrogenation(reaction: &PreparedReaction) -> Result<()> {
    const C1: &str = "ethene/left_carbon";
    const C2: &str = "ethene/right_carbon";
    const H1: &str = "hydrogen/left_hydrogen";
    const H2: &str = "hydrogen/right_hydrogen";
    let before = &reaction.endpoints()[2];
    let after = &reaction.endpoints()[3];
    check_bond(before, C1, C2, Some(2));
    check_bond(before, H1, H2, Some(1));
    check_bond(after, C1, C2, Some(1));
    check_bond(after, H1, H2, None);
    check_bond(after, C1, H1, Some(1));
    check_bond(after, C2, H2, Some(1));
    Ok(())
}

fn check_hydration(reaction: &PreparedReaction) -> Result<()> {
    const ACID: &str = "acid/oxygen";
    const ACID_H: &str = "acid/transferred_hydrogen";
    const WATER: &str = "attacking_water/nucleophilic_oxygen";
    const WATER_H: &str = "attacking_water/leaving_hydrogen";
    for (at_ms, source, anchor, sink) in [
        (3000, CARBONYL_O, ACID_H, ACID),
        (7000, WATER, CARBONYL_C, CARBONYL_O),
        (10400, ACID, WATER_H, WATER),
    ] {
        let arrows = reaction::sample_reaction(reaction, at_ms)?.arrows;
        let [formation, relief] = arrows.as_slice() else {
            panic!("expected electron-flow pair at {at_ms} ms");
        };
        assert!(
            matches!(&formation.from, ArrowSource::Atom { atom, .. } if atom.as_str() == source)
        );
        assert!(
            matches!(&formation.to, ArrowTarget::FormingBond { bond } if bond_matches(bond, source, anchor))
        );
        assert!(
            matches!(&relief.from, ArrowSource::Bond { bond } if bond_matches(bond, anchor, sink))
        );
        assert!(matches!(&relief.to, ArrowTarget::Atom { atom } if atom.as_str() == sink));
    }
    let initial = reaction::sample_reaction(reaction, 0)?;
    let protonated_carbonyl = reaction::sample_reaction(reaction, 3840)?;
    let protonated_diol = reaction::sample_reaction(reaction, 8160)?;
    let hydrate = reaction::sample_reaction(reaction, 11400)?;
    for (frame, charges) in [
        (&initial, [1, 0, 0]),
        (&protonated_carbonyl, [0, 1, 0]),
        (&protonated_diol, [0, 0, 1]),
        (&hydrate, [1, 0, 0]),
    ] {
        assert!(frame.arrows.is_empty());
        assert_eq!(
            [ACID, CARBONYL_O, WATER].map(|id| atom(frame, id).charge),
            charges
        );
        assert_eq!(atom(frame, ACID).explicit_hydrogens, Some(2));
        assert_eq!(atom(frame, WATER).explicit_hydrogens, Some(1));
    }
    check_bond(&initial, ACID, ACID_H, Some(1));
    check_bond(&protonated_carbonyl, ACID, ACID_H, None);
    check_bond(&protonated_carbonyl, CARBONYL_O, ACID_H, Some(1));
    check_bond(&protonated_carbonyl, CARBONYL_C, CARBONYL_O, Some(2));
    check_bond(&protonated_carbonyl, CARBONYL_C, WATER, None);
    check_bond(&protonated_diol, CARBONYL_C, CARBONYL_O, Some(1));
    check_bond(&protonated_diol, CARBONYL_C, WATER, Some(1));
    check_bond(&protonated_diol, WATER, WATER_H, Some(1));
    check_bond(&hydrate, CARBONYL_C, CARBONYL_O, Some(1));
    check_bond(&hydrate, CARBONYL_C, WATER, Some(1));
    check_bond(&hydrate, CARBONYL_O, ACID_H, Some(1));
    check_bond(&hydrate, ACID, WATER_H, Some(1));
    check_bond(&hydrate, WATER, WATER_H, None);
    Ok(())
}

fn check_hemiacetal(reaction: &PreparedReaction) -> Result<()> {
    const METHANOL_O: &str = "methanol/oxygen";
    const TRANSFERRED_H: &str = "methanol/transferred_hydrogen";
    let before = &reaction.endpoints()[2];
    let after = &reaction.endpoints()[3];
    check_bond(before, CARBONYL_C, CARBONYL_O, Some(2));
    check_bond(before, METHANOL_O, TRANSFERRED_H, Some(1));
    check_bond(before, CARBONYL_C, METHANOL_O, None);
    check_bond(after, CARBONYL_C, CARBONYL_O, Some(1));
    check_bond(after, CARBONYL_C, METHANOL_O, Some(1));
    check_bond(after, METHANOL_O, TRANSFERRED_H, None);
    check_bond(after, CARBONYL_O, TRANSFERRED_H, Some(1));
    check_bond(after, METHANOL_O, "methanol/alkoxy_methyl", Some(1));
    assert!(after.atoms.iter().all(|atom| atom.charge == 0));
    Ok(())
}

fn check_enolase(reaction: &PreparedReaction) -> Result<()> {
    const C2: &str = "phosphoglycerate/carbon_2";
    const C3: &str = "phosphoglycerate/carbon_3";
    const WATER_O: &str = "phosphoglycerate/hydroxyl_oxygen";
    const HYDROXYL_H: &str = "phosphoglycerate/hydroxyl_hydrogen";
    const TRANSFERRED_H: &str = "phosphoglycerate/transferred_hydrogen";
    let before = &reaction.endpoints()[0];
    let after = &reaction::sample_reaction(reaction, reaction.duration_ms())?;
    check_bond(before, C2, C3, Some(1));
    check_bond(before, C2, TRANSFERRED_H, Some(1));
    check_bond(before, C3, WATER_O, Some(1));
    check_bond(before, WATER_O, HYDROXYL_H, Some(1));
    check_bond(after, C2, C3, Some(2));
    check_bond(after, C2, TRANSFERRED_H, None);
    check_bond(after, C3, WATER_O, None);
    check_bond(after, WATER_O, TRANSFERRED_H, Some(1));
    check_bond(after, WATER_O, HYDROXYL_H, Some(1));
    check_bond(after, C2, "phosphoglycerate/phosphate_bridge", Some(1));
    assert_eq!(atom(after, WATER_O).explicit_hydrogens, Some(0));
    assert_eq!(atom(after, WATER_O).charge, 0);
    assert_eq!(net_charge(after), -3);
    Ok(())
}

fn check_glycolysis(reaction: &PreparedReaction) -> Result<()> {
    let initial = &reaction.endpoints()[0];
    let split = reaction::sample_reaction(reaction, 5000)?;
    let transfer = reaction::sample_reaction(reaction, 6500)?;
    let products = reaction::sample_reaction(reaction, reaction.duration_ms())?;
    assert_eq!(initial.atoms.len(), 30);
    assert_eq!(net_charge(initial), -4);
    assert_eq!(initial.stereo.len(), 3);
    assert_eq!(split.stereo.len(), 1);
    assert_eq!(products.stereo.len(), 2);
    for id in ["sugar/h3", "sugar/h4"] {
        let moving = atom(&transfer, id).position;
        assert_ne!(moving, atom(&split, id).position);
        assert_ne!(moving, atom(&products, id).position);
    }
    check_bond(initial, "sugar/c3", "sugar/c4", Some(1));
    check_bond(&split, "sugar/c3", "sugar/c4", None);
    check_bond(&split, "sugar/c2", "sugar/o2", Some(2));
    check_bond(&split, "sugar/c4", "sugar/o4", Some(2));
    check_bond(&products, "sugar/c2", "sugar/o2", Some(1));
    check_bond(&products, "sugar/c3", "sugar/o3", Some(2));
    check_bond(&products, "sugar/c4", "sugar/o4", Some(2));
    Ok(())
}

fn check_target_transition(reaction: &PreparedReaction) -> Result<()> {
    let initial = reaction::sample_reaction(reaction, 0)?;
    let final_frame = reaction::sample_reaction(reaction, reaction.duration_ms())?;
    assert_eq!(atom_inventory(&initial), atom_inventory(&final_frame));
    assert_eq!(net_charge(&initial), net_charge(&final_frame));
    assert_ne!(
        initial.atoms, final_frame.atoms,
        "target animation must move a pose"
    );
    Ok(())
}
