//! DTOs for fixed-target molecular interchange import.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Fixed new-document interchange import. No snapshot, placement, or append mode exists.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeInterchangeImportRequestV1 {
    /// Exact lower-case registry alias. No suffix sniffing or fallback occurs.
    pub format_alias: String,
    /// Request-owned UTF-8 source; no path, handle, or source identity crosses this boundary.
    pub source_utf8: String,
}

/// Provenance-safe origin class for one interchange source.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentInterchangeSourceKindV1 {
    /// UTF-8 provided in an operation request.
    RequestText,
    /// Source read through the local regular-file transport.
    RegularFile,
    /// Source read from the invoking process's standard input.
    StandardInput,
}

/// Provenance facts that cannot disclose a path, source identifier, title, property, or bytes.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentInterchangeProvenanceV1 {
    /// Canonical interchange format selected by the resolver.
    pub format_id: String,
    /// Exact import profile used to admit the source.
    pub profile_id: String,
    /// Transport class through which the source arrived.
    pub source_kind: DocumentInterchangeSourceKindV1,
}

/// A semantic category intentionally not retained by an import profile.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentInterchangeLossCategoryV1 {
    /// Original syntax and lexical presentation of the interchange text.
    LexicalSyntax,
    /// Source display or document-level view settings.
    DocumentViewMetadata,
}

/// Bounded protocol-owned facts for one fixed-target interchange import.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentInterchangeImportSummaryV1 {
    /// Canonical interchange format selected by the resolver.
    pub format_id: String,
    /// Exact profile used to import the source records.
    pub profile_id: String,
    /// Number of source records imported as molecular roots.
    pub imported_record_count: u32,
    /// Total atoms across all imported molecular roots.
    pub atom_count: u32,
    /// Total bonds across all imported molecular roots.
    pub bond_count: u32,
    /// Revision of the newly created document.
    pub document_revision: u64,
    /// Lowercase hexadecimal digest of the resulting document snapshot.
    pub document_digest_hex: String,
    /// Safe format, profile, and source-transport facts.
    pub provenance: DocumentInterchangeProvenanceV1,
    /// Disclosed identity reallocation and categories omitted by the profile.
    pub loss_report: DocumentInterchangeImportLossReportV1,
}

/// Closed loss facts for the public interchange-import summary.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentInterchangeImportLossReportV1 {
    /// Whether the new document allocated durable IDs for imported objects.
    pub source_identifiers_reallocated: bool,
    /// Source information classes intentionally dropped by the import profile.
    pub dropped_categories: Vec<DocumentInterchangeLossCategoryV1>,
}
