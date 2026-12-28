use super::molecule_label_admission_error;
use super::verified_molecule_label_metrics::script_baseline_y;
use super::{FontBaselineMetrics, VerifiedMoleculeLabelGlyphMetrics};

use ferrum_render_contract::validate_molecule_label_text_segments;

use crate::glyph_metrics::GlyphBounds;
use crate::{
    FontFace, GlyphPlacement, PositiveFinite, PresentationGlyphRun, PresentationTextLayout,
    PresentationTextOp, PresentationTextSourceRun, RenderError, RenderPaintV3, RenderPoint,
    TextScript,
};

impl VerifiedMoleculeLabelGlyphMetrics {
    /// Lay out free-form direct-root Text with explicit newlines and script roles.
    ///
    /// This remains an unshaped scalar-to-glyph contract. Space glyphs may have no
    /// ink outline but retain their verified advance. Every other scalar must have
    /// both an Atkinson Hyperlegible Next glyph and finite outline. The authored
    /// anchor is the logical top-left of the first line, matching the direct-root
    /// Text coordinate model.
    pub fn layout_presentation_text(
        &self,
        source_runs: &[PresentationTextSourceRun],
        size: PositiveFinite,
        paint: RenderPaintV3,
    ) -> Result<PresentationTextLayout, RenderError> {
        validate_molecule_label_text_segments(
            source_runs.iter().map(PresentationTextSourceRun::text),
        )
        .map_err(molecule_label_admission_error)?;
        if source_runs.is_empty()
            || !source_runs
                .iter()
                .flat_map(|run| run.text().chars())
                .any(|character| !character.is_whitespace())
        {
            return Err(RenderError::InvalidRequest(
                "presentation Text must contain a visible character".to_owned(),
            ));
        }
        let baseline = self.baseline_metrics(size)?;
        let context = PresentationLayoutContext {
            size,
            baseline,
            baseline_scale: PositiveFinite::new(1.0)?,
            script_scale: PositiveFinite::new(0.65)?,
        };
        let mut line = 0_u64;
        let mut layout = PresentationLayoutAccumulator::default();
        for source in source_runs {
            let mut segment = String::new();
            for character in source.text().chars() {
                if character == '\n' {
                    self.append_presentation_segment(
                        &mut layout,
                        line,
                        &segment,
                        source.script(),
                        context,
                    )?;
                    segment.clear();
                    layout.finish_line();
                    line = line.checked_add(1).ok_or_else(|| {
                        RenderError::InvalidRequest(
                            "presentation Text has too many logical lines".to_owned(),
                        )
                    })?;
                } else {
                    segment.push(character);
                }
            }
            self.append_presentation_segment(
                &mut layout,
                line,
                &segment,
                source.script(),
                context,
            )?;
        }
        layout.complete_last_line();
        let line_count = line.checked_add(1).ok_or_else(|| {
            RenderError::InvalidRequest("presentation Text line count overflowed".to_owned())
        })?;
        let logical_bottom = line_count as f64 * baseline.height();
        let bounds = GlyphBounds::new(
            layout.min_ink_x.min(0.0),
            layout.min_ink_y.min(0.0),
            layout.max_ink_x.max(layout.max_line_x),
            layout.max_ink_y.max(logical_bottom),
        )?;
        let face = if self.entity {
            FontFace::entity_label()
        } else {
            FontFace::molecule_label()
        };
        Ok(PresentationTextLayout::new(
            PresentationTextOp::new(layout.runs, face, size, paint, 20)?,
            bounds,
        ))
    }
    fn append_presentation_segment(
        &self,
        layout: &mut PresentationLayoutAccumulator,
        line: u64,
        text: &str,
        script: TextScript,
        context: PresentationLayoutContext,
    ) -> Result<(), RenderError> {
        if text.is_empty() {
            return Ok(());
        }
        let scale = if script == TextScript::Baseline {
            context.baseline_scale
        } else {
            context.script_scale
        };
        let segment = self.layout_presentation_run(text, context.size, scale)?;
        let line_y = line as f64 * context.baseline.height();
        let baseline_y = line_y + context.baseline.ascent();
        let y = script_baseline_y(script, baseline_y, context.baseline);
        if let Some((left, top, right, bottom)) = segment.ink_bounds {
            layout.min_ink_x = layout.min_ink_x.min(layout.cursor_x + left);
            layout.min_ink_y = layout.min_ink_y.min(y + top);
            layout.max_ink_x = layout.max_ink_x.max(layout.cursor_x + right);
            layout.max_ink_y = layout.max_ink_y.max(y + bottom);
        }
        layout.runs.push(PresentationGlyphRun::new(
            text.to_owned(),
            script,
            RenderPoint::new(layout.cursor_x, y)?,
            segment.glyphs,
            scale,
        )?);
        layout.cursor_x += segment.advance;
        if !layout.cursor_x.is_finite() {
            return Err(RenderError::InvalidRequest(
                "presentation Text advance must remain finite".to_owned(),
            ));
        }
        Ok(())
    }

    fn layout_presentation_run(
        &self,
        text: &str,
        size: PositiveFinite,
        scale: PositiveFinite,
    ) -> Result<PresentationRunLayout, RenderError> {
        if text.is_empty() || text.chars().any(char::is_control) {
            return Err(RenderError::InvalidRequest(
                "presentation Atkinson Hyperlegible Next segment must be nonempty and single-line"
                    .to_owned(),
            ));
        }
        let face = self.face()?;
        let mut cursor = 0.0_f64;
        let mut ink_bounds: Option<(f64, f64, f64, f64)> = None;
        let mut glyphs = Vec::with_capacity(text.chars().count());
        for scalar in text.chars() {
            let glyph_id = face
                .glyph_index(scalar)
                .filter(|id| id.0 != 0)
                .ok_or_else(|| {
                    RenderError::InvalidRequest(
                        "presentation Text contains an unsupported molecule-label glyph".to_owned(),
                    )
                })?;
            if let Some(bounds) = face.glyph_bounding_box(glyph_id) {
                let left = cursor + self.design_to_scene(i64::from(bounds.x_min), size, scale)?;
                let top = -self.design_to_scene(i64::from(bounds.y_max), size, scale)?;
                let right = cursor + self.design_to_scene(i64::from(bounds.x_max), size, scale)?;
                let bottom = -self.design_to_scene(i64::from(bounds.y_min), size, scale)?;
                ink_bounds = Some(match ink_bounds {
                    Some((min_x, min_y, max_x, max_y)) => (
                        min_x.min(left),
                        min_y.min(top),
                        max_x.max(right),
                        max_y.max(bottom),
                    ),
                    None => (left, top, right, bottom),
                });
            } else if !scalar.is_whitespace() {
                return Err(RenderError::InvalidRequest(
                    "presentation Text contains a visible glyph without an outline".to_owned(),
                ));
            }
            let advance = face.glyph_hor_advance(glyph_id).ok_or_else(|| {
                RenderError::InvalidRequest(
                    "presentation Text glyph has no horizontal advance".to_owned(),
                )
            })?;
            glyphs.push(GlyphPlacement::new(
                u32::from(glyph_id.0),
                RenderPoint::new(cursor, 0.0)?,
            )?);
            cursor += self.design_to_scene(i64::from(advance), size, scale)?;
        }
        if !cursor.is_finite() || cursor <= 0.0 {
            return Err(RenderError::InvalidRequest(
                "presentation Text segment must have a positive finite advance".to_owned(),
            ));
        }
        Ok(PresentationRunLayout {
            glyphs,
            advance: cursor,
            ink_bounds,
        })
    }
}

#[derive(Clone, Copy)]
struct PresentationLayoutContext {
    size: PositiveFinite,
    baseline: FontBaselineMetrics,
    baseline_scale: PositiveFinite,
    script_scale: PositiveFinite,
}

#[derive(Default)]
struct PresentationLayoutAccumulator {
    runs: Vec<PresentationGlyphRun>,
    cursor_x: f64,
    max_line_x: f64,
    min_ink_x: f64,
    min_ink_y: f64,
    max_ink_x: f64,
    max_ink_y: f64,
}

impl PresentationLayoutAccumulator {
    fn finish_line(&mut self) {
        self.complete_last_line();
        self.cursor_x = 0.0;
    }

    fn complete_last_line(&mut self) {
        self.max_line_x = self.max_line_x.max(self.cursor_x);
    }
}

struct PresentationRunLayout {
    glyphs: Vec<GlyphPlacement>,
    advance: f64,
    ink_bounds: Option<(f64, f64, f64, f64)>,
}
