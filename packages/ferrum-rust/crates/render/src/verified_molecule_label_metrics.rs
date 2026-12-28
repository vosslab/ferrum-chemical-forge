use super::{FontBaselineMetrics, GlyphRunMetrics, VerifiedMoleculeLabelGlyphMetrics};

use ferrum_document_model::CompactGroupCatalogKeyV1;

use crate::glyph_metrics::GlyphBounds;
use crate::glyph_outline_support::molecule_label_glyph_outline_support;
use crate::{
    GlyphPlacement, PositiveFinite, RenderError, RenderPoint, TextOp, TextRun, TextScript,
};

impl VerifiedMoleculeLabelGlyphMetrics {
    /// Measure exact visible ink for an already-validated V4 text operation.
    pub(crate) fn text_ink_bounds(&self, text: &TextOp) -> Result<GlyphBounds, RenderError> {
        let mut bounds: Option<GlyphBounds> = None;
        for run in text.runs() {
            let run_bounds = self.run_ink_bounds(text, run)?;
            bounds = Some(match bounds {
                Some(existing) => GlyphBounds::new(
                    existing.min_x().min(run_bounds.min_x()),
                    existing.min_y().min(run_bounds.min_y()),
                    existing.max_x().max(run_bounds.max_x()),
                    existing.max_y().max(run_bounds.max_y()),
                )?,
                None => run_bounds,
            });
        }
        bounds.ok_or_else(|| {
            RenderError::InvalidRequest(
                "text operation has no visible Atkinson Hyperlegible Next ink".to_owned(),
            )
        })
    }
    /// Measure a label's exact canonical ink envelope.
    ///
    /// The structurally selected core run uses the same symmetric float
    /// normalization as its durable attachment rectangle. Other runs retain
    /// their exact Atkinson Hyperlegible Next outline bounds.
    pub(crate) fn atom_label_ink_bounds(
        &self,
        text: &TextOp,
        core_element_run_index: usize,
    ) -> Result<GlyphBounds, RenderError> {
        let full = self.text_ink_bounds(text)?;
        let core = self.centered_core_run_ink_bounds(text, core_element_run_index)?;
        GlyphBounds::new(
            full.min_x().min(core.min_x()),
            full.min_y().min(core.min_y()),
            full.max_x().max(core.max_x()),
            full.max_y().max(core.max_y()),
        )
    }
    /// Verify and canonicalize the source-issued structural atom-label run.
    ///
    /// Atom layout places this one run at the negated mathematical center of
    /// its Atkinson Hyperlegible Next outline. The exact origin equality proves that a tiny wire
    /// translation cannot be hidden by canonical symmetric bounds.
    pub(crate) fn centered_core_run_ink_bounds(
        &self,
        text: &TextOp,
        index: usize,
    ) -> Result<GlyphBounds, RenderError> {
        let run = text.runs().get(index).ok_or_else(|| {
            RenderError::InvalidRequest(
                "atom-label core run index is outside label text".to_owned(),
            )
        })?;
        let layout = self.layout_unshaped_run(run.text(), text.size(), run.scale())?;
        self.validate_run(
            run.text(),
            run.script(),
            text.size(),
            run.scale(),
            run.glyphs(),
        )?;
        let expected_x = -((layout.min_x + layout.max_x) / 2.0);
        let expected_y = -((layout.min_y + layout.max_y) / 2.0);
        let absolute_x = text.origin().x() + run.origin().x();
        let absolute_y = text.origin().y() + run.origin().y();
        if absolute_x != expected_x || absolute_y != expected_y {
            return Err(RenderError::InvalidRequest(
                "atom-label core run must use the exact Atkinson Hyperlegible Next-centered origin"
                    .to_owned(),
            ));
        }
        self.run_ink_bounds(text, run)?
            .canonical_centered_at_origin()
    }
    fn run_ink_bounds(&self, text: &TextOp, run: &TextRun) -> Result<GlyphBounds, RenderError> {
        self.run_ink_bounds_at(text.origin(), text.size(), run)
    }
    /// Measure one positioned run without constructing a complete text operation.
    pub(crate) fn run_ink_bounds_at(
        &self,
        text_origin: RenderPoint,
        size: PositiveFinite,
        run: &TextRun,
    ) -> Result<GlyphBounds, RenderError> {
        self.validate_run(run.text(), run.script(), size, run.scale(), run.glyphs())?;
        let layout = self.layout_unshaped_run(run.text(), size, run.scale())?;
        GlyphBounds::new(
            text_origin.x() + run.origin().x() + layout.min_x,
            text_origin.y() + run.origin().y() + layout.min_y,
            text_origin.x() + run.origin().x() + layout.max_x,
            text_origin.y() + run.origin().y() + layout.max_y,
        )
    }

    /// Measure one nonempty run with the closed no-hinting, no-shaping contract.
    pub fn measure_text_run(
        &self,
        text: &str,
        size: PositiveFinite,
        scale: PositiveFinite,
    ) -> Result<GlyphRunMetrics, RenderError> {
        let layout = self.layout_unshaped_run(text, size, scale)?;
        Ok(GlyphRunMetrics {
            x_bearing: layout.min_x,
            y_bearing: layout.min_y,
            width: layout.max_x - layout.min_x,
            height: layout.max_y - layout.min_y,
            x_advance: layout.advance,
            y_advance: 0.0,
        })
    }
    /// Measure baseline facts from unhinted Atkinson Hyperlegible Next design metrics.
    pub fn baseline_metrics(
        &self,
        size: PositiveFinite,
    ) -> Result<FontBaselineMetrics, RenderError> {
        let metrics = FontBaselineMetrics {
            ascent: self.design_to_scene(
                i64::from(self.face()?.ascender()),
                size,
                PositiveFinite::new(1.0)?,
            )?,
            descent: -self.design_to_scene(
                i64::from(self.face()?.descender()),
                size,
                PositiveFinite::new(1.0)?,
            )?,
            height: self.design_to_scene(
                i64::from(self.face()?.height()),
                size,
                PositiveFinite::new(1.0)?,
            )?,
        };
        if [metrics.ascent, metrics.descent, metrics.height]
            .into_iter()
            .all(f64::is_finite)
        {
            Ok(metrics)
        } else {
            Err(RenderError::InvalidRequest(
                "Atkinson Hyperlegible Next baseline metrics must be finite".to_owned(),
            ))
        }
    }

    /// Return closed Atkinson Hyperlegible Next scalar placements for a fully specified run.
    pub(crate) fn glyphs_for_run(
        &self,
        text: &str,
        size: PositiveFinite,
        scale: PositiveFinite,
    ) -> Result<Vec<GlyphPlacement>, RenderError> {
        Ok(self.layout_unshaped_run(text, size, scale)?.glyphs)
    }
    /// Verify inbound placements against the exact embedded Atkinson Hyperlegible Next resource.
    pub(crate) fn validate_run(
        &self,
        text: &str,
        script: TextScript,
        size: PositiveFinite,
        scale: PositiveFinite,
        glyphs: &[GlyphPlacement],
    ) -> Result<(), RenderError> {
        let admitted = if self.entity && script == TextScript::Baseline {
            crate::AtomLabelFacts::is_entity_label_segment(text)
        } else {
            is_admitted_text_run(text, script)
        };
        if !admitted {
            return Err(RenderError::InvalidRequest(
                "text run is outside the closed atom-label, compact-group, or plus grammar"
                    .to_owned(),
            ));
        }
        if glyphs != self.glyphs_for_run(text, size, scale)? {
            return Err(RenderError::InvalidRequest(
                "text run glyphs do not match verified molecule-label layout".to_owned(),
            ));
        }
        Ok(())
    }

    pub(super) fn layout_unshaped_run(
        &self,
        text: &str,
        size: PositiveFinite,
        scale: PositiveFinite,
    ) -> Result<UnshapedRun, RenderError> {
        if text.trim().is_empty() || text.chars().any(char::is_control) {
            return Err(RenderError::InvalidRequest(
                "molecule-label glyph run requires visible text without controls".to_owned(),
            ));
        }
        let mut cursor = 0.0;
        let mut glyphs = Vec::with_capacity(text.chars().count());
        let face = self.face()?;
        for scalar in text.chars() {
            let glyph_id = face
                .glyph_index(scalar)
                .filter(|id| id.0 != 0)
                .ok_or_else(|| {
                    RenderError::InvalidRequest(
                        "Atkinson Hyperlegible Next text contains an unsupported or missing glyph"
                            .to_owned(),
                    )
                })?;
            let advance = face.glyph_hor_advance(glyph_id).ok_or_else(|| {
                RenderError::InvalidRequest(
                    "Atkinson Hyperlegible Next text contains a glyph without a horizontal advance"
                        .to_owned(),
                )
            })?;
            let origin = RenderPoint::new(cursor, 0.0)?;
            let advance = self.design_to_scene(i64::from(advance), size, scale)?;
            if !advance.is_finite() {
                return Err(RenderError::InvalidRequest(
                    "Atkinson Hyperlegible Next glyph positions must be finite".to_owned(),
                ));
            }
            glyphs.push(GlyphPlacement::new(u32::from(glyph_id.0), origin)?);
            cursor += advance;
        }
        let outline_bounds = molecule_label_glyph_outline_support(
            &face,
            RenderPoint::new(0.0, 0.0)?,
            &glyphs,
            size,
            scale,
        )?
        .axis_aligned_bounds()?;
        let (min_x, min_y, max_x, max_y) = (
            outline_bounds.min_x(),
            outline_bounds.min_y(),
            outline_bounds.max_x(),
            outline_bounds.max_y(),
        );
        if !cursor.is_finite() || cursor <= 0.0 || min_x >= max_x || min_y >= max_y {
            return Err(RenderError::InvalidRequest(
                "Atkinson Hyperlegible Next glyph run has no finite positive unshaped extent"
                    .to_owned(),
            ));
        }
        Ok(UnshapedRun {
            glyphs,
            advance: cursor,
            min_x,
            min_y,
            max_x,
            max_y,
        })
    }
}

fn is_admitted_text_run(text: &str, script: TextScript) -> bool {
    match script {
        TextScript::Baseline => {
            if text == "+" || CompactGroupCatalogKeyV1::from_label(text).is_some() {
                return true;
            }
            let mut scalars = text.chars();
            let Some(first) = scalars.next() else {
                return false;
            };
            (first.is_ascii_uppercase()
                && scalars.clone().count() <= 2
                && scalars.all(|scalar| scalar.is_ascii_lowercase()))
                || text
                    .parse::<u64>()
                    .is_ok_and(|number| number > 0 && text == number.to_string())
        }
        TextScript::Subscript => text
            .parse::<u8>()
            .is_ok_and(|count| count >= 2 && text == count.to_string()),
        TextScript::Superscript => {
            if text
                .parse::<u16>()
                .is_ok_and(|mass| (1..=32_767).contains(&mass) && text == mass.to_string())
            {
                return true;
            }
            let Some(sign) = text.chars().last() else {
                return false;
            };
            // Older render plans used an ASCII hyphen for charge ink.
            if !matches!(sign, '+' | '-' | '\u{2212}') {
                return false;
            }
            let magnitude = &text[..text.len() - sign.len_utf8()];
            magnitude.is_empty()
                || magnitude
                    .parse::<u8>()
                    .is_ok_and(|count| (2..=128).contains(&count) && magnitude == count.to_string())
        }
    }
}

/// Place scripts in the renderer's y-down coordinates for every Atkinson Hyperlegible Next caller.
pub(super) fn script_baseline_y(
    script: TextScript,
    baseline_y: f64,
    baseline: FontBaselineMetrics,
) -> f64 {
    match script {
        TextScript::Baseline => baseline_y,
        TextScript::Subscript => baseline_y + baseline.descent() * 0.8,
        TextScript::Superscript => baseline_y - baseline.ascent() * 0.55,
    }
}

pub(super) struct UnshapedRun {
    pub(super) glyphs: Vec<GlyphPlacement>,
    pub(super) advance: f64,
    pub(super) min_x: f64,
    pub(super) min_y: f64,
    pub(super) max_x: f64,
    pub(super) max_y: f64,
}
