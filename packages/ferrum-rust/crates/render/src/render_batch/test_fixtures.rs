//! Constructors for renderer tests that build detached V4 atom and group batches.

use super::{AtomLabelRenderV1, AtomRenderBatchV1, CompactGroupRenderBatchV1, InkBoundsV1};
use super::{RenderBatchContentV4, RenderBatchV4, RenderDisplayLayerV1};
use crate::{MaskOp, RenderError, RenderPoint, RenderTarget, TextOp};

impl RenderBatchV4 {
    pub(crate) fn test_atom_label_from_facts(
        mask: Option<MaskOp>,
        facts: crate::AtomLabelFacts,
        font: crate::AtomLabelFontProfile,
        z: i32,
    ) -> Result<AtomLabelRenderV1, RenderError> {
        let environment = crate::FerrumFontEnvironment::load()?;
        let metrics = crate::VerifiedMoleculeLabelGlyphMetrics::new(&environment)?;
        let layout =
            crate::glyph_metrics::GlyphMetrics::layout_atom_label(&metrics, &facts, &font)?;
        let normalized = TextOp::new(
            RenderPoint::new(0.0, 0.0)?,
            layout.runs().to_vec(),
            font.face().clone(),
            font.size(),
            font.paint().clone(),
            z,
        )?;
        let core_index = layout.core_element_run_index();
        let core = InkBoundsV1::from_glyph_bounds(
            metrics.centered_core_run_ink_bounds(&normalized, core_index as usize)?,
        );
        let full = InkBoundsV1::from_glyph_bounds(
            metrics.atom_label_ink_bounds(&normalized, core_index as usize)?,
        );
        let bond_ink_clearance =
            crate::atom_bond::bond::NormalBondEndpointClipPolicy::label_clearance_for_font(
                font.size(),
            )
            .map_err(|issue| {
                RenderError::InvalidRequest(format!("test atom label clearance failed: {issue:?}"))
            })?
            .gap();
        AtomLabelRenderV1::new(mask, normalized, core_index, bond_ink_clearance, full, core)
    }

    pub(crate) fn test_atom_target(
        target: RenderTarget,
        paint_order: u32,
        content: AtomRenderBatchV1,
    ) -> Self {
        Self {
            target,
            paint_order,
            display_layer: RenderDisplayLayerV1::Ordinary,
            content: RenderBatchContentV4::Atom(Box::new(content)),
        }
    }

    pub(crate) fn test_compact_group_target(
        target: RenderTarget,
        paint_order: u32,
        content: CompactGroupRenderBatchV1,
    ) -> Self {
        Self {
            target,
            paint_order,
            display_layer: RenderDisplayLayerV1::Ordinary,
            content: RenderBatchContentV4::CompactGroup(content),
        }
    }
}
