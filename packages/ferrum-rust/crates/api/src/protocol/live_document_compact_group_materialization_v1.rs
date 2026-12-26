//! Compact-group target admission, transition execution, and receipt assembly.

use ferrum_document::{
    DocumentObjectIdV1, DocumentSession, SessionOperationOutcomeV1, SessionOperationResultV1,
};
use serde::Deserialize;

use super::document_compact_group_materialization_v1::{
    CompactGroupMaterializationOutcomePartsV1, compact_group_materialization_outcome,
    compact_refusal, execute_document_compact_group_materialize_transition_on_session,
};
use super::document_request_parse_v1::parse_sha256_hex;
use super::execution::{
    ExecutionFailureV1, admit_shared_response_budget_v1, hex_digest, operation_error_response,
};
use super::{
    LiveDocumentOperationReceiptV1, OPERATION_PROTOCOL_RESPONSE_UTF8_BYTES_V1,
    OperationProtocolEnvelopeV1, OperationProtocolInputErrorV1, OperationProtocolResponseV1,
    ProtocolCompactGroupMaterializationCategoryV1, ProtocolCompactGroupMaterializationRecoveryV1,
    ProtocolOperationKindV1, ProtocolRequestSchemaV1, ProtocolResponseSchemaV1,
    internal_input_error, receipt_from_parts,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MaterializationEnvelope {
    #[serde(rename = "schema")]
    _schema: ProtocolRequestSchemaV1,
    request_id: String,
    operation: MaterializationRequest,
}

#[derive(Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
enum MaterializationRequest {
    #[serde(rename = "document.compact-group.materialize.v1")]
    Materialize {
        expected_revision: u64,
        expected_digest_hex: String,
        molecule_object_id: String,
        compact_group_object_id: String,
    },
}

pub(super) fn execute_materialization(
    session: &mut DocumentSession,
    request_json: &str,
) -> Result<LiveDocumentOperationReceiptV1, OperationProtocolInputErrorV1> {
    let request: MaterializationEnvelope =
        serde_json::from_str(request_json).map_err(OperationProtocolInputErrorV1::InvalidJson)?;
    let MaterializationRequest::Materialize {
        expected_revision,
        expected_digest_hex,
        molecule_object_id,
        compact_group_object_id,
    } = request.operation;
    let source = session.snapshot().map_err(internal_input_error)?;
    let kind = ProtocolOperationKindV1::DocumentCompactGroupMaterialize;
    let request_id = request.request_id;
    let (envelope, mutation_result) = match parse_targets(
        expected_revision,
        &expected_digest_hex,
        &molecule_object_id,
        &compact_group_object_id,
    ) {
        Ok(document_request) => {
            match execute_document_compact_group_materialize_transition_on_session(
                session,
                document_request,
            ) {
                Ok(result) => materialized_response(
                    session,
                    result,
                    request_id,
                    expected_revision,
                    expected_digest_hex,
                    molecule_object_id,
                    compact_group_object_id,
                )?,
                Err(error) => (
                    operation_error_response(Some(request_id), Some(kind), error),
                    None,
                ),
            }
        }
        Err(error) => (
            operation_error_response(Some(request_id), Some(kind), error),
            None,
        ),
    };
    let envelope =
        admit_shared_response_budget_v1(envelope, kind, OPERATION_PROTOCOL_RESPONSE_UTF8_BYTES_V1);
    receipt_from_parts(
        source.revision(),
        *source.digest(),
        envelope,
        mutation_result,
    )
}

fn materialized_response(
    session: &DocumentSession,
    result: SessionOperationResultV1,
    request_id: String,
    expected_revision: u64,
    expected_digest_hex: String,
    molecule_object_id: String,
    compact_group_object_id: String,
) -> Result<
    (
        OperationProtocolEnvelopeV1,
        Option<SessionOperationResultV1>,
    ),
    OperationProtocolInputErrorV1,
> {
    let SessionOperationOutcomeV1::CompactGroupMaterializedV1(materialization) = result.outcome()
    else {
        return Err(internal_input_error(
            "generic compact-group transition returned an unexpected outcome",
        ));
    };
    let snapshot = session.snapshot().map_err(internal_input_error)?;
    let outcome =
        compact_group_materialization_outcome(CompactGroupMaterializationOutcomePartsV1 {
            source_revision: expected_revision,
            source_digest_hex: expected_digest_hex,
            molecule_id: molecule_object_id,
            compact_group_id: compact_group_object_id,
            replacement_focus_atom_id: materialization.focus_atom_id().as_str().to_owned(),
            document: snapshot.cdml().to_owned(),
            document_revision: snapshot.revision(),
            document_digest_hex: hex_digest(snapshot.digest()),
        });
    Ok((
        OperationProtocolEnvelopeV1::Success(Box::new(OperationProtocolResponseV1 {
            schema: ProtocolResponseSchemaV1::V1,
            request_id,
            outcome,
        })),
        Some(result),
    ))
}

fn parse_targets(
    expected_revision: u64,
    expected_digest_hex: &str,
    molecule_object_id: &str,
    compact_group_object_id: &str,
) -> Result<ferrum_document::DocumentCompactGroupMaterializationRequestV1, ExecutionFailureV1> {
    let molecule_object_id = DocumentObjectIdV1::parse(molecule_object_id).map_err(|_| {
        compact_refusal(
            ProtocolCompactGroupMaterializationCategoryV1::UnknownOrForeignTarget,
            ProtocolCompactGroupMaterializationRecoveryV1::CorrectTarget,
        )
    })?;
    let compact_group_object_id =
        DocumentObjectIdV1::parse(compact_group_object_id).map_err(|_| {
            compact_refusal(
                ProtocolCompactGroupMaterializationCategoryV1::UnknownOrForeignTarget,
                ProtocolCompactGroupMaterializationRecoveryV1::CorrectTarget,
            )
        })?;
    let expected_digest = parse_sha256_hex(expected_digest_hex)?;
    Ok(
        ferrum_document::DocumentCompactGroupMaterializationRequestV1::new(
            expected_revision,
            expected_digest,
            molecule_object_id,
            compact_group_object_id,
        ),
    )
}
