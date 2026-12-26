//! Closed V4 render batches for atoms, compact groups, and bonds.

use ferrum_core::{RecordId, RecordKind};
use serde::{Deserialize, Serialize};

use crate::glyph_metrics::GlyphBounds;
use crate::{
    DoubleBondCarrierMarkOp, EllipseOp, LineOp, MaskOp, PathOpV3, RenderError, RenderOp,
    RenderPoint, RenderTarget, TextOp,
};

#[path = "render_batch_atom.rs"]
mod render_batch_atom;
#[path = "render_batch_bond.rs"]
mod render_batch_bond;
#[path = "render_batch_compact_group.rs"]
mod render_batch_compact_group;

pub use render_batch_atom::{AtomDecorationRenderOpV1, AtomLabelRenderV1, AtomRenderBatchV1};
pub use render_batch_bond::{BondAttachmentAxisV1, BondRenderBatchV1, BondRenderOpV1};
pub use render_batch_compact_group::{CompactGroupRenderBatchV1, CompactGroupRenderOpV1};

#[cfg(test)]
mod test_fixtures;

/// A finite, nonempty V4 wire rectangle in atom-local scene units.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct InkBoundsV1 {
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
}

impl InkBoundsV1 {
    /// Construct canonical finite visible-ink bounds.
    ///
    /// # Errors
    ///
    /// Returns an error for nonfinite edges or nonpositive width or height.
    pub fn new(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Result<Self, RenderError> {
        let glyph = GlyphBounds::new(min_x, min_y, max_x, max_y)?;
        Ok(Self::from_glyph_bounds(glyph))
    }
    /// Convert exact internal glyph bounds at the render-wire boundary.
    #[must_use]
    pub(crate) fn from_glyph_bounds(bounds: GlyphBounds) -> Self {
        Self {
            min_x: canon(bounds.min_x()),
            min_y: canon(bounds.min_y()),
            max_x: canon(bounds.max_x()),
            max_y: canon(bounds.max_y()),
        }
    }
    /// Returns the left ink edge in atom-local scene units.
    #[must_use]
    pub const fn min_x(self) -> f64 {
        self.min_x
    }
    /// Returns the top ink edge in atom-local scene units.
    #[must_use]
    pub const fn min_y(self) -> f64 {
        self.min_y
    }
    /// Returns the right ink edge in atom-local scene units.
    #[must_use]
    pub const fn max_x(self) -> f64 {
        self.max_x
    }
    /// Returns the bottom ink edge in atom-local scene units.
    #[must_use]
    pub const fn max_y(self) -> f64 {
        self.max_y
    }
    /// Tests whether these bounds inclusively enclose the other rectangle.
    #[must_use]
    pub fn contains(self, other: Self) -> bool {
        self.min_x <= other.min_x
            && self.min_y <= other.min_y
            && self.max_x >= other.max_x
            && self.max_y >= other.max_y
    }
    /// Computes the midpoint in atom-local scene coordinates.
    ///
    /// # Errors
    ///
    /// Returns an error if summing the edges produces a nonfinite midpoint.
    pub fn center(self) -> Result<RenderPoint, RenderError> {
        RenderPoint::new(
            canon((self.min_x + self.max_x) / 2.0),
            canon((self.min_y + self.max_y) / 2.0),
        )
    }
}

impl<'de> Deserialize<'de> for InkBoundsV1 {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            min_x: f64,
            min_y: f64,
            max_x: f64,
            max_y: f64,
        }
        let wire = Wire::deserialize(deserializer)?;
        Self::new(wire.min_x, wire.min_y, wire.max_x, wire.max_y).map_err(serde::de::Error::custom)
    }
}

/// One borrowed replay operation derived from its sole typed batch content.
///
/// This private sink-facing view intentionally owns no parallel operation
/// vector. Public consumers that need owned values use `RenderBatchV4::operations`.
pub(crate) enum RenderOperationRef<'a> {
    Line(&'a LineOp),
    Mask(&'a MaskOp),
    Ellipse(&'a EllipseOp),
    Path(&'a PathOpV3),
    DoubleBondCarrierMark(&'a DoubleBondCarrierMarkOp),
    Text(&'a TextOp),
}

/// The only legal semantic content for a V4 batch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    tag = "kind",
    content = "content",
    rename_all = "snake_case"
)]
pub enum RenderBatchContentV4 {
    /// Atom-local label, mask, and optional decorations.
    Atom(Box<AtomRenderBatchV1>),
    /// Atom-local paint for one compact group.
    CompactGroup(CompactGroupRenderBatchV1),
    /// Scene-space structural attachment axis and clipped bond ink.
    Bond(BondRenderBatchV1),
}

/// Replay-only coordinate interpretation derived from typed V4 content.
///
/// It is not serialized as an independent batch field: V4 content owns the
/// coordinate space, so no wire payload can contradict its semantic variant.
#[derive(Clone, Debug, PartialEq)]
pub enum BatchSpace {
    /// Atom and compact-group content is translated from its local anchor.
    AtomLocal {
        /// Scene point defining the local origin for this batch.
        anchor: RenderPoint,
    },
    /// Bond content is already in Ferrum scene coordinates.
    Scene,
}

/// Rust-selected display tier for complete target geometry.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RenderDisplayLayerV1 {
    /// Base display tier for ordinary target paint.
    Ordinary,
    /// Raised display tier for a Haworth front-edge stroke.
    HaworthFrontStroke,
    /// Highest display tier for a Haworth front-shoulder wedge.
    HaworthFrontWedge,
}
impl RenderDisplayLayerV1 {
    /// Returns the visual stacking tier, with front wedges above front strokes and ordinary paint.
    #[must_use]
    pub const fn z_tier(self) -> i32 {
        match self {
            Self::Ordinary => 0,
            Self::HaworthFrontStroke => 1,
            Self::HaworthFrontWedge => 2,
        }
    }
}

/// Immutable target-specific V4 content with a derived operation replay view.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RenderBatchV4 {
    target: RenderTarget,
    paint_order: u32,
    display_layer: RenderDisplayLayerV1,
    content: RenderBatchContentV4,
}
impl RenderBatchV4 {
    pub(crate) fn atom(
        context: crate::render_target::RenderPlanEntryContextV1,
        content: AtomRenderBatchV1,
    ) -> Result<Self, RenderError> {
        Self::from_typed_context(context, RenderBatchContentV4::Atom(Box::new(content)))
    }
    pub(crate) fn compact_group(
        context: crate::render_target::RenderPlanEntryContextV1,
        content: CompactGroupRenderBatchV1,
    ) -> Result<Self, RenderError> {
        Self::from_typed_context(context, RenderBatchContentV4::CompactGroup(content))
    }
    pub(crate) fn bond(
        context: crate::render_target::RenderPlanEntryContextV1,
        content: BondRenderBatchV1,
    ) -> Result<Self, RenderError> {
        Self::from_typed_context(context, RenderBatchContentV4::Bond(content))
    }
    /// Replace bond content while retaining its validated target and paint order.
    pub(crate) fn with_bond_content(
        &self,
        content: BondRenderBatchV1,
    ) -> Result<Self, RenderError> {
        if !matches!(self.content, RenderBatchContentV4::Bond(_)) {
            return Err(RenderError::InvalidRequest(
                "only a bond batch can receive reaction bond content".to_owned(),
            ));
        }
        Ok(Self {
            target: self.target.clone(),
            paint_order: self.paint_order,
            display_layer: self.display_layer,
            content: RenderBatchContentV4::Bond(content),
        })
    }
    /// Construct a bond batch from a renderer-owned fixture or detached preview.
    pub(crate) fn bond_target(
        target: RenderTarget,
        paint_order: u32,
        content: BondRenderBatchV1,
    ) -> Self {
        Self {
            target,
            paint_order,
            display_layer: RenderDisplayLayerV1::Ordinary,
            content: RenderBatchContentV4::Bond(content),
        }
    }
    fn from_typed_context(
        context: crate::render_target::RenderPlanEntryContextV1,
        content: RenderBatchContentV4,
    ) -> Result<Self, RenderError> {
        let valid = matches!(
            (&content, context.record_id().kind()),
            (RenderBatchContentV4::Atom(_), RecordKind::Atom)
                | (RenderBatchContentV4::CompactGroup(_), RecordKind::Group)
                | (RenderBatchContentV4::Bond(_), RecordKind::Bond)
        );
        if !valid {
            return Err(RenderError::InvalidRequest(
                "render batch content kind must match source record kind".to_owned(),
            ));
        }
        Ok(Self {
            target: context.target().clone(),
            paint_order: context.paint_order(),
            display_layer: RenderDisplayLayerV1::Ordinary,
            content,
        })
    }
    /// Sets the display tier used to stack this batch against neighboring targets.
    #[must_use]
    pub fn with_display_layer(mut self, display_layer: RenderDisplayLayerV1) -> Self {
        self.display_layer = display_layer;
        self
    }
    /// Returns the durable document target to which this paint belongs.
    #[must_use]
    pub fn target(&self) -> &RenderTarget {
        &self.target
    }
    /// Returns the source-issued paint order for this target.
    #[must_use]
    pub const fn paint_order(&self) -> u32 {
        self.paint_order
    }
    /// Returns the visual tier used when replaying this batch.
    #[must_use]
    pub const fn display_layer(&self) -> RenderDisplayLayerV1 {
        self.display_layer
    }
    /// Returns the typed atom, compact-group, or bond content that owns this batch's paint.
    #[must_use]
    pub fn content(&self) -> &RenderBatchContentV4 {
        &self.content
    }
    /// Return the replay space that is mechanically determined by content.
    #[must_use]
    pub fn coordinate_space(&self) -> BatchSpace {
        match &self.content {
            RenderBatchContentV4::Atom(content) => BatchSpace::AtomLocal {
                anchor: content.atom_local_anchor(),
            },
            RenderBatchContentV4::CompactGroup(content) => BatchSpace::AtomLocal {
                anchor: content.atom_local_anchor(),
            },
            RenderBatchContentV4::Bond(_) => BatchSpace::Scene,
        }
    }
    /// Derive the legacy-neutral replay sequence from the sole typed content source.
    #[must_use]
    pub fn operations(&self) -> Vec<RenderOp> {
        match &self.content {
            RenderBatchContentV4::Atom(content) => content.render_operations(),
            RenderBatchContentV4::CompactGroup(content) => content.render_operations(),
            RenderBatchContentV4::Bond(content) => content.render_operations(),
        }
    }

    /// Visit the immutable replay sequence without allocating cloned operations.
    ///
    /// The order is derived from the one closed content variant: atom masks,
    /// labels, and decorations; then compact-group or bond operations.
    pub(crate) fn visit_operations<E>(
        &self,
        mut visitor: impl FnMut(RenderOperationRef<'_>) -> Result<(), E>,
    ) -> Result<(), E> {
        match &self.content {
            RenderBatchContentV4::Atom(content) => {
                if let Some(mask) = content.label().mask() {
                    visitor(RenderOperationRef::Mask(mask))?;
                }
                visitor(RenderOperationRef::Text(content.label().text()))?;
                for decoration in content.decorations() {
                    match decoration {
                        AtomDecorationRenderOpV1::Text(operation) => {
                            visitor(RenderOperationRef::Text(operation))?;
                        }
                        AtomDecorationRenderOpV1::Line(operation) => {
                            visitor(RenderOperationRef::Line(operation))?;
                        }
                        AtomDecorationRenderOpV1::Ellipse(operation) => {
                            visitor(RenderOperationRef::Ellipse(operation))?;
                        }
                    }
                }
            }
            RenderBatchContentV4::CompactGroup(content) => {
                for operation in content.operations() {
                    match operation {
                        CompactGroupRenderOpV1::Text(operation) => {
                            visitor(RenderOperationRef::Text(operation))?;
                        }
                        CompactGroupRenderOpV1::Line(operation) => {
                            visitor(RenderOperationRef::Line(operation))?;
                        }
                        CompactGroupRenderOpV1::Ellipse(operation) => {
                            visitor(RenderOperationRef::Ellipse(operation))?;
                        }
                    }
                }
            }
            RenderBatchContentV4::Bond(content) => {
                for operation in content.operations() {
                    match operation {
                        BondRenderOpV1::Line(operation) => {
                            visitor(RenderOperationRef::Line(operation))?;
                        }
                        BondRenderOpV1::Path(operation) => {
                            visitor(RenderOperationRef::Path(operation))?;
                        }
                        BondRenderOpV1::DoubleBondCarrierMark(operation) => {
                            visitor(RenderOperationRef::DoubleBondCarrierMark(operation))?;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
impl<'de> Deserialize<'de> for RenderBatchV4 {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            target: RenderTarget,
            paint_order: u32,
            display_layer: RenderDisplayLayerV1,
            content: RenderBatchContentV4,
        }
        let wire = Wire::deserialize(deserializer)?;
        let kind = match &wire.content {
            RenderBatchContentV4::Atom(_) => RecordKind::Atom,
            RenderBatchContentV4::CompactGroup(_) => RecordKind::Group,
            RenderBatchContentV4::Bond(_) => RecordKind::Bond,
        };
        let context = crate::render_target::RenderPlanEntryContextV1::new(
            wire.target,
            RecordId::new(
                kind,
                ferrum_core::Identifier::new("wire").map_err(serde::de::Error::custom)?,
            )
            .map_err(serde::de::Error::custom)?,
            wire.paint_order,
            None,
        );
        Self::from_typed_context(context, wire.content)
            .map(|batch| batch.with_display_layer(wire.display_layer))
            .map_err(serde::de::Error::custom)
    }
}

fn validate_nonempty_z<T>(operations: &[T], z: impl Fn(&T) -> i32) -> Result<(), RenderError> {
    if operations.is_empty() {
        return Err(RenderError::InvalidRequest(
            "render batch requires operations".to_owned(),
        ));
    }
    if operations.windows(2).any(|pair| z(&pair[0]) >= z(&pair[1])) {
        return Err(RenderError::InvalidRequest(
            "render batch operations must have strictly increasing z".to_owned(),
        ));
    }
    Ok(())
}
fn canon(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}
