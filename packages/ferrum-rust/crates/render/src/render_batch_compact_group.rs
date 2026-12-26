//! Compact-group content for closed V4 render batches.

use serde::{Deserialize, Serialize};

use crate::{EllipseOp, LineOp, RenderError, RenderOp, RenderPoint, TextOp};

/// A generic atom-local compact-group operation with no atom-label semantics.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    tag = "kind",
    content = "operation",
    rename_all = "snake_case"
)]
pub enum CompactGroupRenderOpV1 {
    /// Atom-local text that depicts the compact group.
    Text(TextOp),
    /// Atom-local stroke within the compact-group depiction.
    Line(LineOp),
    /// Atom-local ellipse within the compact-group depiction.
    Ellipse(EllipseOp),
}

impl CompactGroupRenderOpV1 {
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

/// Atom-local compact-group content.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CompactGroupRenderBatchV1 {
    atom_local_anchor: RenderPoint,
    operations: Vec<CompactGroupRenderOpV1>,
}

impl CompactGroupRenderBatchV1 {
    /// Builds one compact-group batch at the supplied scene anchor.
    ///
    /// # Errors
    ///
    /// Returns [`RenderError::InvalidRequest`] for empty operations or operations that fail
    /// to increase strictly in z order.
    pub fn new(
        atom_local_anchor: RenderPoint,
        operations: Vec<CompactGroupRenderOpV1>,
    ) -> Result<Self, RenderError> {
        super::validate_nonempty_z(&operations, CompactGroupRenderOpV1::z)?;
        Ok(Self {
            atom_local_anchor,
            operations,
        })
    }

    /// Returns the scene point from which the compact-group operations are measured.
    #[must_use]
    pub const fn atom_local_anchor(&self) -> RenderPoint {
        self.atom_local_anchor
    }

    /// Returns the compact-group paint operations in strictly increasing z order.
    #[must_use]
    pub fn operations(&self) -> &[CompactGroupRenderOpV1] {
        &self.operations
    }

    pub(super) fn render_operations(&self) -> Vec<RenderOp> {
        self.operations
            .iter()
            .map(CompactGroupRenderOpV1::as_render_op)
            .collect()
    }
}

impl<'de> Deserialize<'de> for CompactGroupRenderBatchV1 {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            atom_local_anchor: RenderPoint,
            operations: Vec<CompactGroupRenderOpV1>,
        }
        let wire = Wire::deserialize(deserializer)?;
        Self::new(wire.atom_local_anchor, wire.operations).map_err(serde::de::Error::custom)
    }
}
