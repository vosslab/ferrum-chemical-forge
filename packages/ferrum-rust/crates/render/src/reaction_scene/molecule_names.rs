//! Canvas-anchored molecule names in the verified bold Atkinson face.

use super::{ReactionSceneError, object_id};
use crate::{
    DocumentRenderContentV1, DocumentRenderOutcomeV1, DocumentRenderRootV1, DocumentTextOpV1,
    PositiveFinite, PresentationTextSourceRun, RenderPaintV3, RenderPoint, RenderTarget, Rgb24,
    TextScript, VerifiedMoleculeLabelGlyphMetrics,
};

/// One single-line molecule name at an authored canvas position.
#[derive(Clone, Debug, PartialEq)]
pub struct ReactionSceneMoleculeName {
    /// Printed name, including spaces and superscript plus signs.
    pub text: String,
    /// Horizontal center of the name in canvas points.
    pub x: f64,
    /// Baseline of the name in canvas points.
    pub y: f64,
    /// Font size in points.
    pub size: f64,
    /// Opaque foreground ink.
    pub color: Rgb24,
}

pub(super) fn name_root(
    index: usize,
    name: &ReactionSceneMoleculeName,
) -> Result<DocumentRenderOutcomeV1, ReactionSceneError> {
    let order = u32::try_from(index)
        .ok()
        .and_then(|index| index.checked_add(4))
        .ok_or_else(|| ReactionSceneError::InvalidScene("too many molecule names".into()))?;
    if name.text.chars().any(char::is_control) {
        return Err(ReactionSceneError::InvalidScene(
            "molecule names must be single-line text without control characters".into(),
        ));
    }
    let metrics = VerifiedMoleculeLabelGlyphMetrics::entity_metrics()?;
    let size = PositiveFinite::new(name.size)?;
    let mut runs = Vec::new();
    // Atkinson has no superscript plus glyph. Typeset the sign with the native
    // superscript scale and baseline while preserving the authored name.
    for (index, part) in name.text.split('\u{207a}').enumerate() {
        if index > 0 {
            runs.push(PresentationTextSourceRun::new(
                "+",
                TextScript::Superscript,
            )?);
        }
        if !part.is_empty() {
            runs.push(PresentationTextSourceRun::new(part, TextScript::Baseline)?);
        }
    }
    let layout = metrics.layout_presentation_text(
        &runs,
        size,
        RenderPaintV3::authored_rgb24(name.color.clone()),
    )?;
    let bounds = layout.bounds();
    let anchor = RenderPoint::new(
        name.x - f64::midpoint(bounds.min_x(), bounds.max_x()),
        name.y - metrics.baseline_metrics(size)?.ascent(),
    )?;
    let text = DocumentTextOpV1::presentation(anchor, layout.operation().clone(), bounds, None)?;
    Ok(DocumentRenderOutcomeV1::Root(DocumentRenderRootV1::new(
        RenderTarget::document_object(object_id(u128::from(order))),
        order,
        DocumentRenderContentV1::Text(text),
    )))
}
