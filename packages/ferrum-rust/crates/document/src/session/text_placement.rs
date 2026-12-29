use super::{
    AdmittedSessionTransitionRefusal, DocumentSession, PreparedSessionTransition, RevisionState,
};
use crate::{
    AuthoringCapabilityAccessErrorV1, AuthoringCapabilityIssuerV1, DocumentFenceV1,
    TextPlacementContent, TextPlacementError, TextPlacementGesture,
    derive_document_render_observation_from_accepted_operation_v2,
};
use ferrum_render::DocumentTextRenderV1;

/// Opaque renderer-admitted candidate for one authored Text root.
pub struct PendingTextPlacement {
    issuer: AuthoringCapabilityIssuerV1,
    gesture: TextPlacementGesture,
    transition: PreparedSessionTransition,
    document_object_id: crate::DocumentObjectIdV1,
    overlay: DocumentTextRenderV1,
}

impl PendingTextPlacement {
    /// Return the document object identity reserved for the candidate Text root.
    #[must_use]
    pub fn document_object_id(&self) -> &crate::DocumentObjectIdV1 {
        &self.document_object_id
    }
    /// Borrow the renderer output for previewing the candidate Text root.
    #[must_use]
    pub fn overlay(&self) -> &DocumentTextRenderV1 {
        &self.overlay
    }
    /// Report whether the exact gesture capability, fence, and anchor match this preparation.
    #[must_use]
    pub fn matches(&self, gesture: &TextPlacementGesture) -> bool {
        self.gesture.same_preparation_gesture(gesture)
    }
}

pub(super) fn prepare(
    session: &mut DocumentSession,
    gesture: &TextPlacementGesture,
    content: TextPlacementContent,
) -> Result<PendingTextPlacement, TextPlacementError> {
    if !gesture
        .capability
        .belongs_to(&session.authoring_capability_issuer)
    {
        return Err(TextPlacementError::ForeignSession);
    }
    require_fence(session, gesture.fence)?;
    let (identifier, effects) = session
        .reserve_generated_ids_for_transition_v1(|sequences, indexed| {
            sequences.reserve_presentation(indexed)
        })
        .map_err(|_| TextPlacementError::SessionConflict)?;
    let document = session
        .current_document()
        .with_insert_authored_text(
            &identifier,
            gesture.anchor,
            content.runs(),
            content.font_size(),
            content.color(),
        )
        .map_err(|_| TextPlacementError::SessionConflict)?;
    let document_object_id = document
        .document_object_id_for_source_id_v1(&identifier)
        .map_err(|_| TextPlacementError::SessionConflict)?
        .ok_or(TextPlacementError::SessionConflict)?;
    let revision = session
        .next_revision()
        .ok_or(TextPlacementError::SessionConflict)?;
    let candidate = RevisionState::from_document(revision, document)
        .map_err(|_| TextPlacementError::SessionConflict)?;
    let snapshot = candidate.snapshot(!session.saved_baseline.is_current(&candidate));
    let observation = super::SessionDocumentObservationV1::from_snapshot_with_profile(
        snapshot,
        session.depiction_profile,
    )
    .map_err(|_| TextPlacementError::SessionConflict)?;
    let render = derive_document_render_observation_from_accepted_operation_v2(&observation)
        .map_err(|_| TextPlacementError::RenderPreparation)?;
    let overlay = render
        .resolved()
        .text_renders()
        .iter()
        .find(|value| value.target().document_object_id() == &document_object_id)
        .cloned()
        .ok_or(TextPlacementError::UnrenderableStandard)?;
    let transition = session
        .prepare_changed_session_transition(
            gesture.fence.revision(),
            gesture.fence.digest(),
            candidate,
            effects,
        )
        .map_err(map_prepare_error)?;
    Ok(PendingTextPlacement {
        issuer: session.authoring_capability_issuer.clone(),
        gesture: gesture.clone(),
        transition,
        document_object_id,
        overlay,
    })
}

pub(super) fn commit(
    session: &mut DocumentSession,
    pending: &mut PendingTextPlacement,
) -> Result<crate::CommittedTextPlacement, TextPlacementError> {
    if pending.transition.is_consumed() {
        return Err(TextPlacementError::Consumed);
    }
    if !pending
        .issuer
        .same_issuer(&session.authoring_capability_issuer)
        || !pending
            .gesture
            .capability
            .belongs_to(&session.authoring_capability_issuer)
    {
        return Err(TextPlacementError::ForeignSession);
    }
    let claim = pending
        .gesture
        .capability
        .claim_for_commit(&session.authoring_capability_issuer)
        .map_err(|error| match error {
            AuthoringCapabilityAccessErrorV1::ForeignSession => TextPlacementError::ForeignSession,
            AuthoringCapabilityAccessErrorV1::Consumed => TextPlacementError::Consumed,
        })?;
    let result = session
        .commit_session_operation_transition(&mut pending.transition)
        .map_err(map_commit_error)?;
    claim.consume();
    Ok(crate::CommittedTextPlacement::new(
        pending.document_object_id.clone(),
        result,
    ))
}

fn map_prepare_error(error: super::DocumentSessionError) -> TextPlacementError {
    match error {
        super::DocumentSessionError::RendererAdmission => TextPlacementError::RenderPreparation,
        _ => TextPlacementError::SessionConflict,
    }
}

fn map_commit_error(error: AdmittedSessionTransitionRefusal) -> TextPlacementError {
    match error {
        AdmittedSessionTransitionRefusal::ForeignSession => TextPlacementError::ForeignSession,
        AdmittedSessionTransitionRefusal::Consumed => TextPlacementError::Consumed,
        AdmittedSessionTransitionRefusal::StaleSnapshot => TextPlacementError::StaleSnapshot,
        AdmittedSessionTransitionRefusal::RendererAdmission => {
            TextPlacementError::RenderPreparation
        }
        AdmittedSessionTransitionRefusal::ProvisionalCapability => {
            TextPlacementError::SessionConflict
        }
    }
}

fn require_fence(
    session: &DocumentSession,
    fence: DocumentFenceV1,
) -> Result<(), TextPlacementError> {
    if session.current_revision() != fence.revision() || session.current_digest() != fence.digest()
    {
        Err(TextPlacementError::StaleSnapshot)
    } else {
        Ok(())
    }
}
