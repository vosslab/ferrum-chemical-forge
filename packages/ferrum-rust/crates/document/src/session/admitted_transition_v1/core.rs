use super::types::{
    AdmittedSessionTransitionRefusalV1, ChangedSessionTransitionCommitRequestV1,
    ChangedSessionTransitionRequestV1, ChangedTransitionCommitV1, HistoryNavigationDirectionV1,
    PreparedNoChangeSessionTransitionV1, PreparedSessionTransitionKindV1,
    PreparedSessionTransitionV1, SessionOperationOutcomeStagingV1,
    SessionOperationTransitionRequestV1, SessionTransitionEffectCompositionRefusalV1,
    SessionTransitionEffectsV1, TransitionAuthorizationRefusalV1, TransitionAuthorizationV1,
};
use crate::session::{
    DocumentSession, DocumentSessionError, RevisionState, SessionOperation,
    SessionOperationResultV1,
};
use crate::session_operation::{SessionOperationOutcomeV1, SessionOperationV1};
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
    pub(crate) fn current_state_v1(&self) -> &RevisionState {
        self.admitted_history.current()
    }

    /// Read the current typed document without granting mutation authority.
    #[must_use]
    pub(crate) fn current_document_v1(&self) -> &super::super::TypedDocument {
        self.current_state_v1().document()
    }

    /// Read the current indexed document without exposing a mutable timeline.
    #[must_use]
    pub(crate) fn current_index_v1(&self) -> &IndexedDocument {
        self.current_document_v1().indexed()
    }

    /// Read the authoritative current revision.
    #[must_use]
    pub(crate) fn current_revision_v1(&self) -> u64 {
        self.current_state_v1().revision()
    }

    /// Read the authoritative digest for the current state.
    #[must_use]
    pub(crate) fn current_digest_v1(&self) -> [u8; 32] {
        *self.current_state_v1().digest()
    }

    /// Read the next monotonic revision if the sequence has capacity.
    #[must_use]
    pub(crate) fn next_revision_v1(&self) -> Option<u64> {
        self.current_state_v1().next_revision()
    }

    pub(in crate::session) fn has_undo_history_v1(&self) -> bool {
        self.admitted_history.undo_target().is_some()
    }

    pub(in crate::session) fn has_redo_history_v1(&self) -> bool {
        self.admitted_history.redo_target().is_some()
    }

    /// Issue one source-document provisional token as a deferred transition effect.
    ///
    /// The token remains document-owned and is consumed only when the matching
    /// renderer-admitted transition commits. Route modules cannot mutate the
    /// retained document to issue tokens directly.
    pub(in crate::session) fn issue_transition_provisional_token_effect_v1(
        &mut self,
    ) -> Result<SessionTransitionEffectsV1, DocumentSessionError> {
        let token = super::super::prepared::issue_prepared_token(
            self.admitted_history.current_mut().document_mut(),
        )?;
        Ok(SessionTransitionEffectsV1::none().consuming_provisional_token(token))
    }

    /// Combine complementary deferred effects for one admitted transition.
    ///
    /// The core owns effect-slot conflict detection so routes cannot silently
    /// overwrite token consumption or generated-ID installation behavior.
    pub(in crate::session) fn compose_transition_effects_v1(
        primary: SessionTransitionEffectsV1,
        extension: SessionTransitionEffectsV1,
    ) -> Result<SessionTransitionEffectsV1, SessionTransitionEffectCompositionRefusalV1> {
        primary.compose(extension)
    }

    #[cfg(test)]
    pub(in crate::session) fn set_current_revision_for_test_v1(&mut self, revision: u64) {
        self.admitted_history
            .set_current_revision_for_test(revision);
    }

    /// Cancel one opaque transition without changing document state or effects.
    ///
    /// Cancellation is issuer-bound and one-use. It consumes the prospective
    /// state, renderer proof, and deferred effects without installing them.
    /// A foreign session cannot invalidate the owner's pending transition.
    pub fn cancel_session_operation_transition_v1(
        &mut self,
        prepared: &mut PreparedSessionTransitionV1,
    ) -> Result<(), AdmittedSessionTransitionRefusalV1> {
        if !prepared
            .issuer
            .same_issuer(&self.authoring_capability_issuer_v1())
        {
            return Err(AdmittedSessionTransitionRefusalV1::ForeignSession);
        }
        if prepared.is_consumed_v1() {
            return Err(AdmittedSessionTransitionRefusalV1::Consumed);
        }
        prepared.consume_terminal_authorization_v1();
        match &mut prepared.kind {
            PreparedSessionTransitionKindV1::NoChange(no_change) => {
                debug_assert!(no_change.result.is_none());
            }
            PreparedSessionTransitionKindV1::Changed(changed) => {
                let _ = changed.state.take();
                let _ = changed.result.take();
            }
        }
        Ok(())
    }

    /// Prepare one no-change generic transition with committed operation facts.
    pub(in crate::session) fn prepare_no_change_session_transition_with_outcome_v1(
        &self,
        expected_revision: u64,
        outcome: SessionOperationOutcomeV1,
    ) -> Result<PreparedSessionTransitionV1, DocumentSessionError> {
        self.require_current(expected_revision)?;
        let current = self.admitted_history.current();
        Ok(PreparedSessionTransitionV1 {
            issuer: self.authoring_capability_issuer_v1(),
            source_revision: current.revision(),
            source_digest: *current.digest(),
            kind: PreparedSessionTransitionKindV1::NoChange(Box::new(
                PreparedNoChangeSessionTransitionV1 {
                    result: Some(self.operation_result()?.with_outcome(outcome)),
                },
            )),
        })
    }

    /// Prepare one renderer-admitted typed session operation without changing history.
    pub fn prepare_session_operation_transition_v1(
        &mut self,
        request: SessionOperationTransitionRequestV1,
    ) -> Result<PreparedSessionTransitionV1, DocumentSessionError> {
        self.prepare_session_operation_transition_request_v1(request)
    }

    /// Verify and atomically commit one opaque renderer-admitted session transition.
    pub fn commit_session_operation_transition_v1(
        &mut self,
        prepared: &mut PreparedSessionTransitionV1,
    ) -> Result<SessionOperationResultV1, AdmittedSessionTransitionRefusalV1> {
        if !prepared
            .issuer
            .same_issuer(&self.authoring_capability_issuer_v1())
        {
            return Err(AdmittedSessionTransitionRefusalV1::ForeignSession);
        }
        if prepared.is_consumed_v1() {
            return Err(AdmittedSessionTransitionRefusalV1::Consumed);
        }
        if self.admitted_history.current().revision() != prepared.source_revision
            || *self.admitted_history.current().digest() != prepared.source_digest
        {
            return Err(AdmittedSessionTransitionRefusalV1::StaleSnapshot);
        }
        match &mut prepared.kind {
            PreparedSessionTransitionKindV1::NoChange(no_change) => Ok(no_change
                .result
                .take()
                .expect("the consumed check established the no-change result invariant")),
            PreparedSessionTransitionKindV1::Changed(changed) => {
                let source_observation = self
                    .document_observation()
                    .map_err(|_| AdmittedSessionTransitionRefusalV1::RendererAdmission)?;
                changed
                    .renderer_admission
                    .verify(&source_observation, &changed.observation)
                    .map_err(|_| AdmittedSessionTransitionRefusalV1::RendererAdmission)?;
                changed
                    .effects
                    .verify_provisional_token(self)
                    .map_err(|_| AdmittedSessionTransitionRefusalV1::ProvisionalCapability)?;
                // No fallible work follows authorization settlement. The
                // immutable transition was fully revalidated above, so the
                // remaining state moves are infallible finalization.
                changed.consume_authorization_claim_v1();
                match changed.commit {
                    ChangedTransitionCommitV1::Append => {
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
                    ChangedTransitionCommitV1::Navigate(direction) => {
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
                            HistoryNavigationDirectionV1::Undo => self.admitted_history.move_undo(),
                            HistoryNavigationDirectionV1::Redo => self.admitted_history.move_redo(),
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
    pub fn apply_document_operation_v1(
        &mut self,
        expected_revision: u64,
        operation: SessionOperation,
    ) -> Result<SessionOperationResultV1, DocumentSessionError> {
        // Closed primitive operations are declarative and session-neutral.  The
        // session therefore issues their one-shot authority at this public
        // boundary, while gesture routes continue to supply their own receipt.
        let authorization = match &operation {
            SessionOperation::V1(
                SessionOperationV1::CreateAtomV1(_) | SessionOperationV1::CreateBondV1(_),
            ) => TransitionAuthorizationV1::authoring_capability(
                self.authoring_capability_issuer_v1().issue(),
            ),
            _ => TransitionAuthorizationV1::None,
        };
        let mut prepared = self.prepare_session_operation_transition_v1(
            SessionOperationTransitionRequestV1::new(expected_revision, operation, authorization),
        )?;
        self.commit_session_operation_transition_v1(&mut prepared)
            .map_err(|refusal| self.map_admitted_transition_refusal_v1(&prepared, refusal))
    }

    pub(in crate::session) fn prepare_history_navigation_transition_v1(
        &mut self,
        expected_revision: u64,
        direction: HistoryNavigationDirectionV1,
    ) -> Result<PreparedSessionTransitionV1, DocumentSessionError> {
        self.require_current(expected_revision)?;
        let source = match direction {
            HistoryNavigationDirectionV1::Undo => self.admitted_history.undo_target(),
            HistoryNavigationDirectionV1::Redo => self.admitted_history.redo_target(),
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
        self.prepare_changed_session_transition_with_commit_v1(
            ChangedSessionTransitionRequestV1::new(
                source_revision,
                source_digest,
                state,
                SessionTransitionEffectsV1::none(),
            ),
            ChangedSessionTransitionCommitRequestV1::new(
                ChangedTransitionCommitV1::Navigate(direction),
                SessionOperationOutcomeStagingV1::Standard,
                None,
            ),
        )
    }

    pub(in crate::session) fn execute_history_navigation_transition_v1(
        &mut self,
        expected_revision: u64,
        direction: HistoryNavigationDirectionV1,
    ) -> Result<SessionOperationResultV1, DocumentSessionError> {
        let mut prepared =
            self.prepare_history_navigation_transition_v1(expected_revision, direction)?;
        self.commit_session_operation_transition_v1(&mut prepared)
            .map_err(|refusal| self.map_admitted_transition_refusal_v1(&prepared, refusal))
    }

    fn map_admitted_transition_refusal_v1(
        &self,
        prepared: &PreparedSessionTransitionV1,
        refusal: AdmittedSessionTransitionRefusalV1,
    ) -> DocumentSessionError {
        match refusal {
            AdmittedSessionTransitionRefusalV1::ForeignSession => {
                DocumentSessionError::PreparedOperationForeignSession
            }
            AdmittedSessionTransitionRefusalV1::Consumed => {
                DocumentSessionError::PreparedOperationConsumed
            }
            AdmittedSessionTransitionRefusalV1::StaleSnapshot => {
                DocumentSessionError::RevisionConflict {
                    expected: prepared.source_revision,
                    actual: self.admitted_history.current().revision(),
                }
            }
            AdmittedSessionTransitionRefusalV1::RendererAdmission => {
                DocumentSessionError::RendererAdmission
            }
            AdmittedSessionTransitionRefusalV1::ProvisionalCapability => {
                DocumentSessionError::PreparedOperationConsumed
            }
        }
    }
}

fn map_authorization_access_error_v1(
    error: AuthoringCapabilityAccessErrorV1,
) -> DocumentSessionError {
    let refusal = match error {
        AuthoringCapabilityAccessErrorV1::ForeignSession => {
            TransitionAuthorizationRefusalV1::ForeignSession
        }
        AuthoringCapabilityAccessErrorV1::Consumed => TransitionAuthorizationRefusalV1::Consumed,
    };
    DocumentSessionError::TransitionAuthorization(refusal)
}
