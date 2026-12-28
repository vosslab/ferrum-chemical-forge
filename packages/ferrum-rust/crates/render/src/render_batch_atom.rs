//! Atom-label and atom-decoration content for closed V4 render batches.

use serde::{Deserialize, Serialize};

use super::InkBoundsV1;
use crate::{
    EllipseOp, LineOp, MaskOp, PositiveFinite, RenderError, RenderOp, RenderPoint, TextOp,
    TextScript,
};

/// Frozen atom-label facts that atom-bond clipping and Qt must not infer.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AtomLabelRenderV1 {
    mask: Option<MaskOp>,
    text: TextOp,
    core_element_run_index: u32,
    bond_ink_clearance: PositiveFinite,
    full_ink_bounds: InkBoundsV1,
    core_element_ink_bounds: InkBoundsV1,
}

impl AtomLabelRenderV1 {
    /// Construct a verified label from the exact Rust-issued layout result.
    ///
    /// # Errors
    ///
    /// Returns an error if the core run is missing or non-baseline, verified
    /// glyph bounds disagree with the supplied bounds, the core is off-center,
    /// or a mask would paint at or after the label's z order. Also propagates
    /// failures to load the verified font or measure its glyphs.
    pub fn new(
        mask: Option<MaskOp>,
        text: TextOp,
        core_element_run_index: u32,
        bond_ink_clearance: PositiveFinite,
        full_ink_bounds: InkBoundsV1,
        core_element_ink_bounds: InkBoundsV1,
    ) -> Result<Self, RenderError> {
        let index = usize::try_from(core_element_run_index).map_err(|_| {
            RenderError::InvalidRequest("atom-label core run index is not addressable".to_owned())
        })?;
        let run = text.runs().get(index).ok_or_else(|| {
            RenderError::InvalidRequest(
                "atom-label core run index is outside label text".to_owned(),
            )
        })?;
        if run.script() != TextScript::Baseline {
            return Err(RenderError::InvalidRequest(
                "atom-label core run must use baseline script".to_owned(),
            ));
        }
        if !full_ink_bounds.contains(core_element_ink_bounds) {
            return Err(RenderError::InvalidRequest(
                "atom-label core bounds must lie within full label bounds".to_owned(),
            ));
        }
        let environment = crate::FerrumFontEnvironment::load()?;
        let metrics = crate::VerifiedMoleculeLabelGlyphMetrics::new(&environment)?;
        let metrics = metrics.for_face(text.face())?;
        if InkBoundsV1::from_glyph_bounds(metrics.atom_label_ink_bounds(&text, index)?)
            != full_ink_bounds
        {
            return Err(RenderError::InvalidRequest(
                "atom-label full bounds must equal exact Atkinson Hyperlegible Next label ink"
                    .to_owned(),
            ));
        }
        if InkBoundsV1::from_glyph_bounds(metrics.centered_core_run_ink_bounds(&text, index)?)
            != core_element_ink_bounds
        {
            return Err(RenderError::InvalidRequest(
                "atom-label core bounds must equal indexed Atkinson Hyperlegible Next run ink"
                    .to_owned(),
            ));
        }
        let center = core_element_ink_bounds.center()?;
        if center.x() != 0.0 || center.y() != 0.0 {
            return Err(RenderError::InvalidRequest(
                "atom-label core bounds center must equal local origin".to_owned(),
            ));
        }
        if let Some(mask) = &mask
            && mask.z() >= text.z()
        {
            return Err(RenderError::InvalidRequest(
                "atom-label mask must paint before label text".to_owned(),
            ));
        }
        Ok(Self {
            mask,
            text,
            core_element_run_index,
            bond_ink_clearance,
            full_ink_bounds,
            core_element_ink_bounds,
        })
    }

    /// Returns the optional knockout operation painted before the label text.
    #[must_use]
    pub fn mask(&self) -> Option<&MaskOp> {
        self.mask.as_ref()
    }

    /// Returns the complete verified text operation for the atom label.
    #[must_use]
    pub fn text(&self) -> &TextOp {
        &self.text
    }

    /// Returns the zero-based index of the baseline element-symbol run within the label text.
    #[must_use]
    pub const fn core_element_run_index(&self) -> u32 {
        self.core_element_run_index
    }

    /// Return the renderer-issued positive gap around full label ink.
    #[must_use]
    pub const fn bond_ink_clearance(&self) -> PositiveFinite {
        self.bond_ink_clearance
    }

    /// Returns the ink bounds of the complete local label, including its modifiers.
    #[must_use]
    pub const fn full_ink_bounds(&self) -> InkBoundsV1 {
        self.full_ink_bounds
    }

    /// Returns the local ink bounds of the element-symbol run alone.
    #[must_use]
    pub const fn core_element_ink_bounds(&self) -> InkBoundsV1 {
        self.core_element_ink_bounds
    }
}

impl<'de> Deserialize<'de> for AtomLabelRenderV1 {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            mask: Option<MaskOp>,
            text: TextOp,
            core_element_run_index: u32,
            bond_ink_clearance: PositiveFinite,
            full_ink_bounds: InkBoundsV1,
            core_element_ink_bounds: InkBoundsV1,
        }
        let wire = Wire::deserialize(deserializer)?;
        Self::new(
            wire.mask,
            wire.text,
            wire.core_element_run_index,
            wire.bond_ink_clearance,
            wire.full_ink_bounds,
            wire.core_element_ink_bounds,
        )
        .map_err(serde::de::Error::custom)
    }
}

/// An atom-local operation that follows the mandatory semantic label.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    tag = "kind",
    content = "operation",
    rename_all = "snake_case"
)]
pub enum AtomDecorationRenderOpV1 {
    /// Additional atom-local text, such as a persistent atom number.
    Text(TextOp),
    /// Atom-local stroke used by an attached mark.
    Line(LineOp),
    /// Atom-local ellipse used by an attached mark or orbital.
    Ellipse(EllipseOp),
}

impl AtomDecorationRenderOpV1 {
    fn z(&self) -> i32 {
        match self {
            Self::Text(op) => op.z(),
            Self::Line(op) => op.z(),
            Self::Ellipse(op) => op.z(),
        }
    }

    fn as_render_op(&self) -> RenderOp {
        match self {
            Self::Text(op) => RenderOp::Text(op.clone()),
            Self::Line(op) => RenderOp::Line(op.clone()),
            Self::Ellipse(op) => RenderOp::Ellipse(op.clone()),
        }
    }
}

/// Exactly one atom-local label plus optional decorations.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AtomRenderBatchV1 {
    atom_local_anchor: RenderPoint,
    label: AtomLabelRenderV1,
    decorations: Vec<AtomDecorationRenderOpV1>,
}

impl AtomRenderBatchV1 {
    /// Builds one atom-local label batch at the supplied scene anchor.
    ///
    /// # Errors
    ///
    /// Returns [`RenderError::InvalidRequest`] when decorations fail to follow the label
    /// text in strictly increasing z order.
    pub fn new(
        atom_local_anchor: RenderPoint,
        label: AtomLabelRenderV1,
        decorations: Vec<AtomDecorationRenderOpV1>,
    ) -> Result<Self, RenderError> {
        let mut previous = label.text().z();
        for decoration in &decorations {
            if decoration.z() <= previous {
                return Err(RenderError::InvalidRequest(
                    "atom label and decorations require strictly increasing z".to_owned(),
                ));
            }
            previous = decoration.z();
        }
        Ok(Self {
            atom_local_anchor,
            label,
            decorations,
        })
    }

    /// Returns the scene point that anchors the zero of the atom-local label coordinates.
    #[must_use]
    pub const fn atom_local_anchor(&self) -> RenderPoint {
        self.atom_local_anchor
    }

    /// Returns the frozen label, mask, bounds, and bond-clearance facts.
    #[must_use]
    pub fn label(&self) -> &AtomLabelRenderV1 {
        &self.label
    }

    /// Returns the atom's additional paint operations in strictly increasing z order.
    #[must_use]
    pub fn decorations(&self) -> &[AtomDecorationRenderOpV1] {
        &self.decorations
    }

    pub(super) fn render_operations(&self) -> Vec<RenderOp> {
        self.label
            .mask()
            .into_iter()
            .cloned()
            .map(RenderOp::Mask)
            .chain(std::iter::once(RenderOp::Text(self.label.text().clone())))
            .chain(
                self.decorations
                    .iter()
                    .map(AtomDecorationRenderOpV1::as_render_op),
            )
            .collect()
    }
}

impl<'de> Deserialize<'de> for AtomRenderBatchV1 {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            atom_local_anchor: RenderPoint,
            label: AtomLabelRenderV1,
            decorations: Vec<AtomDecorationRenderOpV1>,
        }
        let wire = Wire::deserialize(deserializer)?;
        Self::new(wire.atom_local_anchor, wire.label, wire.decorations)
            .map_err(serde::de::Error::custom)
    }
}
