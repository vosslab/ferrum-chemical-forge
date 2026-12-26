//! Closed protocol error DTOs for the stateless JSON operation protocol V1.

use schemars::JsonSchema;

use serde::Serialize;

use super::PresentationAuthoringKindV1;
use super::{CompactGroupAttachmentRefusalV1, CompactGroupMaterializationRefusalV1};

/// Serializable refusal envelope produced by the V1 protocol executor.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OperationProtocolErrorResponseV1 {
    /// Exact V1 error schema identifier.
    pub schema: ProtocolErrorSchemaV1,
    /// Present only after the request envelope admitted this opaque value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Stable discriminator and diagnostic detail.
    pub error: OperationProtocolErrorV1,
}

/// Closed V1 error schema identifiers.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
pub enum ProtocolErrorSchemaV1 {
    /// `ferrum-operation-error-v1`.
    #[serde(rename = "ferrum-operation-error-v1")]
    V1,
}

/// Stable protocol error facts; clients must not discriminate on `message`.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OperationProtocolErrorV1 {
    /// Stable machine-readable failure category.
    pub category: OperationProtocolErrorCategoryV1,
    /// Decoded operation kind when one was available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation: Option<ProtocolOperationKindV1>,
    /// Human-readable diagnostic detail.
    pub message: String,
    /// Closed resource refusal facts when one is safe to expose.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_limit: Option<ProtocolResourceLimitRefusalV1>,
    /// Closed presentation-authoring recovery facts when this operation refused one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presentation_author_refusal: Option<PresentationAuthorRefusalV1>,
    /// Closed catalog-placement recovery facts when this operation refused one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catalog_placement_refusal: Option<CatalogPlacementRefusalV1>,
    /// Closed reaction authoring recovery facts when this operation refused one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reaction_refusal: Option<ReactionRefusalV1>,
    /// Closed compact-materialization recovery facts when this operation refused one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compact_group_materialization_refusal: Option<CompactGroupMaterializationRefusalV1>,
    /// Closed compact-attachment recovery facts when this operation refused one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compact_group_attachment_refusal: Option<CompactGroupAttachmentRefusalV1>,
    /// Closed selected-root text-export recovery facts when this operation refused one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_molecule_export_refusal: Option<DocumentMoleculeExportRefusalV1>,
}

/// Typed refusal facts for `document.molecule.export.v1`.
///
/// Consumers must branch on this closed fact rather than the diagnostic
/// message or an implementation-specific document/chemistry error.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeExportRefusalV1 {
    /// Closed reason that the requested molecule export failed.
    pub category: ProtocolDocumentMoleculeExportCategoryV1,
    /// Protocol-defined action available to the caller.
    pub recovery: ProtocolDocumentMoleculeExportRecoveryV1,
}

/// Closed selected-root text-export refusal categories.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolDocumentMoleculeExportCategoryV1 {
    /// The submitted CDML or its source fence failed admission.
    SnapshotNotAdmitted,
    /// The supplied identifier does not address a direct molecule root.
    UnknownOrNonDirectRoot,
    /// The selected root cannot be represented by the requested output profile.
    RepresentationUnsupported,
    /// The operation could not obtain the required native chemistry runtime.
    ChemistryUnavailable,
    /// The complete export exceeds the profile's output bound.
    OutputLimitExceeded,
}

/// Closed recovery instructions for selected-root text-export refusals.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolDocumentMoleculeExportRecoveryV1 {
    /// Submit fresh CDML with its corresponding source fence.
    RefreshAuthenticatedSnapshot,
    /// Choose a durable ID for a direct molecule in the submitted document.
    SelectDirectMoleculeRoot,
    /// Choose an output profile supported for the selected structure.
    ChooseSupportedRepresentation,
    /// Restore the native chemistry capability required by the output profile.
    RestoreChemistryRuntime,
    /// Choose a molecule that can fit within the bounded output profile.
    SelectSmallerRoot,
}

/// Typed public facts for a protocol-wide resource-limit refusal.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProtocolResourceLimitRefusalV1 {
    /// Resource policy whose limit prevented completion.
    pub reason: ProtocolResourceLimitReasonV1,
    /// Action the caller can take to stay within the limit.
    pub recovery: ProtocolResourceLimitRecoveryV1,
}

/// Closed public reasons for protocol-wide resource-limit refusals.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolResourceLimitReasonV1 {
    /// The exact canonical SMARTS result envelope exceeded its public budget.
    ResponseSizeExceeded,
    /// The selected oxidation root exceeds the atom admission bound.
    OxidationRootAtomsExceeded,
    /// The selected oxidation root exceeds the bond admission bound.
    OxidationRootBondsExceeded,
    /// The selected oxidation root exceeds the component admission bound.
    OxidationRootComponentsExceeded,
}

/// Closed recovery instructions for protocol-wide resource-limit refusals.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolResourceLimitRecoveryV1 {
    /// Reduce the requested result before retrying.
    ReduceRequestedResult,
    /// Select a smaller direct molecule root before retrying.
    UseSmallerRoot,
}

/// Typed refusal facts for `presentation.author.v1`.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PresentationAuthorRefusalV1 {
    /// Presentation authoring family selected by the request.
    pub authoring_kind: PresentationAuthoringKindV1,
    /// Reason the authoring transition did not commit.
    pub category: ProtocolPresentationAuthorCategoryV1,
    /// Protocol-defined action available to the caller.
    pub recovery: ProtocolPresentationAuthorRecoveryV1,
}

/// Typed refusal facts for `catalog.insert.v1`.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogPlacementRefusalV1 {
    /// Reason the template could not be placed.
    pub category: ProtocolCatalogPlacementCategoryV1,
    /// Protocol-defined response to the placement refusal.
    pub recovery: ProtocolCatalogPlacementRecoveryV1,
}

/// Typed refusal facts for durable reaction definition operations.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionRefusalV1 {
    /// Reason the durable reaction operation could not complete.
    pub category: ProtocolReactionRefusalCategoryV1,
    /// Protocol-defined response to the refusal.
    pub recovery: ProtocolReactionRefusalRecoveryV1,
}

/// Closed reasons for refusing a durable reaction definition operation.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolReactionRefusalCategoryV1 {
    /// Submitted revision or digest disagrees with the admitted document.
    StaleSnapshot,
    /// The selection or authoring command belongs to a different session.
    ForeignSession,
    /// The one-use reaction command was already consumed.
    Consumed,
    /// The request could not form a supported reaction operation.
    InvalidRequest,
    /// A requested member ID does not address an available object.
    MissingTarget,
    /// The addressed root cannot fill the requested reaction role.
    WrongTargetKind,
    /// A member occurs more than once in the proposed definition.
    DuplicateTarget,
    /// A member would be reused in a way the reaction profile prohibits.
    CrossReactionReuse,
    /// The document could not produce the required renderable state.
    UnrenderableDocument,
    /// The renderer declined to prepare the proposed transition.
    RenderPreparation,
    /// Session state prevented the transition from completing.
    SessionConflict,
    /// The selected durable reaction definition is unavailable.
    MissingReaction,
    /// Reaction membership no longer matches the selection used to authorize the request.
    MembershipChanged,
    /// The renderer excludes one or more required members.
    RendererExclusion,
}

/// Closed recovery instructions for durable reaction operation refusals.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolReactionRefusalRecoveryV1 {
    /// Refresh the document and start a new selection or authoring operation.
    RefreshAndRestart,
    /// Provide a valid reaction ID and eligible member IDs.
    CorrectSelectors,
    /// Choose members that the renderer admits.
    ChooseRenderableMembers,
}

/// Closed reasons a shipped template placement could not complete.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolCatalogPlacementCategoryV1 {
    /// The selected catalog ID does not identify a usable shipped entry.
    UnknownKey,
    /// The snapshot changed after template placement was prepared.
    StaleSnapshot,
    /// The placement capability belongs to another session.
    ForeignSession,
    /// The preview does not correspond to the template placement.
    MismatchedPreview,
    /// The one-use placement was already consumed.
    Consumed,
    /// The requested anchor does not supply an admitted placement point.
    InvalidPoint,
    /// The template candidate failed renderer preparation.
    RenderPreparation,
    /// Session state prevented the placement transition from completing.
    SessionConflict,
}

/// Closed recovery instructions for catalog placement refusals.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolCatalogPlacementRecoveryV1 {
    /// Supply a catalog ID published for a supported shipped entry.
    ChooseCatalogEntry,
    /// Refresh the source document before starting placement again.
    RefreshAndRestart,
    /// Keep the original document because placement did not commit.
    DocumentUnchanged,
}

/// Closed presentation-authoring refusal categories.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolPresentationAuthorCategoryV1 {
    /// The revision or digest no longer matches the authorized snapshot.
    StaleSnapshot,
    /// The authoring capability belongs to another session.
    ForeignSession,
    /// The one-use authoring preparation was already consumed.
    Consumed,
    /// A supplied scene point is outside the admitted coordinate profile.
    InvalidPoint,
    /// The supplied geometry cannot form a renderable object of the selected kind.
    DegenerateGeometry,
    /// The path contains an unsupported number of points.
    PathCardinality,
    /// A direct-bond endpoint or its snapping policy is invalid.
    InvalidEndpoint,
    /// Both endpoints would attach to the same atom.
    SelfLoop,
    /// A bond already joins the selected endpoints.
    DuplicateBond,
    /// The requested endpoints would join roots outside the direct-bond profile.
    CrossMolecule,
    /// The selected bond presentation cannot be applied to this target.
    UnsupportedPresentation,
    /// The proposed atom or bond chemistry is outside the authoring profile.
    UnsupportedChemistry,
    /// The requested bond exceeds available attachment capacity.
    Capacity,
    /// The candidate failed renderer preparation.
    RenderPreparation,
    /// Session state prevented the operation from completing.
    SessionConflict,
    /// The request exhausted a bounded authoring resource.
    ResourceExhausted,
}

/// Closed recovery instructions for presentation-authoring refusals.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolPresentationAuthorRecoveryV1 {
    /// Keep the original document because authoring did not commit.
    DocumentUnchanged,
    /// Refresh the source snapshot and begin a new authoring request.
    RefreshAndRestart,
    /// Supply geometry admitted for the selected presentation family.
    ChangeGeometry,
    /// Choose a supported direct-bond endpoint or change its snap settings.
    AdjustEndpoint,
    /// Choose a supported bond presentation for the target.
    ChangePresentation,
    /// Surface the failure to complete the conflicting request.
    ReportConflict,
}

/// Stable V1 error categories.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
pub enum OperationProtocolErrorCategoryV1 {
    /// The JSON envelope or closed operation payload was invalid.
    #[serde(rename = "invalid_request")]
    InvalidRequest,
    /// The envelope named a schema identifier not supported by V1.
    #[serde(rename = "unsupported_protocol_version")]
    UnsupportedProtocolVersion,
    /// Bounded uncompressed CDML admission failed.
    #[serde(rename = "document_admission_failed")]
    DocumentAdmissionFailed,
    /// A semantically required document operation could not proceed.
    #[serde(rename = "document_invalid")]
    DocumentInvalid,
    /// The document cannot produce a complete artifact for the requested profile.
    #[serde(rename = "render_unsupported")]
    RenderUnsupported,
    /// A native artifact backend could not finish rendering.
    #[serde(rename = "render_failed")]
    RenderFailed,
    /// The caller supplied no usable out-of-band chemistry capability.
    #[serde(rename = "chemistry_unavailable")]
    ChemistryUnavailable,
    /// Molecular interchange was malformed, bounded out, or could not complete.
    #[serde(rename = "conversion_failed")]
    ConversionFailed,
    /// The requested interchange target cannot exactly represent the input records.
    #[serde(rename = "conversion_unsupported")]
    ConversionUnsupported,
    /// Coordinate generation could not complete for the whole document snapshot.
    #[serde(rename = "coordinate_generation_failed")]
    CoordinateGenerationFailed,
    /// Existing resource policy or derived base64 completion limits refused work.
    #[serde(rename = "resource_limit")]
    ResourceLimit,
    /// The supplied snapshot fence no longer authenticates the document.
    #[serde(rename = "stale_document")]
    StaleDocument,
    /// The selected atom does not exist in the admitted document.
    #[serde(rename = "atom_not_found")]
    AtomNotFound,
    /// The selected molecule is not a direct root of the admitted document.
    #[serde(rename = "molecule_not_direct_root")]
    MoleculeNotDirectRoot,
    /// The selected atom does not belong to the designated molecule root.
    #[serde(rename = "atom_not_in_selected_molecule")]
    AtomNotInSelectedMolecule,
    /// The document is outside the requested operation's supported profile.
    #[serde(rename = "unsupported_document")]
    UnsupportedDocument,
    /// The request was cancelled before executing the operation.
    #[serde(rename = "cancelled_before_dispatch")]
    CancelledBeforeDispatch,
    /// An unexpected owned-value executor failure occurred.
    #[serde(rename = "internal_failure")]
    InternalFailure,
}

/// Stable names for decoded operation kinds in error envelopes.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
pub enum ProtocolOperationKindV1 {
    /// `document.inspect`.
    #[serde(rename = "document.inspect")]
    Inspect,
    /// `document.validate`.
    #[serde(rename = "document.validate")]
    Validate,
    /// `document.rewrite`.
    #[serde(rename = "document.rewrite")]
    Rewrite,
    /// `document.render_artifact`.
    #[serde(rename = "document.render_artifact")]
    RenderArtifact,
    /// `chemistry.convert`.
    #[serde(rename = "chemistry.convert")]
    ChemistryConvert,
    /// Inspect decoded graph facts for bounded molecular interchange.
    #[serde(rename = "interchange.inspect_graph.v1")]
    InspectInterchangeGraph,
    /// `document.generate_coordinates`.
    #[serde(rename = "document.generate_coordinates")]
    GenerateCoordinates,
    /// `presentation.author.v1`.
    #[serde(rename = "presentation.author.v1")]
    PresentationAuthor,
    /// `catalog.list.v1`.
    #[serde(rename = "catalog.list.v1")]
    CatalogList,
    /// `catalog.insert.v1`.
    #[serde(rename = "catalog.insert.v1")]
    CatalogInsert,
    /// Create a durable reaction definition from existing document roots.
    #[serde(rename = "reaction.create.v1")]
    ReactionCreate,
    /// List durable reaction definitions in a document.
    #[serde(rename = "reaction.list.v1")]
    ReactionList,
    /// Inspect one durable definition and its members.
    #[serde(rename = "reaction.observe.v1")]
    ReactionObserve,
    /// Select the renderer-backed members of a durable reaction.
    #[serde(rename = "reaction.select.v1")]
    ReactionSelect,
    /// Replace a durable reaction's complete member set.
    #[serde(rename = "reaction.patch-membership.v1")]
    ReactionPatchMembership,
    /// Delete a durable reaction definition while retaining its member objects.
    #[serde(rename = "reaction.delete-definition.v1")]
    ReactionDeleteDefinition,
    /// `reaction.validate.v1`.
    #[serde(rename = "reaction.validate.v1")]
    ReactionValidate,
    /// `reaction.inspect.v1`.
    #[serde(rename = "reaction.inspect.v1")]
    ReactionInspect,
    /// `document.molecule.report.v1`.
    #[serde(rename = "document.molecule.report.v1")]
    DocumentMoleculeReport,
    /// `document.molecule.diagnostics.v1`.
    #[serde(rename = "document.molecule.diagnostics.v1")]
    DocumentMoleculeDiagnostics,
    /// `document.molecule.smarts.query.v1`.
    #[serde(rename = "document.molecule.smarts.query.v1")]
    DocumentSmartsQuery,
    /// `document.atom.oxidation.observe.v1`.
    #[serde(rename = "document.atom.oxidation.observe.v1")]
    DocumentAtomOxidationObserve,
    /// `document.molecule.hydrogen.materialize.v1`.
    #[serde(rename = "document.molecule.hydrogen.materialize.v1")]
    DocumentMoleculeHydrogenMaterialize,
    /// `document.compact-group.materialize.v1`.
    #[serde(rename = "document.compact-group.materialize.v1")]
    DocumentCompactGroupMaterialize,
    /// `document.compact-group.attach.v1`.
    #[serde(rename = "document.compact-group.attach.v1")]
    DocumentCompactGroupAttach,
    /// `document.molecule.interchange.import.v1`.
    #[serde(rename = "document.molecule.interchange.import.v1")]
    DocumentMoleculeInterchangeImport,
    /// Export one selected direct molecule as bounded text.
    #[serde(rename = "document.molecule.export.v1")]
    DocumentMoleculeExport,
}
