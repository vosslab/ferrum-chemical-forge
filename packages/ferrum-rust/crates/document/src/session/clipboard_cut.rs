//! Authenticated clipboard Cut through the generic admitted transition boundary.

use crate::{DocumentClipboardCutErrorV1, DocumentClipboardCutPlanV1};

use super::{
    AdmittedSessionTransitionRefusal, DocumentSession, DocumentSessionError, RevisionState,
    SessionOperationResult, SessionTransitionEffects,
};

impl DocumentSession {
    /// Apply one exact immutable Cut plan as one renderer-admitted history transition.
    pub fn cut_document_clipboard_v1(
        &mut self,
        expected_revision: u64,
        expected_digest: &[u8; 32],
        plan: &DocumentClipboardCutPlanV1,
    ) -> Result<SessionOperationResult, DocumentSessionError> {
        self.require_current(expected_revision)?;
        let current = self.current_state();
        if current.digest() != expected_digest {
            return Err(DocumentClipboardCutErrorV1::DigestMismatch.into());
        }
        if plan.source_revision() != expected_revision || plan.source_digest() != current.digest() {
            return Err(DocumentClipboardCutErrorV1::PlanProvenanceMismatch.into());
        }
        let source_revision = current.revision();
        let source_digest = *current.digest();
        let revision = current
            .next_revision()
            .ok_or(DocumentSessionError::RevisionExhausted)?;
        let candidate =
            super::super::clipboard_cut_v1::compose_document_clipboard_cut_candidate_v1(
                current.document(),
                plan,
            )?;
        let state = RevisionState::from_document(revision, candidate)
            .map_err(DocumentSessionError::Load)?;
        let mut transition = self.prepare_changed_session_transition(
            source_revision,
            source_digest,
            state,
            SessionTransitionEffects::none(),
        )?;
        self.commit_session_operation_transition(&mut transition)
            .map_err(|refusal| map_transition_refusal(self, expected_revision, refusal))
    }
}

fn map_transition_refusal(
    session: &DocumentSession,
    expected_revision: u64,
    refusal: AdmittedSessionTransitionRefusal,
) -> DocumentSessionError {
    match refusal {
        AdmittedSessionTransitionRefusal::ForeignSession => {
            DocumentSessionError::PreparedOperationForeignSession
        }
        AdmittedSessionTransitionRefusal::Consumed
        | AdmittedSessionTransitionRefusal::ProvisionalCapability => {
            DocumentSessionError::PreparedOperationConsumed
        }
        AdmittedSessionTransitionRefusal::StaleSnapshot => DocumentSessionError::RevisionConflict {
            expected: expected_revision,
            actual: session.current_revision(),
        },
        AdmittedSessionTransitionRefusal::RendererAdmission => {
            DocumentSessionError::RendererAdmission
        }
    }
}
