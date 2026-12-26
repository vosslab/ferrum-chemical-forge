use ferrum_api::reaction;
use resvg::tiny_skia::Pixmap;
use serde_json::json;
use webp_animation::Decoder;

use super::pixels::{self, Pixel, Pixels};
use super::{CANVAS, prepare};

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
fn decoded_proton_transfer_shows_bond_and_charge_changes_at_the_authored_boundary() {
    let old_bond = json!({"a": "water/donor", "b": "water/proton"});
    let new_bond = json!({"a": "water/proton", "b": "hydroxide/acceptor"});
    let plan = prepare(
        WATER_AND_HYDROXIDE,
        170,
        json!([{
            "duration_ms": 250,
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
    // The upper-right windows sit above the O cap and exclude the attached H.
    assert_eq!(before.count(114..141, 132..148, dark), 0);
    assert!(
        after.count(114..141, 132..148, dark) > 0,
        "new negative charge on donor oxygen"
    );
    assert!(
        before.count(434..461, 132..148, dark) > 0,
        "initial negative charge on acceptor oxygen"
    );
    assert_eq!(after.count(434..461, 132..148, dark), 0);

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
    let dark_glyph = (423..437)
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
