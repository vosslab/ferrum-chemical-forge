//! V4 molecule render-plan wire format and outcome ordering.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::{
    RenderBatchV4, RenderError, RenderIssue, RenderProvenance, RenderRevision, RenderSchemaVersion,
};

/// A complete immutable V4 response from one document-projection revision.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MoleculeRenderPlanV4 {
    schema: RenderSchemaVersion,
    provenance: RenderProvenance,
    batches: Vec<RenderBatchV4>,
    issues: Vec<RenderIssue>,
    #[serde(skip)]
    skeletal_vertices: Vec<(crate::RenderTarget, crate::RenderPoint, u32)>,
}
impl MoleculeRenderPlanV4 {
    /// Builds a V4 molecule plan for one document observation.
    ///
    /// # Errors
    ///
    /// Returns an error for invalid issue details, duplicate target identities or paint orders,
    /// or a batch or issue list whose paint orders fail to increase strictly.
    pub fn new(
        provenance: RenderProvenance,
        batches: Vec<RenderBatchV4>,
        issues: Vec<RenderIssue>,
    ) -> Result<Self, RenderError> {
        validate_plan(&batches, &issues)?;
        Ok(Self {
            schema: RenderSchemaVersion::V4,
            provenance,
            batches,
            issues,
            skeletal_vertices: Vec::new(),
        })
    }

    pub(crate) fn with_skeletal_vertices(
        mut self,
        vertices: Vec<(crate::RenderTarget, crate::RenderPoint, u32)>,
    ) -> Self {
        self.skeletal_vertices = vertices;
        self
    }

    /// Return target, anchor and source order for unlabelled vertices in a live plan.
    /// These editor targets have no paint operations on the wire.
    #[must_use]
    pub fn skeletal_vertices(&self) -> &[(crate::RenderTarget, crate::RenderPoint, u32)] {
        &self.skeletal_vertices
    }

    /// Returns the fixed V4 wire schema of this plan.
    #[must_use]
    pub const fn schema(&self) -> RenderSchemaVersion {
        self.schema
    }
    /// Returns the document revision associated with the source observation.
    #[must_use]
    pub const fn revision(&self) -> RenderRevision {
        self.provenance.revision()
    }
    /// Returns the document revision and structural digest associated with the source observation.
    #[must_use]
    pub const fn provenance(&self) -> RenderProvenance {
        self.provenance
    }
    /// Returns complete paint batches in strictly increasing source paint order.
    #[must_use]
    pub fn batches(&self) -> &[RenderBatchV4] {
        &self.batches
    }
    /// Returns excluded target diagnostics in strictly increasing source paint order.
    #[must_use]
    pub fn issues(&self) -> &[RenderIssue] {
        &self.issues
    }
    /// Serializes the validated V4 plan as compact JSON.
    ///
    /// # Errors
    ///
    /// Returns [`RenderError::Serialization`] if the JSON serializer reports an error.
    pub fn to_canonical_json(&self) -> Result<String, RenderError> {
        serde_json::to_string(self).map_err(|error| RenderError::Serialization(error.to_string()))
    }
    /// Decodes and validates the V4 wire plan.
    ///
    /// # Errors
    ///
    /// Returns [`RenderError::InvalidJson`] for malformed JSON, an unsupported schema, or
    /// input that violates the plan's ordering or typed-content constraints.
    pub fn from_json(input: &str) -> Result<Self, RenderError> {
        serde_json::from_str(input).map_err(|error| RenderError::InvalidJson(error.to_string()))
    }
}
impl<'de> Deserialize<'de> for MoleculeRenderPlanV4 {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            schema: RenderSchemaVersion,
            provenance: RenderProvenance,
            batches: Vec<RenderBatchV4>,
            issues: Vec<RenderIssue>,
        }
        let wire = Wire::deserialize(deserializer)?;
        if wire.schema != RenderSchemaVersion::V4 {
            return Err(serde::de::Error::custom("unsupported render-plan schema"));
        }
        Self::new(wire.provenance, wire.batches, wire.issues).map_err(serde::de::Error::custom)
    }
}

fn validate_plan(batches: &[RenderBatchV4], issues: &[RenderIssue]) -> Result<(), RenderError> {
    let mut targets = HashSet::new();
    let mut orders = HashSet::new();
    let mut previous = None;
    for batch in batches {
        if !targets.insert(batch.target().document_object_id().clone())
            || !orders.insert(batch.paint_order())
        {
            return Err(RenderError::InvalidRequest(
                "render plan has duplicate target or paint order".to_owned(),
            ));
        }
        if previous.is_some_and(|value| batch.paint_order() <= value) {
            return Err(RenderError::InvalidRequest(
                "render plan batches must have strictly increasing paint order".to_owned(),
            ));
        }
        previous = Some(batch.paint_order());
    }
    previous = None;
    for issue in issues {
        issue.validate()?;
        if !targets.insert(issue.target().document_object_id().clone())
            || !orders.insert(issue.paint_order())
        {
            return Err(RenderError::InvalidRequest(
                "render plan has duplicate target or paint order".to_owned(),
            ));
        }
        if previous.is_some_and(|value| issue.paint_order() <= value) {
            return Err(RenderError::InvalidRequest(
                "render plan issues must have strictly increasing paint order".to_owned(),
            ));
        }
        previous = Some(issue.paint_order());
    }
    Ok(())
}
