//! Bond content and attachment axes for closed V4 render batches.

use serde::{Deserialize, Serialize};

use crate::{DoubleBondCarrierMarkOp, LineOp, PathOpV3, RenderError, RenderOp, RenderPoint};

/// A scene-space bond operation with no text or atom-label facts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    tag = "kind",
    content = "operation",
    rename_all = "snake_case"
)]
pub enum BondRenderOpV1 {
    /// Clipped straight stroke for a scene-space bond.
    Line(LineOp),
    /// Clipped scene-space path for a styled or stereochemical bond.
    Path(PathOpV3),
    /// Accent for a neighboring E/Z double bond.
    DoubleBondCarrierMark(DoubleBondCarrierMarkOp),
}

impl BondRenderOpV1 {
    fn z(&self) -> i32 {
        match self {
            Self::Line(op) => op.z(),
            Self::Path(op) => op.z(),
            Self::DoubleBondCarrierMark(op) => op.z(),
        }
    }

    fn as_render_op(&self) -> RenderOp {
        match self {
            Self::Line(op) => RenderOp::Line(op.clone()),
            Self::Path(op) => RenderOp::Path(op.clone()),
            Self::DoubleBondCarrierMark(op) => RenderOp::DoubleBondCarrierMark(op.clone()),
        }
    }
}

/// Structural scene-space attachment for one bond before visible-ink clipping.
///
/// This axis is semantic geometry: renderers validate and transport it, but do
/// not paint or hit-test it. `operations` owns the separately clipped ink.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BondAttachmentAxisV1 {
    start: RenderPoint,
    end: RenderPoint,
}

impl BondAttachmentAxisV1 {
    /// Construct a finite, nonzero structural bond axis.
    ///
    /// # Errors
    ///
    /// Returns [`RenderError::InvalidRequest`] if the two endpoints coincide.
    pub fn new(start: RenderPoint, end: RenderPoint) -> Result<Self, RenderError> {
        if start == end {
            return Err(RenderError::InvalidRequest(
                "bond attachment axis endpoints are coincident".to_owned(),
            ));
        }
        Ok(Self { start, end })
    }

    /// Return the first issued structural connection point.
    #[must_use]
    pub const fn start(self) -> RenderPoint {
        self.start
    }

    /// Return the second issued structural connection point.
    #[must_use]
    pub const fn end(self) -> RenderPoint {
        self.end
    }
}

impl<'de> Deserialize<'de> for BondAttachmentAxisV1 {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            start: RenderPoint,
            end: RenderPoint,
        }
        let wire = Wire::deserialize(deserializer)?;
        Self::new(wire.start, wire.end).map_err(serde::de::Error::custom)
    }
}

/// Scene-space bond content.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BondRenderBatchV1 {
    attachment_axis: BondAttachmentAxisV1,
    operations: Vec<BondRenderOpV1>,
}

impl BondRenderBatchV1 {
    /// Builds a bond batch from the unpainted attachment axis and the clipped ink.
    ///
    /// # Errors
    ///
    /// Returns [`RenderError::InvalidRequest`] for empty operations or operations that fail
    /// to increase strictly in z order.
    pub fn new(
        attachment_axis: BondAttachmentAxisV1,
        operations: Vec<BondRenderOpV1>,
    ) -> Result<Self, RenderError> {
        super::validate_nonempty_z(&operations, BondRenderOpV1::z)?;
        Ok(Self {
            attachment_axis,
            operations,
        })
    }

    /// Return the issued structural axis before any visible-ink clipping.
    #[must_use]
    pub const fn attachment_axis(&self) -> BondAttachmentAxisV1 {
        self.attachment_axis
    }

    /// Returns the painted bond operations in strictly increasing z order.
    #[must_use]
    pub fn operations(&self) -> &[BondRenderOpV1] {
        &self.operations
    }

    pub(super) fn render_operations(&self) -> Vec<RenderOp> {
        self.operations
            .iter()
            .map(BondRenderOpV1::as_render_op)
            .collect()
    }

    /// Convert private bond lowering output before it reaches the V4 contract.
    pub(crate) fn from_render_operations(
        attachment_axis: BondAttachmentAxisV1,
        operations: Vec<RenderOp>,
    ) -> Result<Self, RenderError> {
        let operations = operations
            .into_iter()
            .map(|operation| match operation {
                RenderOp::Line(operation) => Ok(BondRenderOpV1::Line(operation)),
                RenderOp::Path(operation) => Ok(BondRenderOpV1::Path(operation)),
                RenderOp::DoubleBondCarrierMark(operation) => {
                    Ok(BondRenderOpV1::DoubleBondCarrierMark(operation))
                }
                _ => Err(RenderError::InvalidRequest(
                    "bond content cannot carry atom-local operations".to_owned(),
                )),
            })
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(attachment_axis, operations)
    }
}

impl<'de> Deserialize<'de> for BondRenderBatchV1 {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            attachment_axis: BondAttachmentAxisV1,
            operations: Vec<BondRenderOpV1>,
        }
        let wire = Wire::deserialize(deserializer)?;
        Self::new(wire.attachment_axis, wire.operations).map_err(serde::de::Error::custom)
    }
}
