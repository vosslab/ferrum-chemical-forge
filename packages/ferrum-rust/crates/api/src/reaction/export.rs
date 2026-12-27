//! SVG, raster, and animated WebP lowering for reaction frames.

use std::num::NonZeroU32;
use std::{collections::BTreeMap, fmt::Display};

use ferrum_render::{
    AtomMarkRenderFacts, AtomMarkRenderKind, DocumentRenderPlanV1, LOCAL_PNG_ENCODED_BYTES_V1,
    LOCAL_PNG_RAW_RGBA_BYTES_V1, LOCAL_SVG_COMPLETED_BYTES_V1, PngBackgroundV1, PngPixelSizeV1,
    PositiveFinite, ReactionBondTransition, ReactionHydrogenSide, ReactionScene,
    ReactionSceneArrow, ReactionSceneAtom, ReactionSceneBond, ReactionSceneHighlight,
    RenderPaintV3, RenderPoint, Rgb24, SvgOutputBudgetV1, local_png_render_request_v1,
    render_document_plan_to_png_v1, render_document_plan_to_rgba_v1,
    render_document_plan_to_svg_with_budget_v1, render_reaction_scene,
};
use webp_animation::{
    AnimParams, ColorMode, Encoder, EncoderOptions, EncodingConfig, EncodingType,
};

use super::arrows::resolve_frame_arrows;
use super::engine::{admitted_color, animation_timestamps, validate_render_frame};
use super::{
    BondTransition, FrameAtom, FrameMark, Highlight, HydrogenSide, Point, PreparedReaction,
    ReactionError, ReactionFrame, sample_reaction,
};

const MAX_WEBP_BYTES: usize = 64 * 1024 * 1024;
const ELECTRON_ARROW_COLOR: &str = "243d76";

/// Render one reaction frame with the native Ferrum SVG renderer.
///
/// # Errors
///
/// Returns [`ReactionError::Render`] if the frame cannot be rendered on its
/// canvas or the SVG exceeds the output size limit.
pub fn render_reaction_svg(frame: &ReactionFrame) -> Result<Vec<u8>, ReactionError> {
    let plan = render_plan(frame)?;
    let budget = SvgOutputBudgetV1::new(LOCAL_SVG_COMPLETED_BYTES_V1).map_err(render_error)?;
    let svg = render_document_plan_to_svg_with_budget_v1(&plan, budget).map_err(render_error)?;
    Ok(svg.into_artifact().into_string().into_bytes())
}

/// Render one frame to top-down, tightly packed RGBA8 pixels.
///
/// # Errors
///
/// Returns [`ReactionError::Render`] if the frame cannot be rendered on its
/// canvas or the pixel buffer exceeds the raster size limit.
pub fn render_reaction_rgba(frame: &ReactionFrame) -> Result<Vec<u8>, ReactionError> {
    let plan = render_plan(frame)?;
    let pixels = pixel_size(frame)?;
    let rgba = render_document_plan_to_rgba_v1(
        &plan,
        pixels,
        PngBackgroundV1::Transparent,
        LOCAL_PNG_RAW_RGBA_BYTES_V1,
    )
    .map_err(render_error)?;
    Ok(rgba.into_artifact())
}

/// Render one frame to PNG at its exact canvas dimensions.
///
/// # Errors
///
/// Returns [`ReactionError::Render`] if the frame cannot be rendered or encoded
/// as PNG within the raster and output size limits.
pub fn render_reaction_png(frame: &ReactionFrame) -> Result<Vec<u8>, ReactionError> {
    let plan = render_plan(frame)?;
    let pixels = pixel_size(frame)?;
    let request = local_png_render_request_v1(
        pixels,
        PngBackgroundV1::Transparent,
        LOCAL_PNG_RAW_RGBA_BYTES_V1,
        LOCAL_PNG_ENCODED_BYTES_V1,
    );
    let png = render_document_plan_to_png_v1(&plan, request).map_err(render_error)?;
    Ok(png.into_artifact().into_bytes())
}

/// Encode the admitted fixed-canvas animation as lossless, infinitely looping WebP.
///
/// # Errors
///
/// Returns [`ReactionError::Invalid`] if a frame cannot be sampled,
/// [`ReactionError::Render`] if it cannot be rendered, or
/// [`ReactionError::Encode`] if WebP encoding fails or exceeds the output size limit.
pub fn encode_reaction_webp(plan: &PreparedReaction) -> Result<Vec<u8>, ReactionError> {
    let canvas = &plan.input().canvas;
    let dimensions = (canvas.width, canvas.height);
    let mut encoder = Encoder::new_with_options(
        dimensions,
        EncoderOptions {
            anim_params: AnimParams { loop_count: 0 },
            color_mode: ColorMode::Rgba,
            encoding_config: Some(EncodingConfig {
                encoding_type: EncodingType::Lossless,
                ..EncodingConfig::default()
            }),
            ..EncoderOptions::default()
        },
    )
    .map_err(encode_error)?;
    for timestamp in animation_timestamps(plan) {
        let frame = sample_reaction(plan, timestamp)?;
        let rgba = render_reaction_rgba(&frame)?;
        encoder
            .add_frame(&rgba, i32::try_from(timestamp).map_err(encode_error)?)
            .map_err(encode_error)?;
    }
    let duration = plan.duration_ms();
    let webp = encoder
        .finalize(i32::try_from(duration).map_err(encode_error)?)
        .map_err(encode_error)?;
    retain_animation(&webp, dimensions, duration)
}

fn pixel_size(frame: &ReactionFrame) -> Result<PngPixelSizeV1, ReactionError> {
    let width = NonZeroU32::new(frame.canvas.width)
        .ok_or_else(|| render_error("canvas width must be positive"))?;
    let height = NonZeroU32::new(frame.canvas.height)
        .ok_or_else(|| render_error("canvas height must be positive"))?;
    Ok(PngPixelSizeV1::new(width, height))
}

pub(super) fn render_plan(frame: &ReactionFrame) -> Result<DocumentRenderPlanV1, ReactionError> {
    validate_render_frame(frame)
        .and_then(|()| scene_from_frame(frame))
        .and_then(|scene| render_reaction_scene(&scene).map_err(render_error))
        .map_err(|error| {
            let detail = match error {
                ReactionError::Render(detail) | ReactionError::Invalid(detail) => detail,
                error => error.to_string(),
            };
            render_error(format!("frame at {} ms: {detail}", frame.at_ms))
        })
}

pub(super) fn scene_from_frame(frame: &ReactionFrame) -> Result<ReactionScene, ReactionError> {
    let atoms = frame
        .atoms
        .iter()
        .map(scene_atom)
        .collect::<Result<_, _>>()?;
    let transitions = transition_map(&frame.transitions)?;
    let bonds = frame
        .bonds
        .iter()
        .map(|bond| {
            let key = bond_key(&bond.bond);
            Ok(ReactionSceneBond {
                first: bond.bond.a.0.clone(),
                second: bond.bond.b.0.clone(),
                order: bond.order,
                transition: transitions
                    .get(&key)
                    .copied()
                    .map(reaction_transition)
                    .transpose()?,
            })
        })
        .collect::<Result<Vec<ReactionSceneBond>, ReactionError>>()?;
    if transitions.len()
        != bonds
            .iter()
            .filter(|bond| bond.transition.is_some())
            .count()
    {
        return Err(render_error(
            "a transient bond must be present in its sampled chemical frame",
        ));
    }
    let highlights = frame
        .highlights
        .iter()
        .map(|highlight| match highlight {
            Highlight::Atom { atom, color } => Ok(ReactionSceneHighlight::Atom {
                atom_id: atom.0.clone(),
                color: scene_color(color, "atom highlight color")?,
            }),
            Highlight::Bond { bond, color } => Ok(ReactionSceneHighlight::Bond {
                first: bond.a.0.clone(),
                second: bond.b.0.clone(),
                color: scene_color(color, "bond highlight color")?,
            }),
        })
        .collect::<Result<_, ReactionError>>()?;
    let arrow_color = Rgb24::new(ELECTRON_ARROW_COLOR).map_err(render_error)?;
    let arrows = resolve_frame_arrows(frame)?
        .into_iter()
        .map(|geometry| {
            Ok(ReactionSceneArrow {
                start: render_point(geometry.start)?,
                control: render_point(geometry.control)?,
                end: render_point(geometry.end)?,
                color: arrow_color.clone(),
            })
        })
        .collect::<Result<_, ReactionError>>()?;
    Ok(ReactionScene {
        width: frame.canvas.width,
        height: frame.canvas.height,
        background: scene_color(&frame.canvas.background, "canvas background")?,
        atoms,
        bonds,
        highlights,
        arrows,
    })
}

fn transition_map(
    transitions: &[BondTransition],
) -> Result<BTreeMap<(String, String), &BondTransition>, ReactionError> {
    let mut result = BTreeMap::new();
    for transition in transitions {
        let key = bond_key(&transition.bond);
        if result.insert(key, transition).is_some() {
            return Err(render_error("frame repeats a transient bond"));
        }
    }
    Ok(result)
}

fn bond_key(bond: &super::BondRef) -> (String, String) {
    if bond.a <= bond.b {
        (bond.a.0.clone(), bond.b.0.clone())
    } else {
        (bond.b.0.clone(), bond.a.0.clone())
    }
}

fn reaction_transition(
    transition: &BondTransition,
) -> Result<ReactionBondTransition, ReactionError> {
    if transition.from_order > 3
        || transition.to_order > 3
        || (transition.from_order == 0 && transition.to_order == 0)
        || transition.from_order == transition.to_order
        || !transition.progress.is_finite()
        || !(0.0..=1.0).contains(&transition.progress)
    {
        return Err(render_error(format!(
            "transient bond {} has invalid order or progress",
            transition.bond.a
        )));
    }
    Ok(ReactionBondTransition {
        from_order: transition.from_order,
        to_order: transition.to_order,
        progress: transition.progress,
    })
}

fn scene_atom(atom: &FrameAtom) -> Result<ReactionSceneAtom, ReactionError> {
    let explicit_hydrogens = u8::try_from(atom.explicit_hydrogens.unwrap_or_default())
        .map_err(|_| render_error(format!("atom {} has too many attached hydrogens", atom.id)))?;
    let formal_charge = i8::try_from(atom.charge)
        .map_err(|_| render_error(format!("atom {} charge is outside renderer range", atom.id)))?;
    let isotope_mass_number = atom.isotope.map(u16::try_from).transpose().map_err(|_| {
        render_error(format!(
            "atom {} isotope is outside renderer range",
            atom.id
        ))
    })?;
    Ok(ReactionSceneAtom {
        id: atom.id.0.clone(),
        element: atom.element.clone(),
        explicit_hydrogens,
        formal_charge,
        isotope_mass_number,
        position: render_point(atom.position)?,
        marks: atom
            .marks
            .iter()
            .map(render_mark)
            .collect::<Result<_, _>>()?,
        hydrogen_side: atom.hydrogen_side.map(|side| match side {
            HydrogenSide::Left => ReactionHydrogenSide::Left,
            HydrogenSide::Right => ReactionHydrogenSide::Right,
            HydrogenSide::Above => ReactionHydrogenSide::Above,
            HydrogenSide::Below => ReactionHydrogenSide::Below,
        }),
    })
}

fn render_mark(mark: &FrameMark) -> Result<AtomMarkRenderFacts, ReactionError> {
    let kind = if mark.dotted {
        AtomMarkRenderKind::DottedElectronpair
    } else {
        AtomMarkRenderKind::Electronpair
    };
    AtomMarkRenderFacts::new(
        kind,
        render_point(mark.offset)?,
        mark.offset.y.atan2(mark.offset.x).to_degrees(),
        PositiveFinite::new(mark.size).map_err(render_error)?,
        false,
        PositiveFinite::new(mark.stroke_width).map_err(render_error)?,
        RenderPaintV3::document_foreground(),
    )
    .map_err(render_error)
}

fn render_point(point: Point) -> Result<RenderPoint, ReactionError> {
    RenderPoint::new(point.x, point.y).map_err(render_error)
}

fn scene_color(color: &str, label: &str) -> Result<Rgb24, ReactionError> {
    let canonical = admitted_color(color, label)?;
    Rgb24::new(&canonical.as_str()[1..]).map_err(render_error)
}

fn render_error(error: impl Display) -> ReactionError {
    ReactionError::Render(error.to_string())
}

fn encode_error(error: impl Display) -> ReactionError {
    ReactionError::Encode(error.to_string())
}

fn retain_animation(
    encoded: &[u8],
    (width, height): (u32, u32),
    duration: u32,
) -> Result<Vec<u8>, ReactionError> {
    // libwebp can collapse a static sequence into a simple lossless image.
    // Keep its VP8L chunk and restore the timed container (RFC 9649 section 2.7).
    const ANIMATION_FLAG: u8 = 0x02;
    const REPLACE_CANVAS_FLAG: u8 = 0x02;
    const SINGLE_FRAME_HEADER_BYTES: usize = 68; // RIFF, VP8X, ANIM, and ANMF header.
    let first_chunk = encoded.get(12..16);
    if first_chunk == Some(b"VP8X")
        && encoded
            .get(20)
            .is_some_and(|flags| flags & ANIMATION_FLAG != 0)
    {
        check_webp_size(encoded.len())?;
        return Ok(encoded.to_vec());
    }
    if first_chunk != Some(b"VP8L") {
        return Err(encode_error("encoder returned an unexpected WebP layout"));
    }

    let lossless_chunk = &encoded[12..];
    let output_bytes = SINGLE_FRAME_HEADER_BYTES + lossless_chunk.len();
    check_webp_size(output_bytes)?;
    let width_minus_one = (width - 1).to_le_bytes();
    let height_minus_one = (height - 1).to_le_bytes();
    let mut animation = Vec::with_capacity(output_bytes);
    write_chunk_header(
        &mut animation,
        b"RIFF",
        u32::try_from(output_bytes - 8).map_err(encode_error)?,
    );
    animation.extend_from_slice(b"WEBP");
    write_chunk_header(&mut animation, b"VP8X", 10);
    animation.extend_from_slice(&[ANIMATION_FLAG, 0, 0, 0]);
    animation.extend_from_slice(&width_minus_one[..3]);
    animation.extend_from_slice(&height_minus_one[..3]);
    write_chunk_header(&mut animation, b"ANIM", 6);
    animation.extend_from_slice(&[255; 4]); // Opaque white BGRA before the frame paints.
    animation.extend_from_slice(&0_u16.to_le_bytes()); // Loop indefinitely.
    write_chunk_header(
        &mut animation,
        b"ANMF",
        u32::try_from(16 + lossless_chunk.len()).map_err(encode_error)?,
    );
    animation.extend_from_slice(&[0; 6]); // Full-frame origin.
    animation.extend_from_slice(&width_minus_one[..3]);
    animation.extend_from_slice(&height_minus_one[..3]);
    animation.extend_from_slice(&duration.to_le_bytes()[..3]);
    animation.push(REPLACE_CANVAS_FLAG);
    animation.extend_from_slice(lossless_chunk);
    Ok(animation)
}

fn write_chunk_header(bytes: &mut Vec<u8>, chunk: &[u8; 4], payload_size: u32) {
    bytes.extend_from_slice(chunk);
    bytes.extend_from_slice(&payload_size.to_le_bytes());
}

fn check_webp_size(bytes: usize) -> Result<(), ReactionError> {
    if bytes > MAX_WEBP_BYTES {
        return Err(encode_error(format!(
            "WebP output requires {bytes} bytes but the limit is {MAX_WEBP_BYTES}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::reaction::{
        AtomId, Motion, REACTION_SCHEMA_V2, ReactionCanvas, ReactionDocument, ReactionSources,
        ReactionStep, ReactionTiming, StructureSource, prepare_reaction,
    };
    use webp_animation::Decoder;

    fn reaction(steps: Vec<ReactionStep>) -> PreparedReaction {
        let document = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07">
                <molecule id="m1">
                    <atom id="o1" name="O" explicit_hydrogens="2">
                        <point x="60" y="48"/>
                    </atom>
                </molecule>
            </cdml>"#
            .to_owned();
        let sources = BTreeMap::from([("water.cdml".to_owned(), document)]);
        prepare_reaction(
            ReactionDocument {
                schema: REACTION_SCHEMA_V2.to_owned(),
                initial: StructureSource::Cdml {
                    cdml_file: "water.cdml".to_owned(),
                },
                canvas: ReactionCanvas {
                    width: 192,
                    height: 96,
                    background: "#ccddff".to_owned(),
                },
                timing: ReactionTiming {
                    fps: 25,
                    end_hold_ms: 135,
                },
                steps,
                highlights: Vec::new(),
            },
            &ReactionSources::new(&sources),
        )
        .expect("valid water movement")
    }

    fn move_atom(x: f64, duration_ms: u32) -> ReactionStep {
        ReactionStep {
            duration_ms,
            motions: vec![Motion::MoveAtom {
                atom: AtomId("m1/o1".to_owned()),
                to: Point { x, y: 48.0 },
                control: None,
            }],
            ..ReactionStep::default()
        }
    }

    #[test]
    fn frame_formats_preserve_the_fixed_canvas() {
        let plan = reaction(Vec::new());
        let frame = sample_reaction(&plan, 0).expect("initial pose");
        let rgba = render_reaction_rgba(&frame).expect("RGBA render");
        assert_eq!(rgba.len(), 192 * 96 * 4);
        let (pixels, _) = rgba.as_chunks::<4>();
        assert_eq!(pixels[0], [0xcc, 0xdd, 0xff, 0xff]);
        assert!(pixels.iter().any(|pixel| pixel != &pixels[0]));
        assert!(pixels.iter().all(|pixel| pixel[3] == 0xff));

        let png = render_reaction_png(&frame).expect("PNG render");
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&png[16..20], &192_u32.to_be_bytes());
        assert_eq!(&png[20..24], &96_u32.to_be_bytes());

        let svg = String::from_utf8(render_reaction_svg(&frame).expect("SVG render"))
            .expect("SVG is UTF-8");
        assert!(svg.contains(r#"viewBox="0 0 192 96""#));
        assert!(svg.contains("#ccddff"));
    }

    #[test]
    fn frame_formats_reject_ink_beyond_the_fixed_canvas() {
        let plan = reaction(Vec::new());
        let mut frame = sample_reaction(&plan, 50).expect("held pose");
        frame.atoms[0].position.x = 0.0;
        for result in [
            render_reaction_svg(&frame),
            render_reaction_rgba(&frame),
            render_reaction_png(&frame),
        ] {
            assert!(matches!(
                result,
                Err(ReactionError::Render(detail)) if
                    detail.contains("frame at 50 ms") && detail.contains("fixed 192x96 canvas")
            ));
        }
    }

    #[test]
    fn malformed_owned_frame_reports_its_timestamp_before_native_rendering() {
        let plan = reaction(Vec::new());
        let mut frame = sample_reaction(&plan, 50).expect("held pose");
        frame.atoms[0].position.x = f64::NAN;
        assert!(matches!(
            render_reaction_rgba(&frame),
            Err(ReactionError::Render(detail)) if detail.contains("frame at 50 ms")
        ));
    }

    #[test]
    fn webp_preserves_exact_step_boundaries_lossless_pixels_and_final_hold() {
        let plan = reaction(vec![move_atom(95.0, 65), move_atom(125.0, 35)]);
        let webp = encode_reaction_webp(&plan).expect("animated WebP");
        let decoder = Decoder::new(&webp).expect("valid WebP image");
        assert_eq!(decoder.dimensions(), (192, 96));
        let starts = [0, 40, 65, 80, 100];
        let ends = [40, 65, 80, 100, 235];
        let frames = decoder.into_iter().collect::<Vec<_>>();
        assert_eq!(frames.len(), starts.len());
        for ((frame, start), end) in frames.iter().zip(starts).zip(ends) {
            assert_eq!(frame.timestamp(), end);
            let sample = sample_reaction(&plan, start).expect("scheduled frame");
            let expected = render_reaction_rgba(&sample).expect("RGBA render");
            assert_eq!(frame.data(), expected);
        }
    }

    #[test]
    fn static_webp_keeps_an_explicit_loop_and_hold() {
        let plan = reaction(Vec::new());
        let webp = encode_reaction_webp(&plan).expect("animated WebP");
        assert_eq!(&webp[30..34], b"ANIM");
        assert_eq!(&webp[42..44], &[0, 0]); // Infinite loop count.
        let frames = Decoder::new(&webp)
            .expect("valid one-frame animation")
            .into_iter()
            .collect::<Vec<_>>();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].timestamp(), 135);
        let frame = sample_reaction(&plan, 0).expect("initial pose");
        assert_eq!(
            frames[0].data(),
            render_reaction_rgba(&frame).expect("RGBA render")
        );
    }

    #[test]
    fn transition_bridge_rejects_invalid_visual_states() {
        let bond = super::super::BondRef {
            a: AtomId("m/a".to_owned()),
            b: AtomId("m/b".to_owned()),
        };
        let valid = BondTransition {
            bond: bond.clone(),
            from_order: 1,
            to_order: 0,
            progress: 0.5,
        };
        assert_eq!(
            reaction_transition(&valid)
                .expect("valid split transition")
                .progress,
            0.5
        );
        for invalid in [
            BondTransition {
                bond: bond.clone(),
                from_order: 0,
                to_order: 0,
                progress: 0.5,
            },
            BondTransition {
                bond: bond.clone(),
                from_order: 1,
                to_order: 1,
                progress: 0.5,
            },
            BondTransition {
                bond,
                from_order: 1,
                to_order: 0,
                progress: f64::NAN,
            },
        ] {
            assert!(reaction_transition(&invalid).is_err());
        }
    }
}
