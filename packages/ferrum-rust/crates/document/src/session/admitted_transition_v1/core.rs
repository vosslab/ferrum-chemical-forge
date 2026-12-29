use super::types::{
    AdmittedSessionTransitionRefusal, ChangedSessionTransitionCommitRequest,
    ChangedSessionTransitionRequest, ChangedTransitionCommit, HistoryNavigationDirection,
    PreparedNoChangeSessionTransition, PreparedSessionTransition, PreparedSessionTransitionKind,
    SessionOperationOutcomeStaging, SessionOperationTransitionRequest,
    SessionTransitionEffectCompositionRefusal, SessionTransitionEffects, TransitionAuthorization,
    TransitionAuthorizationRefusal,
};
use crate::session::{
    DocumentSession, DocumentSessionError, RevisionState, SessionOperation, SessionOperationResult,
};
use crate::session_operation::SessionOperationOutcome;
use crate::{AuthoringCapabilityAccessErrorV1, IndexedDocument};

#[path = "changed_preparation.rs"]
mod changed_preparation;
#[path = "operation_preparation.rs"]
mod operation_preparation;
#[path = "outcome.rs"]
mod outcome;

impl DocumentSession {
    /// Read the retained revision state without exposing timeline navigation.
    #[must_use]
    pub(crate) fn current_state(&self) -> &RevisionState {
        self.admitted_history.current()
    }

    /// Read the current typed document without granting mutation authority.
    #[must_use]
    pub(crate) fn current_document(&self) -> &super::super::TypedDocument {
        self.current_state().document()
    }

    /// Read the current indexed document without exposing a mutable timeline.
    #[must_use]
    pub(crate) fn current_index(&self) -> &IndexedDocument {
        self.current_document().indexed()
    }

    /// Read the authoritative current revision.
    #[must_use]
    pub(crate) fn current_revision(&self) -> u64 {
        self.current_state().revision()
    }

    /// Read the authoritative digest for the current state.
    #[must_use]
    pub(crate) fn current_digest(&self) -> [u8; 32] {
        *self.current_state().digest()
    }

    /// Read the next monotonic revision if the sequence has capacity.
    #[must_use]
    pub(crate) fn next_revision(&self) -> Option<u64> {
        self.current_state().next_revision()
    }

    pub(in crate::session) fn has_undo_history(&self) -> bool {
        self.admitted_history.undo_target().is_some()
    }

    pub(in crate::session) fn has_redo_history(&self) -> bool {
        self.admitted_history.redo_target().is_some()
    }

    /// Issue one source-document provisional token as a deferred transition effect.
    ///
    /// The token remains document-owned and is consumed only when the matching
    /// renderer-admitted transition commits. Route modules cannot mutate the
    /// retained document to issue tokens directly.
    pub(in crate::session) fn issue_transition_provisional_token_effect(
        &mut self,
    ) -> Result<SessionTransitionEffects, DocumentSessionError> {
        let token = super::super::prepared::issue_prepared_token(
            self.admitted_history.current_mut().document_mut(),
        )?;
        Ok(SessionTransitionEffects::none().consuming_provisional_token(token))
    }

    /// Combine complementary deferred effects for one admitted transition.
    ///
    /// The core owns effect-slot conflict detection so routes cannot silently
    /// overwrite token consumption or generated-ID installation behavior.
    pub(in crate::session) fn compose_transition_effects(
        primary: SessionTransitionEffects,
        extension: SessionTransitionEffects,
    ) -> Result<SessionTransitionEffects, SessionTransitionEffectCompositionRefusal> {
        primary.compose(extension)
    }

    #[cfg(test)]
    pub(in crate::session) fn set_current_revision_for_test(&mut self, revision: u64) {
        self.admitted_history
            .set_current_revision_for_test(revision);
    }

    /// Cancel one opaque transition without changing document state or effects.
    ///
    /// Cancellation is issuer-bound and one-use. It consumes the prospective
    /// state, renderer proof, and deferred effects without installing them.
    /// A foreign session cannot invalidate the owner's pending transition.
    pub fn cancel_session_operation_transition(
        &mut self,
        prepared: &mut PreparedSessionTransition,
    ) -> Result<(), AdmittedSessionTransitionRefusal> {
        if !prepared
            .issuer
            .same_issuer(&self.authoring_capability_issuer_v1())
        {
            return Err(AdmittedSessionTransitionRefusal::ForeignSession);
        }
        if prepared.is_consumed() {
            return Err(AdmittedSessionTransitionRefusal::Consumed);
        }
        prepared.consume_terminal_authorization();
        match &mut prepared.kind {
            PreparedSessionTransitionKind::NoChange(no_change) => {
                debug_assert!(no_change.result.is_none());
            }
            PreparedSessionTransitionKind::Changed(changed) => {
                let _ = changed.state.take();
                let _ = changed.result.take();
            }
        }
        Ok(())
    }

    /// Prepare one no-change generic transition with committed operation facts.
    pub(in crate::session) fn prepare_no_change_session_transition_with_outcome(
        &self,
        expected_revision: u64,
        outcome: SessionOperationOutcome,
    ) -> Result<PreparedSessionTransition, DocumentSessionError> {
        self.require_current(expected_revision)?;
        let current = self.admitted_history.current();
        Ok(PreparedSessionTransition {
            issuer: self.authoring_capability_issuer_v1(),
            source_revision: current.revision(),
            source_digest: *current.digest(),
            kind: PreparedSessionTransitionKind::NoChange(Box::new(
                PreparedNoChangeSessionTransition {
                    result: Some(self.operation_result()?.with_outcome(outcome)),
                },
            )),
        })
    }

    /// Prepare one renderer-admitted typed session operation without changing history.
    pub fn prepare_session_operation_transition(
        &mut self,
        request: SessionOperationTransitionRequest,
    ) -> Result<PreparedSessionTransition, DocumentSessionError> {
        self.prepare_session_operation_transition_request(request)
    }

    /// Verify and atomically commit one opaque renderer-admitted session transition.
    pub fn commit_session_operation_transition(
        &mut self,
        prepared: &mut PreparedSessionTransition,
    ) -> Result<SessionOperationResult, AdmittedSessionTransitionRefusal> {
        if !prepared
            .issuer
            .same_issuer(&self.authoring_capability_issuer_v1())
        {
            return Err(AdmittedSessionTransitionRefusal::ForeignSession);
        }
        if prepared.is_consumed() {
            return Err(AdmittedSessionTransitionRefusal::Consumed);
        }
        if self.admitted_history.current().revision() != prepared.source_revision
            || *self.admitted_history.current().digest() != prepared.source_digest
        {
            return Err(AdmittedSessionTransitionRefusal::StaleSnapshot);
        }
        match &mut prepared.kind {
            PreparedSessionTransitionKind::NoChange(no_change) => Ok(no_change
                .result
                .take()
                .expect("the consumed check established the no-change result invariant")),
            PreparedSessionTransitionKind::Changed(changed) => {
                let source_observation = self
                    .document_observation()
                    .map_err(|_| AdmittedSessionTransitionRefusal::RendererAdmission)?;
                changed
                    .renderer_admission
                    .verify(&source_observation, &changed.observation)
                    .map_err(|_| AdmittedSessionTransitionRefusal::RendererAdmission)?;
                changed
                    .effects
                    .verify_provisional_token(self)
                    .map_err(|_| AdmittedSessionTransitionRefusal::ProvisionalCapability)?;
                // No fallible work follows authorization settlement. The
                // immutable transition was fully revalidated above, so the
                // remaining state moves are infallible finalization.
                changed.consume_authorization_claim();
                match changed.commit {
                    ChangedTransitionCommit::Append => {
                        changed.effects.consume_provisional_token(self);
                        let state = changed
                            .state
                            .take()
                            .expect("the consumed check established the changed state invariant");
                        let result = changed
                            .result
                            .take()
                            .expect("the consumed check established the changed result invariant");
                        self.admitted_history.append(state);
                        changed.effects.install_generated_ids(self);
                        Ok(result.with_outcome(outcome::take_operation_outcome(changed)))
                    }
                    ChangedTransitionCommit::Navigate(direction) => {
                        changed.effects.consume_provisional_token(self);
                        let state = changed
                            .state
                            .take()
                            .expect("the consumed check established the changed state invariant");
                        let result = changed
                            .result
                            .take()
                            .expect("the consumed check established the changed result invariant");
                        match direction {
                            HistoryNavigationDirection::Undo => self.admitted_history.move_undo(),
                            HistoryNavigationDirection::Redo => self.admitted_history.move_redo(),
                        }
                        self.admitted_history.replace_current(state);
                        changed.effects.install_generated_ids(self);
                        Ok(result.with_outcome(outcome::take_operation_outcome(changed)))
                    }
                }
            }
        }
    }

    /// Execute one typed operation through the renderer-admitted transition boundary.
    pub fn apply_document_operation(
        &mut self,
        expected_revision: u64,
        operation: SessionOperation,
    ) -> Result<SessionOperationResult, DocumentSessionError> {
        // Closed primitive operations are declarative and session-neutral.  The
        // session therefore issues their one-shot authority at this public
        // boundary, while gesture routes continue to supply their own receipt.
        let authorization = match &operation {
            SessionOperation::CreateAtom(_) | SessionOperation::CreateBond(_) => {
                TransitionAuthorization::authoring_capability(
                    self.authoring_capability_issuer_v1().issue(),
                )
            }
            _ => TransitionAuthorization::None,
        };
        let mut prepared = self.prepare_session_operation_transition(
            SessionOperationTransitionRequest::new(expected_revision, operation, authorization),
        )?;
        self.commit_session_operation_transition(&mut prepared)
            .map_err(|refusal| self.map_admitted_transition_refusal(&prepared, refusal))
    }

    pub(in crate::session) fn prepare_history_navigation_transition(
        &mut self,
        expected_revision: u64,
        direction: HistoryNavigationDirection,
    ) -> Result<PreparedSessionTransition, DocumentSessionError> {
        self.require_current(expected_revision)?;
        let source = match direction {
            HistoryNavigationDirection::Undo => self.admitted_history.undo_target(),
            HistoryNavigationDirection::Redo => self.admitted_history.redo_target(),
        }
        .ok_or(DocumentSessionError::HistoryUnavailable)?
        .canonical_cdml()
        .to_owned();
        let (source_revision, source_digest, revision) = {
            let current = self.admitted_history.current();
            (
                current.revision(),
                *current.digest(),
                current
                    .next_revision()
                    .ok_or(DocumentSessionError::RevisionExhausted)?,
            )
        };
        let document =
            super::super::TypedDocument::parse(&source).map_err(DocumentSessionError::Load)?;
        let state =
            RevisionState::from_document(revision, document).map_err(DocumentSessionError::Load)?;
        self.prepare_changed_session_transition_with_commit(
            ChangedSessionTransitionRequest::new(
                source_revision,
                source_digest,
                state,
                SessionTransitionEffects::none(),
            ),
            ChangedSessionTransitionCommitRequest::new(
                ChangedTransitionCommit::Navigate(direction),
                SessionOperationOutcomeStaging::Standard,
                None,
            ),
        )
    }

    pub(in crate::session) fn execute_history_navigation_transition(
        &mut self,
        expected_revision: u64,
        direction: HistoryNavigationDirection,
    ) -> Result<SessionOperationResult, DocumentSessionError> {
        let mut prepared =
            self.prepare_history_navigation_transition(expected_revision, direction)?;
        self.commit_session_operation_transition(&mut prepared)
            .map_err(|refusal| self.map_admitted_transition_refusal(&prepared, refusal))
    }

    fn map_admitted_transition_refusal(
        &self,
        prepared: &PreparedSessionTransition,
        refusal: AdmittedSessionTransitionRefusal,
    ) -> DocumentSessionError {
        match refusal {
            AdmittedSessionTransitionRefusal::ForeignSession => {
                DocumentSessionError::PreparedOperationForeignSession
            }
            AdmittedSessionTransitionRefusal::Consumed => {
                DocumentSessionError::PreparedOperationConsumed
            }
            AdmittedSessionTransitionRefusal::StaleSnapshot => {
                DocumentSessionError::RevisionConflict {
                    expected: prepared.source_revision,
                    actual: self.admitted_history.current().revision(),
                }
            }
            AdmittedSessionTransitionRefusal::RendererAdmission => {
                DocumentSessionError::RendererAdmission
            }
            AdmittedSessionTransitionRefusal::ProvisionalCapability => {
                DocumentSessionError::PreparedOperationConsumed
            }
        }
    }
}

fn map_authorization_access_error(error: AuthoringCapabilityAccessErrorV1) -> DocumentSessionError {
    let refusal = match error {
        AuthoringCapabilityAccessErrorV1::ForeignSession => {
            TransitionAuthorizationRefusal::ForeignSession
        }
        AuthoringCapabilityAccessErrorV1::Consumed => TransitionAuthorizationRefusal::Consumed,
    };
    DocumentSessionError::TransitionAuthorization(refusal)
}
