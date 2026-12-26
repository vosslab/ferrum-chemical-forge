//! DTOs for bounded, read-only direct-root structure diagnostics.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::document_report_dto::DocumentMoleculeReportFindingSummaryV1;

/// One request-owned source snapshot for structure diagnostics.
///
/// `revision` is preserved as the initiating document's source fence. The
/// detached executor verifies `digest_hex` against `cdml` before it evaluates
/// any selected root.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeDiagnosticsSnapshotV1 {
    /// Complete CDML captured from the initiating document.
    pub cdml: String,
    /// Source revision echoed for delivery to the initiating document.
    pub revision: u64,
    /// Expected lowercase hexadecimal digest of the captured CDML.
    pub digest_hex: String,
}

/// Closed read-only request for deterministic direct-root diagnostics.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeDiagnosticsRequestV1 {
    /// Immutable CDML and source fence for the diagnostic calculation.
    pub snapshot: DocumentMoleculeDiagnosticsSnapshotV1,
    /// Durable IDs of the direct molecule roots to check.
    pub molecule_ids: Vec<String>,
}

/// Bounded diagnostic receipt for one immutable source fence.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeDiagnosticsSummaryV1 {
    /// Versioned identifier of this diagnostic receipt.
    pub schema: String,
    /// Revision of the initiating snapshot supplied by the caller.
    pub source_revision: u64,
    /// Verified lowercase hexadecimal digest of the checked source.
    pub source_digest_hex: String,
    /// Records are ordered by durable document-root order, never caller order.
    pub records: Vec<DocumentMoleculeDiagnosticRecordSummaryV1>,
}

/// One authenticated selected direct root and its bounded findings.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeDiagnosticRecordSummaryV1 {
    /// Durable identifier of the checked direct molecule root.
    pub molecule_id: String,
    /// Position of the root in the document's paint order.
    pub document_paint_order: u32,
    /// Shared closed diagnostic vocabulary with the molecule report route.
    pub findings: Vec<DocumentMoleculeReportFindingSummaryV1>,
}
