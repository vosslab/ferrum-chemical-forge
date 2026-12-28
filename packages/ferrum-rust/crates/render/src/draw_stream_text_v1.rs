//! Text-run outline construction for the private draw stream.

use ttf_parser::{Face, GlyphId, OutlineBuilder};

use super::vector::{add_points, checked_product, point};
use super::{
    DrawMetadataV1, DrawPathCommandV1, DrawPathV1, DrawSinkV1, DrawStreamErrorV1, DrawStyleV1,
};
use crate::verified_molecule_label_glyph_metrics::is_verified_outlineless_whitespace_glyph;
use crate::{
    FontFace, GlyphPlacement, PresentationGlyphRun, PresentationTextOp, RenderError, RenderPaintV3,
    RenderPoint, TextOp, TextRun, VerifiedMoleculeLabelGlyphMetrics,
};

/// Resolve the bold face for operations that use it instead of the regular face.
pub(crate) fn entity_label_outline_face(
    font: &FontFace,
) -> Result<Option<Face<'static>>, RenderError> {
    if font.is_entity_label() {
        Ok(Some(
            VerifiedMoleculeLabelGlyphMetrics::entity_metrics()?.face()?,
        ))
    } else {
        Ok(None)
    }
}

pub(crate) fn lower_text<S: DrawSinkV1>(
    text: &TextOp,
    face: &Face<'_>,
    sink: &mut S,
) -> Result<(), DrawStreamErrorV1<S::Error>> {
    let bold = entity_label_outline_face(text.face())
        .map_err(|error| DrawStreamErrorV1::Font(error.to_string()))?;
    lower_text_runs(
        text.z(),
        text.paint(),
        text.size().get(),
        text.origin(),
        text.runs(),
        bold.as_ref().unwrap_or(face),
        sink,
    )
}

pub(super) fn lower_presentation_text<S: DrawSinkV1>(
    text: &PresentationTextOp,
    face: &Face<'_>,
    sink: &mut S,
) -> Result<(), DrawStreamErrorV1<S::Error>> {
    let bold = entity_label_outline_face(text.face())
        .map_err(|error| DrawStreamErrorV1::Font(error.to_string()))?;
    lower_presentation_text_runs(
        text.z(),
        text.paint(),
        text.size().get(),
        point(0.0, 0.0)?,
        text.runs(),
        bold.as_ref().unwrap_or(face),
        sink,
    )
}

trait TextRunV1 {
    fn origin(&self) -> RenderPoint;
    fn scale(&self) -> f64;
    fn glyphs(&self) -> &[GlyphPlacement];
}

impl TextRunV1 for TextRun {
    fn origin(&self) -> RenderPoint {
        self.origin()
    }
    fn scale(&self) -> f64 {
        self.scale().get()
    }
    fn glyphs(&self) -> &[GlyphPlacement] {
        self.glyphs()
    }
}

fn lower_text_runs<S: DrawSinkV1, R: TextRunV1>(
    z: i32,
    paint: &RenderPaintV3,
    size: f64,
    operation_origin: RenderPoint,
    runs: &[R],
    face: &Face<'_>,
    sink: &mut S,
) -> Result<(), DrawStreamErrorV1<S::Error>> {
    let units_per_em = f64::from(face.units_per_em());
    if !units_per_em.is_finite() || units_per_em <= 0.0 {
        return Err(DrawStreamErrorV1::Font(
            "Atkinson Hyperlegible Next units-per-em is invalid".to_owned(),
        ));
    }
    sink.begin_text_operation(z, paint)
        .map_err(DrawStreamErrorV1::Sink)?;
    for run in runs {
        let run_origin = add_points(operation_origin, run.origin())?;
        let multiplier = checked_product(size, run.scale())? / units_per_em;
        if !multiplier.is_finite() || multiplier <= 0.0 {
            return Err(DrawStreamErrorV1::NonFiniteGeometry);
        }
        for glyph in run.glyphs() {
            let origin = add_points(run_origin, glyph.origin())?;
            let mut builder = OutlinePathBuilder::new(origin, multiplier);
            let outlined = face.outline_glyph(
                GlyphId(u16::try_from(glyph.glyph_index()).map_err(|_| {
                    DrawStreamErrorV1::MissingGlyphOutline {
                        glyph_index: glyph.glyph_index(),
                    }
                })?),
                &mut builder,
            );
            if let Some(error) = builder.error.take() {
                return Err(error);
            }
            if outlined.is_none() || !builder.segments {
                return Err(DrawStreamErrorV1::MissingGlyphOutline {
                    glyph_index: glyph.glyph_index(),
                });
            }
            let path = DrawPathV1 {
                commands: builder.commands,
            };
            sink.draw_path(
                &path,
                DrawStyleV1 {
                    fill: Some(paint),
                    stroke: None,
                    fill_rule: None,
                },
                DrawMetadataV1::MoleculeText { z },
            )
            .map_err(DrawStreamErrorV1::Sink)?;
        }
    }
    sink.end_text_operation().map_err(DrawStreamErrorV1::Sink)
}

/// Lower only the structural element run from one atom label through the same
/// verified Atkinson Hyperlegible Next outline path used by ordinary molecule replay.
///
/// This test-only diagnostic helper deliberately receives the typed atom
/// label, rather than reproducing its run selection from bounds or text.
#[cfg(any(test, feature = "glyph_bond_raster_test_support"))]
pub(crate) fn lower_atom_label_core_run_to_sink_v1<S: DrawSinkV1>(
    label: &crate::AtomLabelRenderV1,
    face: &Face<'_>,
    sink: &mut S,
) -> Result<(), DrawStreamErrorV1<S::Error>> {
    let index = usize::try_from(label.core_element_run_index())
        .map_err(|_| DrawStreamErrorV1::NonFiniteGeometry)?;
    let run = label
        .text()
        .runs()
        .get(index)
        .ok_or(DrawStreamErrorV1::NonFiniteGeometry)?;
    lower_text_runs(
        label.text().z(),
        label.text().paint(),
        label.text().size().get(),
        label.text().origin(),
        std::slice::from_ref(run),
        face,
        sink,
    )
}

fn lower_presentation_text_runs<S: DrawSinkV1>(
    z: i32,
    paint: &RenderPaintV3,
    size: f64,
    operation_origin: RenderPoint,
    runs: &[PresentationGlyphRun],
    face: &Face<'_>,
    sink: &mut S,
) -> Result<(), DrawStreamErrorV1<S::Error>> {
    let units_per_em = f64::from(face.units_per_em());
    if !units_per_em.is_finite() || units_per_em <= 0.0 {
        return Err(DrawStreamErrorV1::Font(
            "Atkinson Hyperlegible Next units-per-em is invalid".to_owned(),
        ));
    }
    sink.begin_text_operation(z, paint)
        .map_err(DrawStreamErrorV1::Sink)?;
    for run in runs {
        let run_origin = add_points(operation_origin, run.origin())?;
        let multiplier = checked_product(size, run.scale().get())? / units_per_em;
        if !multiplier.is_finite() || multiplier <= 0.0 {
            return Err(DrawStreamErrorV1::NonFiniteGeometry);
        }
        for (scalar, glyph) in run.text().chars().zip(run.glyphs()) {
            let origin = add_points(run_origin, glyph.origin())?;
            let mut builder = OutlinePathBuilder::new(origin, multiplier);
            let glyph_id = u16::try_from(glyph.glyph_index()).map_err(|_| {
                DrawStreamErrorV1::MissingGlyphOutline {
                    glyph_index: glyph.glyph_index(),
                }
            })?;
            let outlined = face.outline_glyph(GlyphId(glyph_id), &mut builder);
            if let Some(error) = builder.error.take() {
                return Err(error);
            }
            if outlined.is_none() || !builder.segments {
                if is_verified_outlineless_whitespace_glyph(face, scalar, glyph.glyph_index()) {
                    continue;
                }
                return Err(DrawStreamErrorV1::MissingGlyphOutline {
                    glyph_index: glyph.glyph_index(),
                });
            }
            let path = DrawPathV1 {
                commands: builder.commands,
            };
            sink.draw_path(
                &path,
                DrawStyleV1 {
                    fill: Some(paint),
                    stroke: None,
                    fill_rule: None,
                },
                DrawMetadataV1::MoleculeText { z },
            )
            .map_err(DrawStreamErrorV1::Sink)?;
        }
    }
    sink.end_text_operation().map_err(DrawStreamErrorV1::Sink)
}

pub(crate) fn scoped_translate<S: DrawSinkV1, F>(
    anchor: RenderPoint,
    sink: &mut S,
    lower: F,
) -> Result<(), DrawStreamErrorV1<S::Error>>
where
    F: FnOnce(&mut S) -> Result<(), DrawStreamErrorV1<S::Error>>,
{
    sink.save().map_err(DrawStreamErrorV1::Sink)?;
    let result = sink
        .concat_translate(anchor)
        .map_err(DrawStreamErrorV1::Sink)
        .and_then(|()| lower(sink));
    let restore = sink.restore().map_err(DrawStreamErrorV1::Sink);
    match (result, restore) {
        (Err(operation), _) => Err(operation),
        (Ok(()), Err(restore)) => Err(restore),
        (Ok(()), Ok(())) => Ok(()),
    }
}

struct OutlinePathBuilder<E> {
    commands: Vec<DrawPathCommandV1>,
    origin: RenderPoint,
    multiplier: f64,
    segments: bool,
    error: Option<DrawStreamErrorV1<E>>,
}

impl<E> OutlinePathBuilder<E> {
    fn new(origin: RenderPoint, multiplier: f64) -> Self {
        Self {
            commands: Vec::new(),
            origin,
            multiplier,
            segments: false,
            error: None,
        }
    }

    fn point(&mut self, x: f32, y: f32) -> Option<RenderPoint> {
        if self.error.is_some() {
            return None;
        }
        match point(
            self.origin.x() + f64::from(x) * self.multiplier,
            self.origin.y() - f64::from(y) * self.multiplier,
        ) {
            Ok(point) => Some(point),
            Err(error) => {
                self.error = Some(error);
                None
            }
        }
    }
}

impl<E> OutlineBuilder for OutlinePathBuilder<E> {
    fn move_to(&mut self, x: f32, y: f32) {
        if let Some(point) = self.point(x, y) {
            self.commands.push(DrawPathCommandV1::MoveTo(point));
        }
    }
    fn line_to(&mut self, x: f32, y: f32) {
        if let Some(point) = self.point(x, y) {
            self.commands.push(DrawPathCommandV1::LineTo(point));
            self.segments = true;
        }
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let control = self.point(x1, y1);
        let end = self.point(x, y);
        if let (Some(control), Some(end)) = (control, end) {
            self.commands
                .push(DrawPathCommandV1::QuadraticTo { control, end });
            self.segments = true;
        }
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let control_1 = self.point(x1, y1);
        let control_2 = self.point(x2, y2);
        let end = self.point(x, y);
        if let (Some(control_1), Some(control_2), Some(end)) = (control_1, control_2, end) {
            self.commands.push(DrawPathCommandV1::CubicTo {
                control_1,
                control_2,
                end,
            });
            self.segments = true;
        }
    }
    fn close(&mut self) {
        self.commands.push(DrawPathCommandV1::Close);
    }
}
