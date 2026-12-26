//! Pixel-level contracts through the public reaction and export APIs.

#[path = "reaction_visual/pixels.rs"]
mod pixels;
#[path = "reaction_visual/playback.rs"]
mod playback;

use std::collections::BTreeMap;

use ferrum_api::reaction::{self, PreparedReaction, ReactionDocument, ReactionSources};
use serde_json::{Value, json};
use webp_animation::Decoder;

use pixels::{Bounds, Pixels};

const CANVAS: (u32, u32) = (640, 320);
const METHANOL_AND_HYDROGEN: &str = r#"
<cdml xmlns="urn:ferrum:cdml" version="1.0">
  <molecule id="methanol">
    <atom id="c" name="C" explicit_hydrogens="3"><point x="110" y="95"/></atom>
    <atom id="o" name="O" explicit_hydrogens="1"><point x="235" y="95"/></atom>
    <bond id="co" start="c" end="o" type="n1"/>
  </molecule>
  <molecule id="hydrogen">
    <atom id="first" name="H" explicit_hydrogens="0"><point x="110" y="235"/></atom>
    <atom id="second" name="H" explicit_hydrogens="0"><point x="235" y="235"/></atom>
    <bond id="hh" start="first" end="second" type="n1"/>
  </molecule>
</cdml>"#;

fn prepare(document: &str, end_hold_ms: u32, steps: Value) -> PreparedReaction {
    let sources = BTreeMap::from([("fixture.cdml".to_owned(), document.to_owned())]);
    let input: ReactionDocument = serde_json::from_value(json!({
        "schema": "ferrum-reaction-v2",
        "initial": {"cdml_file": "fixture.cdml"},
        "canvas": {"width": CANVAS.0, "height": CANVAS.1, "background": "#ffffff"},
        "timing": {"fps": 10, "end_hold_ms": end_hold_ms},
        "steps": steps,
    }))
    .expect("reaction fixture decodes");
    reaction::prepare_reaction(input, &ReactionSources::new(&sources))
        .expect("reaction fixture prepares")
}

/// Use the same optical tolerance for C/O overshoot and raster rounding.
fn cap_height_matches(reference: Bounds, observed: Bounds) -> bool {
    reference.height().abs_diff(observed.height()) <= (reference.height() / 16).max(1)
}

fn baseline_matches(reference: Bounds, observed: Bounds) -> bool {
    reference.bottom.abs_diff(observed.bottom) <= (reference.height() / 16).max(1)
}

#[test]
fn glyph_oracle_rejects_a_48_to_60_cap_height_mismatch_and_baseline_drift() {
    // All three silhouettes have an H crossbar. The middle has a 48px cap on
    // the same baseline as the 60px reference. The last moves the 60px cap up.
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="240" height="100">
      <path fill="#fff" d="M0 0H240V100H0Z"/>
      <path d="M10 20h8v26h24V20h8v60h-8V54H18v26h-8Z"/>
      <path d="M90 32h7v20h18V32h7v48h-7V59H97v21h-7Z"/>
      <path d="M170 12h8v26h24V12h8v60h-8V46h-24v26h-8Z"/>
    </svg>"##;
    let pixmap = pixels::decode_svg(svg, (240, 100), 1);
    let ink = Pixels::new(pixmap.data(), (240, 100)).horizontal_ink(0..100);
    let [reference, short_cap, drifted] = ink.as_slice() else {
        panic!("three H silhouettes should be measurable: {ink:?}");
    };
    assert_eq!(
        (reference.height(), short_cap.height(), drifted.height()),
        (60, 48, 60)
    );
    assert!(
        baseline_matches(*reference, *short_cap) && !cap_height_matches(*reference, *short_cap)
    );
    assert!(cap_height_matches(*reference, *drifted) && !baseline_matches(*reference, *drifted));
}

#[test]
fn outlined_hydrogens_share_cap_height_and_baseline_with_atom_labels() {
    const MAGNIFICATION: u16 = 4;
    let scale = u32::from(MAGNIFICATION);
    let plan = prepare(METHANOL_AND_HYDROGEN, 170, json!([{ "duration_ms": 200 }]));
    let frame = reaction::sample_reaction(&plan, 0).expect("sample fixture");
    let svg = reaction::render_reaction_svg(&frame).expect("render label outlines");
    let raster = pixels::decode_svg(&svg, CANVAS, MAGNIFICATION);
    let image = Pixels::new(raster.data(), (CANVAS.0 * scale, CANVAS.1 * scale));
    let molecule = image.horizontal_ink(60 * scale..130 * scale);
    let elemental = image.horizontal_ink(200 * scale..270 * scale);
    let [on_carbon, count, carbon, co_bond, oxygen, on_oxygen] = molecule.as_slice() else {
        panic!("expected separate H, 3, C, bond, O, H ink: {molecule:?}");
    };
    let [element_h, hh_bond, other_h] = elemental.as_slice() else {
        panic!("expected separate H, bond, H ink: {elemental:?}");
    };
    // The elemental H glyphs sit on a second row 140 authored units below.
    for cap in [*on_carbon, *carbon, *oxygen, *on_oxygen] {
        let aligned = cap.translate(0, 140 * scale);
        assert!(
            cap_height_matches(*element_h, aligned),
            "cap heights: {element_h:?}, {aligned:?}"
        );
        assert!(
            baseline_matches(*element_h, aligned),
            "ink baselines: {element_h:?}, {aligned:?}"
        );
    }
    assert!(cap_height_matches(*element_h, *other_h) && baseline_matches(*element_h, *other_h));
    assert!(
        count.height() * 2 >= carbon.height() && count.height() * 5 <= carbon.height() * 4,
        "hydrogen count must be legible and smaller than capitals: {molecule:?}"
    );
    assert!(
        count.bottom > on_carbon.bottom,
        "count is a subscript: {molecule:?}"
    );
    assert_horizontal_bond(*carbon, *co_bond, *oxygen);
    assert_horizontal_bond(*element_h, *hh_bond, *other_h);
}

fn assert_horizontal_bond(left: Bounds, bond: Bounds, right: Bounds) {
    let stroke = f64::from(bond.height());
    assert!(bond.left < bond.right && bond.right - bond.left > bond.height() * 10);
    for (glyph, gap) in [
        (left, bond.left - left.right),
        (right, right.left - bond.right),
    ] {
        let gap = f64::from(gap);
        let glyph_height = f64::from(glyph.height());
        let center_error =
            (f64::from(glyph.top + glyph.bottom) - f64::from(bond.top + bond.bottom)).abs() / 2.0;
        assert!(
            (0.20..=1.75).contains(&(gap / stroke)) && gap / glyph_height <= 0.22,
            "gap={gap}, stroke={stroke}, glyph={glyph:?}, bond={bond:?}"
        );
        assert!(
            center_error / glyph_height <= 0.12,
            "off-axis bond: {glyph:?}, {bond:?}"
        );
    }
}

#[test]
fn lossless_webp_keeps_glyph_and_bond_geometry_through_rigid_motion() {
    let plan = prepare(
        METHANOL_AND_HYDROGEN,
        170,
        json!([{
            "duration_ms": 400,
            "animation": {"style": "smooth"},
            "motions": [{
                "kind": "translate_group", "atoms": ["methanol/c", "methanol/o"],
                "by": { "x": 80, "y": 24 }
            }]
        }]),
    );
    let webp = reaction::encode_reaction_webp(&plan).expect("encode rigid motion");
    let decoder = Decoder::new(&webp).expect("decode rigid motion WebP");
    assert_eq!(decoder.dimensions(), CANVAS);
    let frames: Vec<_> = decoder.into_iter().collect();
    assert_eq!(
        frames
            .iter()
            .map(|frame| frame.timestamp())
            .collect::<Vec<_>>(),
        [100, 200, 300, 400, 570]
    );

    // These integer shifts express authored 1:1 placement and linear timing.
    let initial = Pixels::new(frames[0].data(), CANVAS);
    let initial_methanol = initial.horizontal_ink(65..150);
    assert_eq!(initial_methanol.len(), 6, "initial methanol chemistry ink");
    let initial_elemental = initial.horizontal_ink(200..270);
    assert_eq!(
        initial_elemental.len(),
        3,
        "initial elemental hydrogen chemistry ink"
    );
    for (decoded, displacement) in
        frames
            .iter()
            .zip([(0, 0), (20, 6), (40, 12), (60, 18), (80, 24)])
    {
        let image = Pixels::new(decoded.data(), CANVAS);
        let expected = initial_methanol
            .iter()
            .map(|glyph| glyph.translate(displacement.0, displacement.1))
            .collect::<Vec<_>>();
        assert_eq!(
            image.horizontal_ink(65..150),
            expected,
            "translated ink at decoded frame end {}",
            decoded.timestamp()
        );
        assert_eq!(
            image.horizontal_ink(200..270),
            initial_elemental,
            "stationary H-H at decoded frame end {}",
            decoded.timestamp()
        );
    }
}
