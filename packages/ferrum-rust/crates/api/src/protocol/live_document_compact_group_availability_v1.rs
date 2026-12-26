//! Read-only compact-group materialization availability facts.

use ferrum_document::{
    DocumentCompactGroupMaterializationRefusalV1, DocumentObjectIdV1, DocumentSession,
    DocumentSessionError, SessionOperation, SessionOperationError,
    SessionOperationTransitionRequestV1, SessionOperationV1, TransitionAuthorizationV1,
};
use serde::{Deserialize, Serialize};

use super::execution::hex_digest;
use super::{OperationProtocolInputErrorV1, internal_input_error};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AvailabilityRequest {
    expected_revision: u64,
    expected_digest_hex: String,
    molecule_object_id: String,
    compact_group_object_id: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Availability {
    Eligible,
    StaleDocumentFence,
    UnknownOrForeignTarget,
    IneligibleTarget,
    RendererPreparationRefused,
    InvalidDocumentState,
}

#[derive(Serialize)]
struct AvailabilityResponse {
    schema: &'static str,
    document_fence: AvailabilityFence,
    molecule_object_id: String,
    compact_group_object_id: String,
    availability: Availability,
}

#[derive(Serialize)]
struct AvailabilityFence {
    expected_revision: u64,
    expected_digest_hex: String,
}

pub(super) fn query_availability_response_json(
    session: &mut DocumentSession,
    request_json: &str,
) -> Result<String, OperationProtocolInputErrorV1> {
    let request: AvailabilityRequest =
        serde_json::from_str(request_json).map_err(OperationProtocolInputErrorV1::InvalidJson)?;
    let availability = availability(session, &request);
    let response = AvailabilityResponse {
        schema: "ferrum-live-document-compact-group-materialization-availability-v1",
        document_fence: AvailabilityFence {
            expected_revision: request.expected_revision,
            expected_digest_hex: request.expected_digest_hex,
        },
        molecule_object_id: request.molecule_object_id,
        compact_group_object_id: request.compact_group_object_id,
        availability,
    };
    serde_json::to_string(&response).map_err(internal_input_error)
}

fn availability(session: &mut DocumentSession, request: &AvailabilityRequest) -> Availability {
    let snapshot = match session.snapshot() {
        Ok(snapshot) => snapshot,
        Err(_) => return Availability::InvalidDocumentState,
    };
    if request.expected_revision != snapshot.revision()
        || request.expected_digest_hex != hex_digest(snapshot.digest())
    {
        return Availability::StaleDocumentFence;
    }
    let molecule_object_id = match DocumentObjectIdV1::parse(&request.molecule_object_id) {
        Ok(value) => value,
        Err(_) => return Availability::UnknownOrForeignTarget,
    };
    let compact_group_object_id = match DocumentObjectIdV1::parse(&request.compact_group_object_id)
    {
        Ok(value) => value,
        Err(_) => return Availability::UnknownOrForeignTarget,
    };
    let observation = match session.observe(snapshot.revision()) {
        Ok(observation) => observation,
        Err(_) => return Availability::InvalidDocumentState,
    };
    let target_is_owned_by_molecule = observation
        .projection()
        .molecules()
        .iter()
        .find(|molecule| molecule.document_object_id() == &molecule_object_id)
        .is_some_and(|molecule| {
            molecule
                .compact_groups()
                .iter()
                .any(|compact_group| compact_group.document_object_id() == &compact_group_object_id)
        });
    if !target_is_owned_by_molecule {
        return Availability::UnknownOrForeignTarget;
    }
    let transition = SessionOperationTransitionRequestV1::new(
        request.expected_revision,
        SessionOperation::V1(SessionOperationV1::MaterializeCompactGroupV1(
            ferrum_document::DocumentCompactGroupMaterializationRequestV1::new(
                request.expected_revision,
                *snapshot.digest(),
                molecule_object_id,
                compact_group_object_id,
            ),
        )),
        TransitionAuthorizationV1::none(),
    );
    match session.prepare_session_operation_transition_v1(transition) {
        Ok(_) => Availability::Eligible,
        Err(error) => availability_from_prepare_error(error),
    }
}

fn availability_from_prepare_error(error: DocumentSessionError) -> Availability {
    match error {
        DocumentSessionError::RevisionConflict { .. }
        | DocumentSessionError::Operation(SessionOperationError::CompactGroupMaterialization(
            DocumentCompactGroupMaterializationRefusalV1::StaleObservation
            | DocumentCompactGroupMaterializationRefusalV1::DigestMismatch,
        )) => Availability::StaleDocumentFence,
        DocumentSessionError::Operation(SessionOperationError::CompactGroupMaterialization(
            DocumentCompactGroupMaterializationRefusalV1::RendererAdmission,
        ))
        | DocumentSessionError::RendererAdmission => Availability::RendererPreparationRefused,
        DocumentSessionError::Operation(SessionOperationError::CompactGroupMaterialization(
            DocumentCompactGroupMaterializationRefusalV1::InvalidTarget
            | DocumentCompactGroupMaterializationRefusalV1::UnsupportedRecipe
            | DocumentCompactGroupMaterializationRefusalV1::InvalidTopology
            | DocumentCompactGroupMaterializationRefusalV1::InvalidCandidate,
        )) => Availability::IneligibleTarget,
        _ => Availability::InvalidDocumentState,
    }
}
