//! Operation envelopes, operation dispatch types, and protocol-wide limits.

use ferrum_document::{CdmlInspection, CdmlValidation, InterchangeFormatV1, RewriteCheck};
use ferrum_render::{
    LOCAL_PDF_COMPLETED_BYTES_V1, LOCAL_PNG_ENCODED_BYTES_V1, LOCAL_SVG_COMPLETED_BYTES_V1,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::{
    catalog_reaction_dto::*, document_compact_group_attachment_v1::*, document_general_dto::*,
    document_interchange_dto::*, document_molecule_diagnostics_dto::*, document_observation_dto::*,
    document_report_dto::*, dto_errors::*, presentation_author_dto::*,
    reaction_animation_dto::ReactionAnimationRequestV2,
};
use crate::reaction::ReactionInspection;

/// Exact schema identifier accepted for V1 requests.
pub const OPERATION_PROTOCOL_REQUEST_SCHEMA_V1: &str = "ferrum-operation-request-v1";
/// Exact schema identifier emitted for V1 successful responses.
pub const OPERATION_PROTOCOL_RESPONSE_SCHEMA_V1: &str = "ferrum-operation-response-v1";
/// Exact schema identifier emitted for V1 protocol error responses.
pub const OPERATION_PROTOCOL_ERROR_SCHEMA_V1: &str = "ferrum-operation-error-v1";

// V1 returns one base64 completion, so its ceiling is the tightest accepted
// complete-artifact limit across the three existing native profiles.
pub(in crate::protocol) const MAX_ARTIFACT_BYTES_V1: usize = smallest_artifact_limit(
    LOCAL_SVG_COMPLETED_BYTES_V1,
    LOCAL_PDF_COMPLETED_BYTES_V1,
    LOCAL_PNG_ENCODED_BYTES_V1,
);
pub(in crate::protocol) const MAX_ARTIFACT_BASE64_BYTES_V1: usize =
    base64_encoded_len(MAX_ARTIFACT_BYTES_V1)
        .expect("the accepted V1 artifact limit has a representable base64 expansion");

// A JSON string can encode every ASCII CDML byte as a six-byte `\\u00XX`
// escape.  The fixed allowance covers V1's closed framing and its opaque request
// ID; it is intentionally separate from the document-source policy.
const OPERATION_PROTOCOL_V1_FRAMING_AND_REQUEST_ID_UTF8_BYTES: usize = 4 * 1024;
/// Maximum UTF-8 length of the opaque request identifier admitted by V1.
///
/// This independent cap keeps every echoed success or admitted-error envelope
/// bounded even when the surrounding transport budget has spare capacity.
pub const MAX_REQUEST_ID_UTF8_BYTES_V1: usize = 2 * 1024;
/// Maximum serialized public JSON envelope for one V1 operation response.
///
/// The executor measures the exact canonical response-envelope bytes before a
/// CLI or PyO3 transport can deliver them. The terminal newline written by the
/// CLI is not part of the JSON envelope.
pub const OPERATION_PROTOCOL_RESPONSE_UTF8_BYTES_V1: usize = 1024 * 1024;
/// Maximum UTF-8 request text accepted before any JSON allocation or parsing.
///
/// This is `LOCAL_CDML_SOURCE_UTF8_BYTES_V1 * 6` for worst-case valid JSON
/// escaping of an accepted CDML source, plus the named V1 framing/request-ID
/// allowance above. It is a transport allocation boundary, not a document or
/// corpus validity rule.
pub const OPERATION_PROTOCOL_REQUEST_UTF8_BYTES_V1: usize = protocol_request_limit(
    ferrum_document::LOCAL_CDML_SOURCE_UTF8_BYTES_V1,
    OPERATION_PROTOCOL_V1_FRAMING_AND_REQUEST_ID_UTF8_BYTES,
)
.expect("the accepted local CDML limit has a representable V1 request expansion");

/// One closed V1 request after its exact schema identifier has been admitted.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OperationProtocolRequestV1 {
    /// Exact V1 request schema identifier.
    pub schema: ProtocolRequestSchemaV1,
    /// Caller-owned opaque text echoed unchanged after envelope admission.
    pub request_id: String,
    /// The one fully typed operation to execute.
    pub operation: OperationProtocolOperationV1,
}

/// Closed V1 request schema identifiers.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
pub enum ProtocolRequestSchemaV1 {
    /// `ferrum-operation-request-v1`.
    #[serde(rename = "ferrum-operation-request-v1")]
    V1,
}

/// The closed protocol operations admitted by V1.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum OperationProtocolOperationV1 {
    /// Inspect one bounded CDML document.
    #[serde(rename = "document.inspect")]
    Inspect(DocumentInspectRequestV1),
    /// Validate one bounded CDML document at the selected semantic level.
    #[serde(rename = "document.validate")]
    Validate(DocumentValidateRequestV1),
    /// Structurally rewrite one bounded CDML document.
    #[serde(rename = "document.rewrite")]
    Rewrite(DocumentRewriteRequestV1),
    /// Render one complete bounded CDML document to an in-memory artifact.
    #[serde(rename = "document.render_artifact")]
    RenderArtifact(DocumentRenderArtifactRequestV1),
    /// Convert bounded molecular interchange through an injected chemistry runtime.
    #[serde(rename = "chemistry.convert")]
    ChemistryConvert(ChemistryConvertRequestV1),
    /// Report decoded graph facts for a declared interchange inspection profile.
    #[serde(rename = "interchange.inspect_graph.v1")]
    InspectInterchangeGraph(InspectInterchangeGraphRequestV1),
    /// Regenerate all direct typed molecule coordinates as one document transition.
    #[serde(rename = "document.generate_coordinates")]
    GenerateCoordinates(DocumentGenerateCoordinatesRequestV1),
    /// Author one closed presentation family through a request-owned Rust session.
    #[serde(rename = "presentation.author.v1")]
    PresentationAuthor(PresentationAuthorRequestV1),
    /// List immutable Ferrum-authored template catalog summary facts.
    #[serde(rename = "catalog.list.v1")]
    CatalogList(CatalogListRequestV1),
    /// Insert one catalog-selected template through Ferrum's renderer-preflighted gesture.
    #[serde(rename = "catalog.insert.v1")]
    CatalogInsert(CatalogInsertRequestV1),
    /// Create one canonical durable reaction aggregate from direct-root IDs.
    #[serde(rename = "reaction.create.v1")]
    ReactionCreate(ReactionCreateRequestV1),
    /// List durable reaction definitions and available member facts.
    #[serde(rename = "reaction.list.v1")]
    ReactionList(ReactionObservationRequestV1),
    /// Observe one admitted reaction and its durable member facts.
    #[serde(rename = "reaction.observe.v1")]
    ReactionObserve(ReactionObserveRequestV1),
    /// Select one reaction's renderer-backed members in the request-local session.
    #[serde(rename = "reaction.select.v1")]
    ReactionSelect(ReactionObserveRequestV1),
    /// Replace the complete member set of one durable reaction.
    #[serde(rename = "reaction.patch-membership.v1")]
    ReactionPatchMembership(ReactionPatchMembershipRequestV1),
    /// Remove the durable definition while retaining its member objects.
    #[serde(rename = "reaction.delete-definition.v1")]
    ReactionDeleteDefinition(ReactionObserveRequestV1),
    /// Validate one authored reaction animation document.
    #[serde(rename = "reaction.validate.v2")]
    ReactionValidate(ReactionAnimationRequestV2),
    /// Inspect one authored reaction animation timeline.
    #[serde(rename = "reaction.inspect.v2")]
    ReactionInspect(ReactionAnimationRequestV2),
    /// Read bounded composition and authored-fact reports for direct molecule roots.
    #[serde(rename = "document.molecule.report.v1")]
    DocumentMoleculeReport(DocumentMoleculeReportRequestV1),
    /// Check selected direct roots through Ferrum's bounded structure diagnostics.
    #[serde(rename = "document.molecule.diagnostics.v1")]
    DocumentMoleculeDiagnostics(DocumentMoleculeDiagnosticsRequestV1),
    /// Search direct molecules from one bounded, request-owned document.
    #[serde(rename = "document.molecule.smarts.query.v1")]
    DocumentSmartsQuery(DocumentSmartsQueryRequestV1),
    /// Observe one selected atom's oxidation state from a fenced document snapshot.
    #[serde(rename = "document.atom.oxidation.observe.v1")]
    DocumentAtomOxidationObserve(DocumentAtomOxidationObserveRequestV1),
    /// Materialize one selected direct root's neutral hydrogen topology.
    #[serde(rename = "document.molecule.hydrogen.materialize.v1")]
    DocumentMoleculeHydrogenMaterialize(DocumentMoleculeHydrogenMaterializationRequestV1),
    /// Materialize one attached compact group through the generic session transition.
    #[serde(rename = "document.compact-group.materialize.v1")]
    DocumentCompactGroupMaterialize(DocumentCompactGroupMaterializationRequestV1),
    /// Attach one catalog-selected compact group through the generic session transition.
    #[serde(rename = "document.compact-group.attach.v1")]
    DocumentCompactGroupAttach(DocumentCompactGroupAttachmentRequestV1),
    /// Import one explicitly selected interchange format into a new request-owned document.
    #[serde(rename = "document.molecule.interchange.import.v1")]
    DocumentMoleculeInterchangeImport(DocumentMoleculeInterchangeImportRequestV1),
    /// Serialize a direct molecule from a fenced snapshot to a closed format.
    #[serde(rename = "document.molecule.export.v1")]
    DocumentMoleculeExport(DocumentMoleculeExportRequestV1),
}
/// One successful V1 response.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OperationProtocolResponseV1 {
    /// Exact V1 success schema identifier.
    pub schema: ProtocolResponseSchemaV1,
    /// Unchanged caller-owned request identifier.
    pub request_id: String,
    /// The typed operation result.
    pub outcome: OperationProtocolOutcomeV1,
}

/// Closed V1 success schema identifiers.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
pub enum ProtocolResponseSchemaV1 {
    /// `ferrum-operation-response-v1`.
    #[serde(rename = "ferrum-operation-response-v1")]
    V1,
}

/// Tagged successful results for the V1 operation set.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum OperationProtocolOutcomeV1 {
    /// Semantic CDML inspection facts.
    #[serde(rename = "document.inspect")]
    Inspect {
        /// Document inspection report for the admitted CDML.
        report: CdmlInspection,
        /// Portable fence for subsequent requests using the inspected CDML.
        document_fence: DocumentRequestFenceV1,
    },
    /// Validation facts plus the caller-selected protocol level.
    #[serde(rename = "document.validate")]
    Validate {
        /// The selected protocol level, retained even when lower report labels differ.
        level: ProtocolValidationLevelV1,
        /// Existing Ferrum validation report.
        report: CdmlValidation,
    },
    /// Rewritten CDML plus its structural preservation report.
    #[serde(rename = "document.rewrite")]
    Rewrite {
        /// Structurally re-emitted CDML, not a byte-preservation promise.
        document: String,
        /// Existing structural rewrite-check report.
        report: RewriteCheck,
    },
    /// One complete native artifact encoded as standard base64.
    #[serde(rename = "document.render_artifact")]
    RenderArtifact {
        /// The requested closed artifact format.
        format: ProtocolArtifactFormatV1,
        /// The media type associated with `format`.
        media_type: String,
        /// Complete artifact bytes encoded with RFC 4648 standard base64.
        artifact_base64: String,
    },
    /// Converted owned molecular interchange text.
    #[serde(rename = "chemistry.convert")]
    ChemistryConvert {
        /// Closed target syntax.
        format: InterchangeFormatV1,
        /// Complete converted text.
        text: String,
        /// Number of preserved molecular records.
        record_count: usize,
    },
    /// Complete serialized molecule authenticated by its source fence.
    #[serde(rename = "document.molecule.export.v1")]
    DocumentMoleculeExport {
        /// Serialized text, format, molecule identity, and source fence.
        export: DocumentMoleculeExportResultV1,
    },
    /// Decoded semantic graph counts and profile coverage for the inspected source.
    #[serde(rename = "interchange.inspect_graph.v1")]
    InspectInterchangeGraph {
        /// Bounded record counts, fact coverage, and normalization disclosures.
        summary: InspectInterchangeGraphSummaryV1,
    },
    /// Structural CDML after atomic coordinate regeneration.
    #[serde(rename = "document.generate_coordinates")]
    GenerateCoordinates {
        /// Structural CDML snapshot after one shared coordinate batch commit.
        document: String,
        /// Number of direct typed molecular roots regenerated.
        regenerated_molecule_count: usize,
    },
    /// Accepted authoring mutation, durable root facts, and stateless continuation.
    #[serde(rename = "presentation.author.v1")]
    PresentationAuthor {
        /// Closed authoring family that produced the accepted mutation.
        authoring_kind: PresentationAuthoringKindV1,
        /// Accepted canonical CDML for the next stateless request.
        document: String,
        /// Durable identifier of the committed direct root.
        identifier: String,
        /// Durable kind of the committed direct root.
        root_kind: String,
        /// Revision of the local session commit represented by this result.
        committed_revision: u64,
        /// Portable request fence for submitting this exact accepted document.
        document_fence: DocumentRequestFenceV1,
        /// Direct-bond facts present only for the direct-bond authoring family.
        #[serde(skip_serializing_if = "Option::is_none")]
        direct_bond: Option<PresentationAuthorDirectBondOutcomeV1>,
    },
    /// Immutable shipped catalog facts, without recipe or CDML payloads.
    #[serde(rename = "catalog.list.v1")]
    CatalogList {
        /// Versioned identifier of the published catalog schema.
        catalog_schema: String,
        /// Version of the shipped catalog from which the entries were drawn.
        catalog_version: String,
        /// Shipped catalog entries that match the requested filters.
        entries: Vec<CatalogEntrySummaryV1>,
    },
    /// Canonical document after one renderer-preflighted catalog insertion.
    #[serde(rename = "catalog.insert.v1")]
    CatalogInsert {
        /// Complete canonical CDML after inserting the template.
        document: String,
        /// Durable identifier assigned to the inserted direct root.
        identifier: String,
        /// Revision of the request-local template insertion commit.
        committed_revision: u64,
        /// Portable request fence for submitting this exact changed document.
        document_fence: DocumentRequestFenceV1,
    },
    /// Committed document and the newly created reaction definition.
    #[serde(rename = "reaction.create.v1")]
    ReactionCreate {
        /// Complete CDML after creating the definition.
        document: String,
        /// Durable ID assigned to the new definition.
        reaction_document_object_id: String,
        /// Revision of the admitted input snapshot.
        input_revision: u64,
        /// Revision at which the definition was committed.
        committed_revision: u64,
        /// Revision reported for continuation after creation.
        next_input_expected_revision: u64,
        /// Lowercase hexadecimal digest of the committed snapshot.
        digest_hex: String,
    },
    /// Read-only list of durable reactions at one input fence.
    #[serde(rename = "reaction.list.v1")]
    ReactionList {
        /// Revision of the admitted input snapshot.
        input_revision: u64,
        /// Input revision carried forward by the read-only request.
        next_input_expected_revision: u64,
        /// Lowercase hexadecimal digest of the observed snapshot.
        digest_hex: String,
        /// Reported reaction definitions and their member summaries.
        reactions: Vec<ReactionObservationSummaryV1>,
    },
    /// Read-only reaction and source fence for one observed definition.
    #[serde(rename = "reaction.observe.v1")]
    ReactionObserve {
        /// Revision of the admitted input snapshot.
        input_revision: u64,
        /// Input revision carried forward by the read-only request.
        next_input_expected_revision: u64,
        /// Lowercase hexadecimal digest of the observed snapshot.
        digest_hex: String,
        /// Definition and admitted member facts for the requested reaction.
        reaction: ReactionObservationSummaryV1,
    },
    /// Receipt for selection in the temporary renderer-backed session.
    #[serde(rename = "reaction.select.v1")]
    ReactionSelect {
        /// Revision from which the members were selected.
        input_revision: u64,
        /// Input revision carried forward because selection leaves CDML unchanged.
        next_input_expected_revision: u64,
        /// Lowercase hexadecimal digest of the selected source snapshot.
        digest_hex: String,
        /// Durable ID of the reaction whose members were selected.
        reaction_document_object_id: String,
    },
    /// Committed document and reaction ID after membership replacement.
    #[serde(rename = "reaction.patch-membership.v1")]
    ReactionPatchMembership {
        /// Complete CDML with the replacement members.
        document: String,
        /// Durable ID of the definition whose membership changed.
        reaction_document_object_id: String,
        /// Revision of the admitted input snapshot.
        input_revision: u64,
        /// Revision at which membership replacement committed.
        committed_revision: u64,
        /// Revision reported for continuation after replacement.
        next_input_expected_revision: u64,
        /// Lowercase hexadecimal digest of the committed snapshot.
        digest_hex: String,
    },
    /// Committed document after deleting the designated definition.
    #[serde(rename = "reaction.delete-definition.v1")]
    ReactionDeleteDefinition {
        /// Complete CDML with the definition removed and member objects retained.
        document: String,
        /// Former durable ID of the deleted reaction definition.
        reaction_document_object_id: String,
        /// Revision of the admitted input snapshot.
        input_revision: u64,
        /// Revision at which definition deletion committed.
        committed_revision: u64,
        /// Revision reported for continuation after deletion.
        next_input_expected_revision: u64,
        /// Lowercase hexadecimal digest of the committed snapshot.
        digest_hex: String,
    },
    /// Confirmation that the authored reaction and its scheduled frames passed validation.
    #[serde(rename = "reaction.validate.v2")]
    ReactionValidate {
        /// True when every scheduled frame has an admitted native render plan.
        #[schemars(extend("const" = true))]
        valid: bool,
    },
    /// Admitted reaction states and observed step changes.
    #[serde(rename = "reaction.inspect.v2")]
    ReactionInspect {
        /// Timeline facts derived by Ferrum.
        inspection: ReactionInspection,
    },
    /// Read-only molecule-report facts.  No CDML, graph, engine, or path crosses this boundary.
    #[serde(rename = "document.molecule.report.v1")]
    DocumentMoleculeReport {
        /// Individual report records and the complete aggregate or omission.
        report: DocumentMoleculeReportSummaryV1,
    },
    /// Deterministic, runtime-free findings for selected direct molecule roots.
    #[serde(rename = "document.molecule.diagnostics.v1")]
    DocumentMoleculeDiagnostics {
        /// Authenticated findings for the selected roots.
        diagnostics: DocumentMoleculeDiagnosticsSummaryV1,
    },
    /// Bounded non-redeemable SMARTS query facts.
    #[serde(rename = "document.molecule.smarts.query.v1")]
    DocumentSmartsQuery {
        /// Traversal status and match counts by document root.
        query: DocumentSmartsQuerySummaryV1,
    },
    /// One typed selected-atom oxidation observation.
    #[serde(rename = "document.atom.oxidation.observe.v1")]
    DocumentAtomOxidationObserve {
        /// Selected atom and either its number or the reason it is unavailable.
        observation: DocumentAtomOxidationObservationV1,
    },
    /// One renderer-safe explicit-hydrogen materialization result.
    #[serde(rename = "document.molecule.hydrogen.materialize.v1")]
    DocumentMoleculeHydrogenMaterialize {
        /// Outcome for the selected molecule root and anchor atom.
        materialization: DocumentMoleculeHydrogenMaterializationResultV1,
    },
    /// One committed renderer-admitted compact-group replacement.
    #[serde(rename = "document.compact-group.materialize.v1")]
    DocumentCompactGroupMaterialize {
        /// Committed replacement and continuation fence for the next request.
        materialization: DocumentCompactGroupMaterializationResultV1,
    },
    /// One committed renderer-admitted compact-group attachment.
    #[serde(rename = "document.compact-group.attach.v1")]
    DocumentCompactGroupAttach {
        /// Committed attachment and continuation fence for the next request.
        attachment: DocumentCompactGroupAttachmentResultV1,
    },
    /// Bounded interchange import summary without a document artifact or identifiers.
    #[serde(rename = "document.molecule.interchange.import.v1")]
    DocumentMoleculeInterchangeImport {
        /// Import counts, provenance, and source loss disclosures.
        summary: DocumentInterchangeImportSummaryV1,
    },
}
/// A completed operation response or typed protocol refusal.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(untagged)]
pub enum OperationProtocolEnvelopeV1 {
    /// Successful response.
    Success(Box<OperationProtocolResponseV1>),
    /// Typed refusal.
    Error(OperationProtocolErrorResponseV1),
}

/// Failure before a JSON response envelope can exist.
#[derive(Debug, Error)]
pub enum OperationProtocolInputErrorV1 {
    /// Request text exceeded the derived V1 ingress budget before JSON parsing.
    #[error(
        "operation request exceeds the {limit}-byte V1 ingress limit ({observed} bytes observed)"
    )]
    ResourceLimit {
        /// Derived V1 request transport budget.
        limit: usize,
        /// Exact UTF-8 request length observed before parsing.
        observed: usize,
    },
    /// Input was not valid JSON text.
    #[error("operation input is not valid JSON: {0}")]
    InvalidJson(#[from] serde_json::Error),
}

pub(in crate::protocol) const fn base64_encoded_len(byte_len: usize) -> Option<usize> {
    match byte_len.checked_add(2) {
        Some(rounded) => match rounded.checked_div(3) {
            Some(groups) => groups.checked_mul(4),
            None => None,
        },
        None => None,
    }
}

const fn smallest_artifact_limit(first: usize, second: usize, third: usize) -> usize {
    let smaller = if first < second { first } else { second };
    if smaller < third { smaller } else { third }
}

const fn protocol_request_limit(
    document_source_bytes: usize,
    framing_and_request_id_bytes: usize,
) -> Option<usize> {
    match document_source_bytes.checked_mul(6) {
        Some(escaped_document_bytes) => {
            escaped_document_bytes.checked_add(framing_and_request_id_bytes)
        }
        None => None,
    }
}

impl OperationProtocolOperationV1 {
    pub(crate) const fn kind(&self) -> ProtocolOperationKindV1 {
        match self {
            Self::Inspect(_) => ProtocolOperationKindV1::Inspect,
            Self::Validate(_) => ProtocolOperationKindV1::Validate,
            Self::Rewrite(_) => ProtocolOperationKindV1::Rewrite,
            Self::RenderArtifact(_) => ProtocolOperationKindV1::RenderArtifact,
            Self::ChemistryConvert(_) => ProtocolOperationKindV1::ChemistryConvert,
            Self::InspectInterchangeGraph(_) => ProtocolOperationKindV1::InspectInterchangeGraph,
            Self::GenerateCoordinates(_) => ProtocolOperationKindV1::GenerateCoordinates,
            Self::PresentationAuthor(_) => ProtocolOperationKindV1::PresentationAuthor,
            Self::CatalogList(_) => ProtocolOperationKindV1::CatalogList,
            Self::CatalogInsert(_) => ProtocolOperationKindV1::CatalogInsert,
            Self::ReactionCreate(_) => ProtocolOperationKindV1::ReactionCreate,
            Self::ReactionList(_) => ProtocolOperationKindV1::ReactionList,
            Self::ReactionObserve(_) => ProtocolOperationKindV1::ReactionObserve,
            Self::ReactionSelect(_) => ProtocolOperationKindV1::ReactionSelect,
            Self::ReactionPatchMembership(_) => ProtocolOperationKindV1::ReactionPatchMembership,
            Self::ReactionDeleteDefinition(_) => ProtocolOperationKindV1::ReactionDeleteDefinition,
            Self::ReactionValidate(_) => ProtocolOperationKindV1::ReactionValidate,
            Self::ReactionInspect(_) => ProtocolOperationKindV1::ReactionInspect,
            Self::DocumentMoleculeReport(_) => ProtocolOperationKindV1::DocumentMoleculeReport,
            Self::DocumentMoleculeDiagnostics(_) => {
                ProtocolOperationKindV1::DocumentMoleculeDiagnostics
            }
            Self::DocumentSmartsQuery(_) => ProtocolOperationKindV1::DocumentSmartsQuery,
            Self::DocumentAtomOxidationObserve(_) => {
                ProtocolOperationKindV1::DocumentAtomOxidationObserve
            }
            Self::DocumentMoleculeHydrogenMaterialize(_) => {
                ProtocolOperationKindV1::DocumentMoleculeHydrogenMaterialize
            }
            Self::DocumentCompactGroupMaterialize(_) => {
                ProtocolOperationKindV1::DocumentCompactGroupMaterialize
            }
            Self::DocumentCompactGroupAttach(_) => {
                ProtocolOperationKindV1::DocumentCompactGroupAttach
            }
            Self::DocumentMoleculeInterchangeImport(_) => {
                ProtocolOperationKindV1::DocumentMoleculeInterchangeImport
            }
            Self::DocumentMoleculeExport(_) => ProtocolOperationKindV1::DocumentMoleculeExport,
        }
    }
}
