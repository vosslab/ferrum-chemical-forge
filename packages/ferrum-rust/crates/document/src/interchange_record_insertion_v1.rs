//! Closed ordered interchange record facts accepted by document insertion.

use thiserror::Error;

use super::{
    DocumentFenceV1, InterchangeRecordBuildErrorV1, MoleculeInsertionRequestV1,
    PaperLayoutProjectionV1,
};
use crate::page_growth_v1::PageGrowthV1;

/// Ferrum-owned extension namespace for lossless imported interchange metadata.
pub const INTERCHANGE_IMPORT_NAMESPACE_V1: &str = "urn:ferrum-chemical-forge:interchange-import:v1";

/// One ordered interchange property retained with its imported molecule.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InterchangePropertyInsertionV1 {
    name: String,
    value: String,
}

impl InterchangePropertyInsertionV1 {
    /// Validate the same text grammar admitted by the native SDF boundary.
    pub fn new(
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> Result<Self, InterchangeRecordInsertionV1Error> {
        let name = name.into();
        let value = value.into();
        if name.is_empty() || name.contains(['\0', '\r', '\n']) {
            return Err(InterchangeRecordInsertionV1Error::InvalidPropertyName);
        }
        if value.as_bytes().contains(&0) || value.contains("\n\n") || value.contains("\r\n\r\n") {
            return Err(InterchangeRecordInsertionV1Error::InvalidPropertyValue);
        }
        Ok(Self { name, value })
    }

    /// Return the exact imported property name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Return the exact imported property value.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }
}

/// One complete molecule plus its exact ordered interchange record metadata.
#[derive(Clone, Debug, PartialEq)]
pub struct InterchangeRecordInsertionV1 {
    request: MoleculeInsertionRequestV1,
    title: String,
    properties: Vec<InterchangePropertyInsertionV1>,
}

impl InterchangeRecordInsertionV1 {
    /// Construct one record without dropping blank titles or repeated property names.
    pub fn new(
        request: MoleculeInsertionRequestV1,
        title: impl Into<String>,
        properties: Vec<InterchangePropertyInsertionV1>,
    ) -> Result<Self, InterchangeRecordInsertionV1Error> {
        let title = title.into();
        if title.contains(['\0', '\r', '\n']) {
            return Err(InterchangeRecordInsertionV1Error::InvalidTitle);
        }
        Ok(Self {
            request,
            title,
            properties,
        })
    }

    /// Return the complete generic insertion request, including stereo semantics.
    #[must_use]
    pub const fn request(&self) -> &MoleculeInsertionRequestV1 {
        &self.request
    }

    /// Return the exact imported title, including an empty title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Return properties in exact source encounter order, including duplicates.
    #[must_use]
    pub fn properties(&self) -> &[InterchangePropertyInsertionV1] {
        &self.properties
    }
}

/// A nonempty ordered interchange import committed as one document history entry.
#[derive(Clone, Debug, PartialEq)]
pub struct InterchangeRecordBatchInsertionV1 {
    records: Vec<InterchangeRecordInsertionV1>,
    page_placement: Option<(DocumentFenceV1, Option<PageGrowthV1>)>,
}

impl InterchangeRecordBatchInsertionV1 {
    /// Retain every imported record in exact source order.
    pub fn new(
        records: Vec<InterchangeRecordInsertionV1>,
    ) -> Result<Self, InterchangeRecordInsertionV1Error> {
        if records.is_empty() {
            return Err(InterchangeRecordInsertionV1Error::EmptyBatch);
        }
        Ok(Self {
            records,
            page_placement: None,
        })
    }

    /// Return every source-ordered record.
    #[must_use]
    pub fn records(&self) -> &[InterchangeRecordInsertionV1] {
        &self.records
    }

    /// Center a fresh import on this document snapshot and grow the page if needed.
    pub fn centered_on_page(
        self,
        paper: &PaperLayoutProjectionV1,
    ) -> Result<Self, InterchangeRecordBuildErrorV1> {
        crate::chemistry::place_record_batch(self, paper)
    }

    pub(crate) fn with_page_placement(
        mut self,
        paper: &PaperLayoutProjectionV1,
        page_growth: Option<PageGrowthV1>,
    ) -> Self {
        let source = DocumentFenceV1::new(paper.revision(), *paper.digest());
        self.page_placement = Some((source, page_growth));
        self
    }

    pub(crate) const fn page_placement(&self) -> Option<(DocumentFenceV1, Option<PageGrowthV1>)> {
        self.page_placement
    }
}

/// Rejection of interchange record metadata before document identity allocation.
#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum InterchangeRecordInsertionV1Error {
    /// A batch must retain at least one imported record.
    #[error("interchange record insertion batch must not be empty")]
    EmptyBatch,
    /// Interchange titles are single-line NUL-free UTF-8 text.
    #[error("interchange record title contains a forbidden character")]
    InvalidTitle,
    /// Property names are nonempty single-line NUL-free UTF-8 text.
    #[error("interchange property name is invalid")]
    InvalidPropertyName,
    /// Property values cannot contain NUL or an embedded blank record line.
    #[error("interchange property value is invalid")]
    InvalidPropertyValue,
}
