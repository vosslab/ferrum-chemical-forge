//! Protocol execution and its direct behavioral tests.

use base64::Engine;
use ferrum_catalog_placement::{
    CatalogPlacementCategoryV1, CatalogPlacementErrorV1, CatalogPlacementRecoveryV1,
    resolve_catalog_molecule_placement_v1,
};
use ferrum_chemistry::UnavailableChemEngine;
use ferrum_document::{
    AdmittedSessionTransitionRefusalV1, CdmlError, DocumentFenceV1, DocumentObjectIdV1,
    DocumentSession, DocumentSessionError, InterchangeCodecErrorV1, InterchangeFormatV1,
    MoleculeCoordinateBatchUpdateV1, PresentationGesturePoint2V1, SessionOperation,
    SessionOperationOutcomeV1, SessionOperationV1, TransitionAuthorizationV1,
    build_molecule_coordinate_update_v1, decode_interchange_v1, encode_interchange_v1,
    load_document_utf8_bytes_with_budget, local_cdml_ingress_format_v1, rewrite_cdml,
    validate_cdml, verify_cdml_rewrite,
};
use ferrum_document::{
    DocumentNativeArtifactErrorV1, DocumentNativeArtifactProfileV1,
    prepare_document_native_artifact_v1,
};
use ferrum_domain::{CatalogFamilyV1, catalog_manifest_v1, search_catalog_v1};
use serde::Deserialize;

use super::dto::*;
use super::runtime::{ChemistryRuntimeErrorV1, ChemistryRuntimeV1, NoChemistryRuntimeV1};
#[cfg(test)]
use super::schema::generated_operation_protocol_schema_v1;
use crate::reaction::{ReactionError, ReactionResolver};
use crate::{
    PresentationVectorGestureCategoryV1, PresentationVectorKindV1, RenderInteractionSessionV1,
};

/// Source resolver used by the portable executor.
///
/// Reaction animation files are intentionally outside protocol JSON. Embedders
/// that own a source package use [`execute_operation_with_reaction_resolver_v2`]
/// to provide a resolver.
struct UnavailableReactionResolverV2;

impl ReactionResolver for UnavailableReactionResolverV2 {
    fn resolve_cdml(&self, name: &str) -> Result<String, ReactionError> {
        Err(ReactionError::Invalid(format!(
            "reaction CDML source {name:?} requires an out-of-band source resolver"
        )))
    }
}

#[path = "document_molecule_export_v1.rs"]
mod document_molecule_export_v1;
#[path = "execution_chemistry.rs"]
mod execution_chemistry;
#[path = "execution_document.rs"]
mod execution_document;
#[path = "execution_failure.rs"]
mod execution_failure;
#[path = "execution_placement.rs"]
mod execution_placement;
#[path = "execution_presentation_author.rs"]
mod execution_presentation_author;
#[path = "inspect_interchange_graph_v1.rs"]
mod inspect_interchange_graph_v1;
use execution_presentation_author::execute_presentation_author;
#[path = "execution_reaction.rs"]
mod execution_reaction;
#[path = "execution_reaction_animation.rs"]
mod execution_reaction_animation;
#[cfg(test)]
#[path = "execution_tests.rs"]
mod execution_tests;

use super::document_hydrogen_materialization_v1::execute_document_molecule_hydrogen_materialize;
use execution_chemistry::*;
use execution_document::*;
pub(crate) use execution_document::{
    admit_document, interchange_import_refusal_envelope_v1, interchange_import_success_envelope_v1,
};
pub(super) use execution_failure::ExecutionFailureV1;
pub(crate) use execution_placement::hex_digest;
use execution_placement::*;
use execution_reaction::*;

/// Execute one request-owned JSON operation without retaining session or path state.
///
/// Operations that require the native chemistry runtime return a typed refusal.
///
/// # Errors
///
/// Returns [`OperationProtocolInputErrorV1`] if the input exceeds the ingress
/// byte limit or cannot be parsed as JSON. Once the JSON parses, protocol
/// admission and operation failures are returned as error envelopes.
pub fn execute_operation_v1(
    request_json: &str,
) -> Result<OperationProtocolEnvelopeV1, OperationProtocolInputErrorV1> {
    execute_operation_with_runtime_v1(request_json, &NoChemistryRuntimeV1)
}

/// Execute one JSON operation with caller-owned animation source resolution.
///
/// The resolver stays outside the JSON protocol. It may load a relative CDML
/// asset from a local package or return caller-owned source text from memory.
/// Inline SMILES still requires the supplied chemistry runtime.
///
/// # Errors
///
/// Returns [`OperationProtocolInputErrorV1`] when JSON transport admission
/// fails. Admitted operation failures are returned in a typed envelope.
pub fn execute_operation_with_reaction_resolver_v2<R: ChemistryRuntimeV1>(
    request_json: &str,
    runtime: &R,
    resolver: &dyn ReactionResolver,
) -> Result<OperationProtocolEnvelopeV1, OperationProtocolInputErrorV1> {
    execute_operation_with_runtime_and_shared_response_budget_v1(
        request_json,
        runtime,
        resolver,
        OPERATION_PROTOCOL_RESPONSE_UTF8_BYTES_V1,
    )
}

/// Execute one request-owned JSON operation with an out-of-band chemistry capability.
///
/// The protocol stays portable because the capability and any adapter location
/// never become protocol values. Existing non-chemistry operations intentionally
/// have identical behavior with every runtime.
pub(crate) fn execute_operation_with_runtime_v1<R: ChemistryRuntimeV1>(
    request_json: &str,
    runtime: &R,
) -> Result<OperationProtocolEnvelopeV1, OperationProtocolInputErrorV1> {
    // The public constant is the shared operation response budget for every
    // operation admitted below.
    execute_operation_with_runtime_and_shared_response_budget_v1(
        request_json,
        runtime,
        &UnavailableReactionResolverV2,
        OPERATION_PROTOCOL_RESPONSE_UTF8_BYTES_V1,
    )
}

#[cfg(test)]
pub(crate) fn execute_operation_with_runtime_and_smarts_response_limit_for_test<
    R: ChemistryRuntimeV1,
>(
    request_json: &str,
    runtime: &R,
    response_limit: usize,
) -> Result<OperationProtocolEnvelopeV1, OperationProtocolInputErrorV1> {
    execute_operation_with_runtime_and_shared_response_budget_v1(
        request_json,
        runtime,
        &UnavailableReactionResolverV2,
        response_limit,
    )
}

fn execute_operation_with_runtime_and_shared_response_budget_v1<R: ChemistryRuntimeV1>(
    request_json: &str,
    runtime: &R,
    resolver: &dyn ReactionResolver,
    shared_response_budget: usize,
) -> Result<OperationProtocolEnvelopeV1, OperationProtocolInputErrorV1> {
    let request = match admit_operation_request_v1(request_json)? {
        OperationProtocolAdmissionV1::Response(response) => return Ok(response),
        OperationProtocolAdmissionV1::Request(request) => request,
    };
    Ok(
        execute_admitted_operation_with_runtime_and_shared_response_budget_v1(
            request,
            runtime,
            resolver,
            shared_response_budget,
        ),
    )
}

/// Execute one already-admitted typed request with the ordinary local capability set.
///
/// This is the Rust-owned transport seam for adapters that already possess
/// immutable protocol facts. It applies the same response policy as JSON
/// execution without reconstructing the request through a wire format.
#[cfg(feature = "python-binding")]
pub(crate) fn execute_admitted_operation_v1(
    request: OperationProtocolRequestV1,
) -> OperationProtocolEnvelopeV1 {
    execute_admitted_operation_with_runtime_and_shared_response_budget_v1(
        request,
        &NoChemistryRuntimeV1,
        &UnavailableReactionResolverV2,
        OPERATION_PROTOCOL_RESPONSE_UTF8_BYTES_V1,
    )
}

fn execute_admitted_operation_with_runtime_and_shared_response_budget_v1<R: ChemistryRuntimeV1>(
    request: OperationProtocolRequestV1,
    runtime: &R,
    resolver: &dyn ReactionResolver,
    shared_response_budget: usize,
) -> OperationProtocolEnvelopeV1 {
    let operation_kind = request.operation.kind();
    let envelope =
        execute_admitted_operation(request.request_id, request.operation, runtime, resolver);
    admit_shared_response_budget_v1(envelope, operation_kind, shared_response_budget)
}

/// Result of the shared V1 envelope-admission stage.
pub(crate) enum OperationProtocolAdmissionV1 {
    /// One complete, schema-admitted operation ready for an execution context.
    Request(OperationProtocolRequestV1),
    /// One typed envelope refusal produced before an operation exists.
    Response(OperationProtocolEnvelopeV1),
}

/// Parse and admit the common V1 envelope before selecting an execution context.
pub(crate) fn admit_operation_request_v1(
    request_json: &str,
) -> Result<OperationProtocolAdmissionV1, OperationProtocolInputErrorV1> {
    ensure_request_json_budget(request_json, OPERATION_PROTOCOL_REQUEST_UTF8_BYTES_V1)?;
    let value = serde_json::from_str::<serde_json::Value>(request_json)?;
    let wire = match serde_json::from_value::<WireRequestEnvelopeV1>(value) {
        Ok(wire) => wire,
        Err(error) => {
            return Ok(OperationProtocolAdmissionV1::Response(error_response(
                None,
                None,
                OperationProtocolErrorCategoryV1::InvalidRequest,
                error,
            )));
        }
    };
    if wire.request_id.len() > MAX_REQUEST_ID_UTF8_BYTES_V1 {
        return Ok(OperationProtocolAdmissionV1::Response(error_response(
            None,
            None,
            OperationProtocolErrorCategoryV1::ResourceLimit,
            format!("request identifier exceeds the {MAX_REQUEST_ID_UTF8_BYTES_V1}-byte V1 limit"),
        )));
    }
    if wire.schema != OPERATION_PROTOCOL_REQUEST_SCHEMA_V1 {
        return Ok(OperationProtocolAdmissionV1::Response(error_response(
            Some(wire.request_id),
            None,
            OperationProtocolErrorCategoryV1::UnsupportedProtocolVersion,
            "unsupported protocol schema identifier",
        )));
    }
    let operation = match serde_json::from_value::<OperationProtocolOperationV1>(wire.operation) {
        Ok(operation) => operation,
        Err(error) => {
            return Ok(OperationProtocolAdmissionV1::Response(error_response(
                Some(wire.request_id),
                None,
                OperationProtocolErrorCategoryV1::InvalidRequest,
                error,
            )));
        }
    };
    Ok(OperationProtocolAdmissionV1::Request(
        OperationProtocolRequestV1 {
            schema: ProtocolRequestSchemaV1::V1,
            request_id: wire.request_id,
            operation,
        },
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireRequestEnvelopeV1 {
    schema: String,
    request_id: String,
    operation: serde_json::Value,
}

fn execute_admitted_operation<R: ChemistryRuntimeV1>(
    request_id: String,
    operation: OperationProtocolOperationV1,
    runtime: &R,
    resolver: &dyn ReactionResolver,
) -> OperationProtocolEnvelopeV1 {
    let kind = operation.kind();
    let result = match operation {
        OperationProtocolOperationV1::Inspect(request) => {
            execute_document_inspect(&request.document)
        }
        OperationProtocolOperationV1::Validate(request) => {
            execute_document_operation(&request.document, |document| {
                validate_cdml(document, request.level == ProtocolValidationLevelV1::Typed).map(
                    |report| OperationProtocolOutcomeV1::Validate {
                        level: request.level,
                        report,
                    },
                )
            })
        }
        OperationProtocolOperationV1::Rewrite(request) => {
            execute_document_operation(&request.document, |document| {
                let rewritten = rewrite_cdml(document)?;
                let report = verify_cdml_rewrite(document)?;
                Ok(OperationProtocolOutcomeV1::Rewrite {
                    document: rewritten,
                    report,
                })
            })
        }
        OperationProtocolOperationV1::RenderArtifact(request) => {
            execute_render_artifact(&request.document, request.format)
        }
        OperationProtocolOperationV1::ChemistryConvert(request) => {
            execute_chemistry_convert(request, runtime)
        }
        OperationProtocolOperationV1::InspectInterchangeGraph(request) =>
            inspect_interchange_graph_v1::execute_inspect_interchange_graph(request, runtime),
        OperationProtocolOperationV1::GenerateCoordinates(request) => {
            execute_generate_coordinates(&request.document, runtime)
        }
        OperationProtocolOperationV1::PresentationAuthor(request) => {
            execute_presentation_author(request)
        }
        OperationProtocolOperationV1::CatalogList(request) => execute_catalog_list(request),
        OperationProtocolOperationV1::CatalogInsert(request) => execute_catalog_insert(request),
        OperationProtocolOperationV1::ReactionCreate(request) => execute_reaction_create(request),
        OperationProtocolOperationV1::ReactionList(request) => execute_reaction_list(request),
        OperationProtocolOperationV1::ReactionObserve(request) => {
            execute_reaction_observe(request, false)
        }
        OperationProtocolOperationV1::ReactionSelect(request) => {
            execute_reaction_observe(request, true)
        }
        OperationProtocolOperationV1::ReactionPatchMembership(request) => {
            execute_reaction_patch(request)
        }
        OperationProtocolOperationV1::ReactionDeleteDefinition(request) => {
            execute_reaction_delete(request)
        }
        OperationProtocolOperationV1::ReactionValidate(request) => {
            execution_reaction_animation::execute_reaction_validate(request, runtime, resolver)
        }
        OperationProtocolOperationV1::ReactionInspect(request) => {
            execution_reaction_animation::execute_reaction_inspect(request, runtime, resolver)
        }
        OperationProtocolOperationV1::DocumentMoleculeReport(request) => {
            execute_document_molecule_report(request, runtime)
        }
        OperationProtocolOperationV1::DocumentMoleculeDiagnostics(request) => {
            execute_document_molecule_diagnostics(request)
        }
        OperationProtocolOperationV1::DocumentSmartsQuery(request) => {
            execute_document_smarts_query(request, runtime)
        }
        OperationProtocolOperationV1::DocumentAtomOxidationObserve(request) => {
            execute_document_atom_oxidation_observe(request)
        }
        OperationProtocolOperationV1::DocumentMoleculeHydrogenMaterialize(request) => {
            execute_document_molecule_hydrogen_materialize(request)
        }
        OperationProtocolOperationV1::DocumentCompactGroupMaterialize(request) => {
            super::document_compact_group_materialization_v1::execute_document_compact_group_materialize(
                request,
            )
        }
        OperationProtocolOperationV1::DocumentCompactGroupAttach(request) => {
            super::document_compact_group_attachment_v1::execute_document_compact_group_attach(
                request,
            )
        }
        OperationProtocolOperationV1::DocumentMoleculeInterchangeImport(request) => {
            return execute_document_molecule_interchange_import_envelope(
                &request_id,
                request,
                runtime,
            );
        }
		OperationProtocolOperationV1::DocumentMoleculeExport(request) => {
			document_molecule_export_v1::execute_document_molecule_export(request, runtime)
		}
    };
    match result {
        Ok(outcome) => {
            OperationProtocolEnvelopeV1::Success(Box::new(OperationProtocolResponseV1 {
                schema: ProtocolResponseSchemaV1::V1,
                request_id,
                outcome,
            }))
        }
        Err(error) => operation_error_response(Some(request_id), Some(kind), error),
    }
}

pub(crate) fn admit_shared_response_budget_v1(
    envelope: OperationProtocolEnvelopeV1,
    operation: ProtocolOperationKindV1,
    shared_response_budget: usize,
) -> OperationProtocolEnvelopeV1 {
    if !uses_shared_response_budget_v1(operation) {
        return envelope;
    }
    if canonical_protocol_envelope_json_v1(&envelope)
        .is_ok_and(|bytes| bytes.len() <= shared_response_budget)
    {
        return envelope;
    }
    let request_id = match envelope {
        OperationProtocolEnvelopeV1::Success(response) => Some(response.request_id),
        OperationProtocolEnvelopeV1::Error(response) => response.request_id,
    };
    response_size_exceeded_error(request_id, operation)
}

/// Closed V1 admission policy for operations whose result volume is bounded.
///
/// The shared budget covers bounded observations and transition receipts.
/// Reaction inspection can return a complete state for every step, so it
/// also uses this envelope limit.
const fn uses_shared_response_budget_v1(operation: ProtocolOperationKindV1) -> bool {
    matches!(
        operation,
        ProtocolOperationKindV1::DocumentMoleculeReport
            | ProtocolOperationKindV1::DocumentMoleculeExport
            | ProtocolOperationKindV1::DocumentMoleculeDiagnostics
            | ProtocolOperationKindV1::DocumentSmartsQuery
            | ProtocolOperationKindV1::DocumentAtomOxidationObserve
            | ProtocolOperationKindV1::DocumentMoleculeHydrogenMaterialize
            | ProtocolOperationKindV1::DocumentCompactGroupMaterialize
            | ProtocolOperationKindV1::DocumentCompactGroupAttach
            | ProtocolOperationKindV1::InspectInterchangeGraph
            | ProtocolOperationKindV1::ReactionValidate
            | ProtocolOperationKindV1::ReactionInspect
    )
}

pub(crate) fn canonical_protocol_envelope_json_v1(
    envelope: &OperationProtocolEnvelopeV1,
) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(envelope)
}

/// Smallest accepted cap for the closed response-size refusal envelope.
///
/// Inspection profiles must reserve this allowance so an oversized successful
/// response can always be replaced by one complete typed refusal without
/// recursive output-limit handling.
pub(crate) const MINIMUM_RESPONSE_SIZE_EXCEEDED_ENVELOPE_BYTES_V1: usize = 512;

pub(crate) fn response_size_exceeded_envelope_v1(
    envelope: &OperationProtocolEnvelopeV1,
    operation: ProtocolOperationKindV1,
) -> OperationProtocolEnvelopeV1 {
    let request_id = match envelope {
        OperationProtocolEnvelopeV1::Success(response) => Some(response.request_id.clone()),
        OperationProtocolEnvelopeV1::Error(response) => response.request_id.clone(),
    };
    response_size_exceeded_error(request_id, operation)
}

fn response_size_exceeded_error(
    request_id: Option<String>,
    operation: ProtocolOperationKindV1,
) -> OperationProtocolEnvelopeV1 {
    if operation == ProtocolOperationKindV1::DocumentMoleculeExport {
        return operation_error_response(
            request_id,
            Some(operation),
            ExecutionFailureV1::document_molecule_export_refusal(DocumentMoleculeExportRefusalV1 {
                category: ProtocolDocumentMoleculeExportCategoryV1::OutputLimitExceeded,
                recovery: ProtocolDocumentMoleculeExportRecoveryV1::SelectSmallerRoot,
            }),
        );
    }
    OperationProtocolEnvelopeV1::Error(OperationProtocolErrorResponseV1 {
        schema: ProtocolErrorSchemaV1::V1,
        request_id,
        error: OperationProtocolErrorV1 {
            category: OperationProtocolErrorCategoryV1::ResourceLimit,
            operation: Some(operation),
            message: "response_size_exceeded".to_owned(),
            resource_limit: Some(ProtocolResourceLimitRefusalV1 {
                reason: ProtocolResourceLimitReasonV1::ResponseSizeExceeded,
                recovery: ProtocolResourceLimitRecoveryV1::ReduceRequestedResult,
            }),
            presentation_author_refusal: None,
            catalog_placement_refusal: None,
            reaction_refusal: None,
            compact_group_materialization_refusal: None,
            compact_group_attachment_refusal: None,
            document_molecule_export_refusal: None,
        },
    })
}

pub(crate) fn ensure_request_json_budget(
    request_json: &str,
    limit: usize,
) -> Result<(), OperationProtocolInputErrorV1> {
    let observed = request_json.len();
    if observed > limit {
        return Err(OperationProtocolInputErrorV1::ResourceLimit { limit, observed });
    }
    Ok(())
}

fn error_response(
    request_id: Option<String>,
    operation: Option<ProtocolOperationKindV1>,
    category: OperationProtocolErrorCategoryV1,
    message: impl ToString,
) -> OperationProtocolEnvelopeV1 {
    OperationProtocolEnvelopeV1::Error(OperationProtocolErrorResponseV1 {
        schema: ProtocolErrorSchemaV1::V1,
        request_id,
        error: OperationProtocolErrorV1 {
            category,
            operation,
            message: message.to_string(),
            resource_limit: None,
            presentation_author_refusal: None,
            catalog_placement_refusal: None,
            reaction_refusal: None,
            compact_group_materialization_refusal: None,
            compact_group_attachment_refusal: None,
            document_molecule_export_refusal: None,
        },
    })
}

pub(crate) fn operation_error_response(
    request_id: Option<String>,
    operation: Option<ProtocolOperationKindV1>,
    failure: ExecutionFailureV1,
) -> OperationProtocolEnvelopeV1 {
    OperationProtocolEnvelopeV1::Error(OperationProtocolErrorResponseV1 {
        schema: ProtocolErrorSchemaV1::V1,
        request_id,
        error: OperationProtocolErrorV1 {
            category: failure.category,
            operation,
            message: failure.message,
            resource_limit: failure.resource_limit,
            presentation_author_refusal: failure.presentation_author_refusal,
            catalog_placement_refusal: failure.catalog_placement_refusal,
            reaction_refusal: failure.reaction_refusal,
            compact_group_materialization_refusal: failure.compact_group_materialization_refusal,
            compact_group_attachment_refusal: failure.compact_group_attachment_refusal,
            document_molecule_export_refusal: failure.document_molecule_export_refusal,
        },
    })
}
