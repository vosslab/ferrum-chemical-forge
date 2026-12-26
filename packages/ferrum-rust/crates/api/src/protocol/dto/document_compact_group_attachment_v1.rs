//! Frozen request, receipt, and refusal DTOs for attached compact groups.

use ferrum_document::CompactGroupCatalogKeyV1;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{DocumentRequestFenceV1, DocumentSnapshotRequestV1};

/// Stateless request to attach one closed catalog group to one fenced atom target.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentCompactGroupAttachmentRequestV1 {
    /// Fenced source snapshot in which to place the group.
    pub document: DocumentSnapshotRequestV1,
    /// Durable ID of the direct molecule that owns the attachment atom.
    pub molecule_id: String,
    /// Durable ID of the atom that will carry the new group.
    pub anchor_atom_id: String,
    /// Exact catalog identity of the group to attach.
    pub catalog_key: ProtocolCompactGroupCatalogKeyV1,
    /// Pointer release position in document coordinates, used to choose attachment direction.
    pub release: DocumentCompactGroupAttachmentReleaseV1,
}

/// Finite pointer-release direction supplied to the document-owned attachment authority.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentCompactGroupAttachmentReleaseV1 {
    /// Horizontal release position in document coordinates.
    pub x: f64,
    /// Vertical release position in document coordinates.
    pub y: f64,
}

/// Committed attachment facts. Candidate geometry and release intent remain private.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentCompactGroupAttachmentResultV1 {
    /// Versioned identifier for this attachment receipt.
    pub schema: String,
    /// Revision of the input document before attachment.
    pub source_revision: u64,
    /// Verified lowercase hexadecimal digest of the input document.
    pub source_digest_hex: String,
    /// Durable ID of the molecule that received the group.
    pub molecule_id: String,
    /// Durable ID of the atom bonded to the group.
    pub anchor_atom_id: String,
    /// Catalog identity of the attached group.
    pub catalog_key: ProtocolCompactGroupCatalogKeyV1,
    /// Durable ID assigned to the attached group.
    pub compact_group_id: String,
    /// Complete committed CDML after attachment.
    pub document: String,
    /// Portable fence for subsequent requests using the committed CDML.
    pub document_fence: DocumentRequestFenceV1,
}

/// Closed public recovery facts for compact-group attachment refusals.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CompactGroupAttachmentRefusalV1 {
    /// Reason the attempted attachment did not commit.
    pub category: ProtocolCompactGroupAttachmentCategoryV1,
    /// Protocol-defined response to the refusal.
    pub recovery: ProtocolCompactGroupAttachmentRecoveryV1,
}

/// Stable attachment refusal categories. Invalid JSON catalog keys fail decode instead.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolCompactGroupAttachmentCategoryV1 {
    /// Submitted revision or digest disagrees with the admitted document.
    StaleDocumentFence,
    /// The submitted target ID does not address a known object.
    UnknownTarget,
    /// The addressed atom does not belong to the designated molecule.
    ForeignTarget,
    /// The pointer release cannot supply an admitted attachment direction.
    InvalidRelease,
    /// The document rejected the prospective attachment.
    CandidateAdmission,
    /// The renderer rejected preparation of the prospective attachment.
    RendererAdmission,
    /// The session could not complete the prepared transition.
    SessionConflict,
}

/// Stable recovery instructions for compact-group attachment refusals.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolCompactGroupAttachmentRecoveryV1 {
    /// Refresh the document and fence before trying again.
    RefreshAndRetry,
    /// Supply IDs that address an atom in the designated molecule.
    CorrectTarget,
    /// Supply a release position that gives a valid attachment direction.
    ChangeRelease,
    /// Choose an atom that can accept the selected group.
    ChooseAvailableTarget,
    /// Keep using the original document because the operation did not commit.
    DocumentUnchanged,
}

/// Closed catalog identity admitted by the attached compact-group protocol route.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolCompactGroupCatalogKeyV1 {
    /// Catalog methyl group attached through its carbon.
    Methyl,
    /// Catalog ethyl group attached through its terminal methylene carbon.
    Ethyl,
    /// Catalog phenyl group attached through a ring carbon.
    Phenyl,
    /// Catalog methoxy group attached through oxygen.
    Methoxy,
    /// Catalog nitro group attached through nitrogen.
    Nitro,
    /// Catalog cyano group attached through the nitrile carbon.
    Cyano,
    /// Catalog carboxyl group attached through the carbonyl carbon.
    Carboxyl,
    /// Catalog acyl chloride group attached through the carbonyl carbon.
    AcylChloride,
    /// Catalog hydroxymethyl group attached through the methylene carbon.
    Hydroxymethyl,
}

impl ProtocolCompactGroupCatalogKeyV1 {
    /// Convert the wire's closed catalog identity into the document-owned key.
    #[must_use]
    pub const fn into_document(self) -> CompactGroupCatalogKeyV1 {
        match self {
            Self::Methyl => CompactGroupCatalogKeyV1::Methyl,
            Self::Ethyl => CompactGroupCatalogKeyV1::Ethyl,
            Self::Phenyl => CompactGroupCatalogKeyV1::Phenyl,
            Self::Methoxy => CompactGroupCatalogKeyV1::Methoxy,
            Self::Nitro => CompactGroupCatalogKeyV1::Nitro,
            Self::Cyano => CompactGroupCatalogKeyV1::Cyano,
            Self::Carboxyl => CompactGroupCatalogKeyV1::Carboxyl,
            Self::AcylChloride => CompactGroupCatalogKeyV1::AcylChloride,
            Self::Hydroxymethyl => CompactGroupCatalogKeyV1::Hydroxymethyl,
        }
    }
}
