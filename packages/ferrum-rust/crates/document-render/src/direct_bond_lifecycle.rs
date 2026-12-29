//! Interaction facade for document-owned direct-bond admission.

use ferrum_document::{
    AuthoringCapabilityV1, DirectBondAdmissionRefusalV1, DirectBondEndpointIntent,
    DirectBondGestureErrorV1, DirectBondSnapPolicyV1, DocumentBondPresentationV1, DocumentFenceV1,
    DocumentSession, SessionOperation, SessionOperationTransitionRequest, TransitionAuthorization,
};

#[derive(Debug)]
pub(crate) struct DirectBondLifecycleGesture {
    pub(crate) capability: AuthoringCapabilityV1,
    fence: DocumentFenceV1,
    start: DirectBondEndpointIntent,
    presentation: DocumentBondPresentationV1,
    new_atom_element: String,
    snap: DirectBondSnapPolicyV1,
}

pub(crate) fn begin_direct_bond_lifecycle(
    session: &DocumentSession,
    fence: DocumentFenceV1,
    start: DirectBondEndpointIntent,
    presentation: DocumentBondPresentationV1,
    new_atom_element: String,
    snap: DirectBondSnapPolicyV1,
) -> Result<DirectBondLifecycleGesture, DirectBondGestureErrorV1> {
    Ok(DirectBondLifecycleGesture {
        capability: session.issue_authoring_capability_v1(),
        fence,
        start,
        presentation,
        new_atom_element,
        snap,
    })
}

pub(crate) fn resolve_direct_bond_lifecycle_end(
    gesture: DirectBondLifecycleGesture,
    end: DirectBondEndpointIntent,
) -> Result<SessionOperationTransitionRequest, DirectBondAdmissionRefusalV1> {
    let DirectBondLifecycleGesture {
        capability,
        fence,
        start,
        presentation,
        new_atom_element,
        snap,
    } = gesture;
    let operation = SessionOperation::CreateDirectBond(ferrum_document::CreateDirectBond::new(
        fence,
        start,
        end,
        presentation,
        new_atom_element,
        snap,
    )?);
    Ok(SessionOperationTransitionRequest::new(
        fence.revision(),
        operation,
        TransitionAuthorization::authoring_capability(capability),
    ))
}
