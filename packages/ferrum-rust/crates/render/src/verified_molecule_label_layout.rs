use super::VerifiedMoleculeLabelGlyphMetrics;
use super::molecule_label_admission_error;
use super::verified_molecule_label_metrics::script_baseline_y;

use ferrum_document_model::CompactGroupCatalogKeyV1;
use ferrum_render_contract::{MOLECULE_LABEL_RESOURCE_ID, validate_molecule_label_text_segments};

use crate::atom_bond::AtomLabelRunRole;
use crate::glyph_metrics::{
    AtomLabelAttachmentGeometry, GlyphBounds, GlyphMetrics, LaidOutAtomLabel,
};
use crate::glyph_outline_support::molecule_label_run_outline_support;
use crate::{
    AtomLabelFacts, AtomLabelFontProfile, CenteredTextLayout, FontFace, PositiveFinite,
    RenderError, RenderPaintV3, RenderPoint, TextOp, TextRun, TextScript,
};

impl VerifiedMoleculeLabelGlyphMetrics {
    /// Lay out the closed fixed-content plus glyph around an anchor-local origin.
    ///
    /// This is not a general rich-text API. The contract admits only `+` here, uses the
    /// verified Atkinson Hyperlegible Next Regular face, and returns exact glyph IDs
    /// and ink bounds.
    pub fn layout_centered_plus(
        &self,
        size: PositiveFinite,
        paint: RenderPaintV3,
    ) -> Result<CenteredTextLayout, RenderError> {
        validate_molecule_label_text_segments(["+"]).map_err(molecule_label_admission_error)?;
        let scale = PositiveFinite::new(1.0)?;
        let layout = self.layout_unshaped_run("+", size, scale)?;
        let center_x = (layout.min_x + layout.max_x) / 2.0;
        let center_y = (layout.min_y + layout.max_y) / 2.0;
        let origin = RenderPoint::new(-center_x, -center_y)?;
        let run = TextRun::new(
            "+",
            TextScript::Baseline,
            RenderPoint::new(0.0, 0.0)?,
            layout.glyphs,
            scale,
        )?;
        let operation = TextOp::new(
            origin,
            vec![run],
            FontFace::molecule_label(),
            size,
            paint,
            20,
        )?;
        let bounds = GlyphBounds::new(
            layout.min_x - center_x,
            layout.min_y - center_y,
            layout.max_x - center_x,
            layout.max_y - center_y,
        )?;
        Ok(CenteredTextLayout::new(operation, bounds))
    }
    /// Lay out one closed compact-group label around an anchor-local origin.
    ///
    /// The accepted labels are derived solely from the document compact-group
    /// catalog. This is not a general rich-text entry point.
    pub(crate) fn layout_centered_compact_group_label(
        &self,
        catalog_key: CompactGroupCatalogKeyV1,
        size: PositiveFinite,
        paint: RenderPaintV3,
    ) -> Result<CenteredTextLayout, RenderError> {
        let label = catalog_key.label();
        let scale = PositiveFinite::new(1.0)?;
        let layout = self.layout_unshaped_run(label, size, scale)?;
        let center_x = (layout.min_x + layout.max_x) / 2.0;
        let center_y = (layout.min_y + layout.max_y) / 2.0;
        let origin = RenderPoint::new(-center_x, -center_y)?;
        let run = TextRun::new(
            label,
            TextScript::Baseline,
            RenderPoint::new(0.0, 0.0)?,
            layout.glyphs,
            scale,
        )?;
        let operation = TextOp::new(
            origin,
            vec![run],
            FontFace::molecule_label(),
            size,
            paint,
            20,
        )?;
        let bounds = GlyphBounds::new(
            layout.min_x - center_x,
            layout.min_y - center_y,
            layout.max_x - center_x,
            layout.max_y - center_y,
        )?;
        Ok(CenteredTextLayout::new(operation, bounds))
    }
}

impl GlyphMetrics for VerifiedMoleculeLabelGlyphMetrics {
    fn layout_atom_label(
        &self,
        label: &AtomLabelFacts,
        font: &AtomLabelFontProfile,
    ) -> Result<LaidOutAtomLabel, RenderError> {
        if font.face().is_entity_label() != self.entity {
            return Err(RenderError::InvalidRequest(
                "atom label font and metrics disagree".to_owned(),
            ));
        }
        let pieces = label.text_pieces();
        validate_molecule_label_text_segments(pieces.iter().map(|(text, _, _)| text.as_str()))
            .map_err(molecule_label_admission_error)?;
        let script_scale = PositiveFinite::new(0.65)?;
        let baseline = self.baseline_metrics(font.size())?;
        let mut layouts = Vec::with_capacity(pieces.len());
        for (text, script, _) in &pieces {
            let scale = if *script == TextScript::Baseline {
                PositiveFinite::new(1.0)?
            } else {
                script_scale
            };
            layouts.push(self.layout_unshaped_run(text, font.size(), scale)?);
        }
        // An isotope or the preceding letters of an entity may come first.
        let core_element_run_index = pieces
            .iter()
            .position(|piece| piece.2 == AtomLabelRunRole::CoreElement)
            .expect("atom label includes a structural run")
            as u32;
        let core = layouts
            .get(core_element_run_index as usize)
            .expect("atom labels always include the structural element run");
        let core_min_x = core.min_x;
        let core_max_x = core.max_x;
        let core_min_y = core.min_y;
        let core_max_y = core.max_y;
        let core_center_x = (core_min_x + core_max_x) / 2.0;
        let core_center_y = (core_min_y + core_max_y) / 2.0;
        let prefix_advance = layouts
            .iter()
            .take(core_element_run_index as usize)
            .map(|layout| layout.advance)
            .sum::<f64>();
        let mut cursor = -core_center_x - prefix_advance;
        let baseline_y = -core_center_y;
        let mut runs = Vec::with_capacity(pieces.len());
        let mut non_core_run_ink_bounds = Vec::new();
        let mut ink_bounds: Option<(f64, f64, f64, f64)> = None;
        let mut run_roles = Vec::with_capacity(pieces.len());
        for (index, ((text, script, role), layout)) in pieces.into_iter().zip(layouts).enumerate() {
            let scale = if script == TextScript::Baseline {
                PositiveFinite::new(1.0)?
            } else {
                script_scale
            };
            let x = if index == core_element_run_index as usize {
                -core_center_x
            } else {
                cursor
            };
            let y = script_baseline_y(script, baseline_y, baseline);
            let run_bounds = GlyphBounds::new(
                x + layout.min_x,
                y + layout.min_y,
                x + layout.max_x,
                y + layout.max_y,
            )?;
            if index != core_element_run_index as usize {
                non_core_run_ink_bounds.push(run_bounds);
            }
            ink_bounds = Some(match ink_bounds {
                Some((min_x, min_y, max_x, max_y)) => (
                    min_x.min(x + layout.min_x),
                    min_y.min(y + layout.min_y),
                    max_x.max(x + layout.max_x),
                    max_y.max(y + layout.max_y),
                ),
                None => (
                    x + layout.min_x,
                    y + layout.min_y,
                    x + layout.max_x,
                    y + layout.max_y,
                ),
            });
            runs.push(TextRun::new(
                text,
                script,
                RenderPoint::new(x, y)?,
                layout.glyphs,
                scale,
            )?);
            run_roles.push(role);
            cursor = x + layout.advance;
        }
        let Some((min_x, min_y, max_x, max_y)) = ink_bounds else {
            return Err(RenderError::InvalidRequest(
                "atom label has no finite Atkinson Hyperlegible Next ink".to_owned(),
            ));
        };
        let core_bounds = GlyphBounds::new(
            -core_center_x + core_min_x,
            baseline_y + core_min_y,
            -core_center_x + core_max_x,
            baseline_y + core_max_y,
        )?
        .canonical_centered_at_origin()?;
        let bounds = GlyphBounds::new(
            min_x.min(core_bounds.min_x()),
            min_y.min(core_bounds.min_y()),
            max_x.max(core_bounds.max_x()),
            max_y.max(core_bounds.max_y()),
        )?;
        let core_outline_support = molecule_label_run_outline_support(
            &self.face()?,
            &runs[core_element_run_index as usize],
            font.size(),
        )?;
        LaidOutAtomLabel::new(
            runs,
            bounds,
            AtomLabelAttachmentGeometry::new(core_bounds)?,
            core_outline_support,
            core_element_run_index,
            run_roles,
            non_core_run_ink_bounds,
        )
    }
    fn layout_atom_number(
        &self,
        number: u64,
        font: &AtomLabelFontProfile,
    ) -> Result<TextRun, RenderError> {
        if number == 0 {
            return Err(RenderError::InvalidRequest(
                "atom number must be a positive integer".to_owned(),
            ));
        }
        if font.face().as_str() != MOLECULE_LABEL_RESOURCE_ID {
            return Err(RenderError::InvalidRequest(format!(
                "verified molecule-label metrics require {MOLECULE_LABEL_RESOURCE_ID}"
            )));
        }
        let text = number.to_string();
        validate_molecule_label_text_segments([text.as_str()])
            .map_err(molecule_label_admission_error)?;
        let scale = PositiveFinite::new(1.0)?;
        let layout = self.layout_unshaped_run(&text, font.size(), scale)?;
        TextRun::new(
            text,
            TextScript::Baseline,
            RenderPoint::new(0.0, 0.0)?,
            layout.glyphs,
            scale,
        )
    }
}
