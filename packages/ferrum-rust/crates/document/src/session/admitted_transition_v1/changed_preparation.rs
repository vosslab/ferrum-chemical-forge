//! Changed-state admission and append-slot preparation for admitted transitions.

use super::super::types::{
    ChangedSessionTransitionCommitRequest, ChangedSessionTransitionRequest,
    ChangedTransitionCommit, PreparedChangedSessionTransition, PreparedSessionTransition,
    PreparedSessionTransitionKind, SessionOperationOutcomeStaging, SessionTransitionEffects,
};
use crate::session::{
    DocumentSession, DocumentSessionError, GeneratedIdSequences, RendererAdmittedPending,
    RevisionState, SessionOperationError, SessionOperationResult,
};
use crate::{
    AuthoringCapabilityClaimV1, IndexedDocument, PersistentId, SessionDocumentObservationV1,
    session_operation::CreatedPresentationRootKind,
};

impl DocumentSession {
    /// Build one changed renderer-admitted transition from a session-owned candidate.
    pub(in crate::session) fn prepare_changed_session_transition(
        &mut self,
        source_revision: u64,
        source_digest: [u8; 32],
        state: RevisionState,
        effects: SessionTransitionEffects,
    ) -> Result<PreparedSessionTransition, DocumentSessionError> {
        self.prepare_changed_session_transition_with_commit(
            ChangedSessionTransitionRequest::new(source_revision, source_digest, state, effects),
            ChangedSessionTransitionCommitRequest::new(
                ChangedTransitionCommit::Append,
                SessionOperationOutcomeStaging::Standard,
                None,
            ),
        )
    }

    pub(in crate::session) fn prepare_changed_session_transition_with_direct_bond_outcome(
        &mut self,
        source_revision: u64,
        source_digest: [u8; 32],
        state: RevisionState,
        effects: SessionTransitionEffects,
        outcome: crate::session::direct_bond::DirectBondOutcomeStaging,
        authorization_claim: AuthoringCapabilityClaimV1,
    ) -> Result<PreparedSessionTransition, DocumentSessionError> {
        self.prepare_changed_session_transition_with_commit(
            ChangedSessionTransitionRequest::new(source_revision, source_digest, state, effects),
            ChangedSessionTransitionCommitRequest::new(
                ChangedTransitionCommit::Append,
                SessionOperationOutcomeStaging::DirectBond(outcome),
                Some(authorization_claim),
            ),
        )
    }

    pub(in crate::session) fn prepare_changed_session_transition_with_presentation_outcome(
        &mut self,
        request: ChangedSessionTransitionRequest,
        root: crate::PresentationRootSelectorV1,
        kind: CreatedPresentationRootKind,
        authorization_claim: AuthoringCapabilityClaimV1,
    ) -> Result<PreparedSessionTransition, DocumentSessionError> {
        self.prepare_changed_session_transition_with_commit(
            request,
            ChangedSessionTransitionCommitRequest::new(
                ChangedTransitionCommit::Append,
                SessionOperationOutcomeStaging::CreatedPresentationRoot(root, kind),
                Some(authorization_claim),
            ),
        )
    }

    pub(in crate::session) fn prepare_changed_session_transition_with_catalog_outcome(
        &mut self,
        source_revision: u64,
        source_digest: [u8; 32],
        state: RevisionState,
        effects: SessionTransitionEffects,
        outcome: crate::session::catalog_molecule_placement::CatalogMoleculePlacementOutcomeStaging,
    ) -> Result<PreparedSessionTransition, DocumentSessionError> {
        self.prepare_changed_session_transition_with_commit(
            ChangedSessionTransitionRequest::new(source_revision, source_digest, state, effects),
            ChangedSessionTransitionCommitRequest::new(
                ChangedTransitionCommit::Append,
                SessionOperationOutcomeStaging::CatalogMoleculePlacement(outcome),
                None,
            ),
        )
    }

    pub(in crate::session) fn prepare_changed_session_transition_with_molecule_insertion_outcome(
        &mut self,
        request: ChangedSessionTransitionRequest,
        molecule_identifier: PersistentId,
        atom_identifiers: Vec<PersistentId>,
        bond_identifiers: Vec<PersistentId>,
    ) -> Result<PreparedSessionTransition, DocumentSessionError> {
        self.prepare_changed_session_transition_with_commit(
            request,
            ChangedSessionTransitionCommitRequest::new(
                ChangedTransitionCommit::Append,
                SessionOperationOutcomeStaging::MoleculeInserted {
                    molecule_identifier,
                    atom_identifiers,
                    bond_identifiers,
                },
                None,
            ),
        )
    }

    pub(in crate::session) fn prepare_changed_session_transition_with_authorized_molecule_insertion_outcome(
        &mut self,
        request: ChangedSessionTransitionRequest,
        molecule_identifier: PersistentId,
        atom_identifiers: Vec<PersistentId>,
        bond_identifiers: Vec<PersistentId>,
        authorization_claim: AuthoringCapabilityClaimV1,
    ) -> Result<PreparedSessionTransition, DocumentSessionError> {
        self.prepare_changed_session_transition_with_commit(
            request,
            ChangedSessionTransitionCommitRequest::new(
                ChangedTransitionCommit::Append,
                SessionOperationOutcomeStaging::MoleculeInserted {
                    molecule_identifier,
                    atom_identifiers,
                    bond_identifiers,
                },
                Some(authorization_claim),
            ),
        )
    }

    pub(in crate::session) fn prepare_changed_session_transition_with_interchange_batch_outcome(
        &mut self,
        source_revision: u64,
        source_digest: [u8; 32],
        state: RevisionState,
        effects: SessionTransitionEffects,
        records: Vec<(PersistentId, Vec<PersistentId>, Vec<PersistentId>)>,
    ) -> Result<PreparedSessionTransition, DocumentSessionError> {
        self.prepare_changed_session_transition_with_commit(
            ChangedSessionTransitionRequest::new(source_revision, source_digest, state, effects),
            ChangedSessionTransitionCommitRequest::new(
                ChangedTransitionCommit::Append,
                SessionOperationOutcomeStaging::InterchangeRecordBatchInserted(records),
                None,
            ),
        )
    }

    /// Reserve generated IDs for a candidate without changing this live session.
    ///
    /// The returned effects install the resulting sequence only after the core
    /// commits the prepared transition. Routes must retain those effects rather
    /// than assigning `generated_ids` after an append.
    pub(in crate::session) fn reserve_generated_ids_for_transition_v1<T>(
        &self,
        reserve: impl FnOnce(
            GeneratedIdSequences,
            &IndexedDocument,
        ) -> Result<(T, GeneratedIdSequences), SessionOperationError>,
    ) -> Result<(T, SessionTransitionEffects), SessionOperationError> {
        let (value, next_generated_ids) = reserve(
            self.generated_ids,
            self.admitted_history.current().document().indexed(),
        )?;
        Ok((
            value,
            SessionTransitionEffects::none().installing_generated_ids(next_generated_ids),
        ))
    }

    pub(in crate::session) fn prepare_changed_session_transition_with_commit(
        &mut self,
        request: ChangedSessionTransitionRequest,
        commit_request: ChangedSessionTransitionCommitRequest,
    ) -> Result<PreparedSessionTransition, DocumentSessionError> {
        let ChangedSessionTransitionRequest {
            source_revision,
            source_digest,
            state,
            effects,
        } = request;
        let ChangedSessionTransitionCommitRequest {
            commit,
            outcome,
            authorization_claim,
        } = commit_request;
        self.require_current(source_revision)?;
        if *self.admitted_history.current().digest() != source_digest {
            return Err(DocumentSessionError::RevisionConflict {
                expected: source_revision,
                actual: self.admitted_history.current().revision(),
            });
        }
        if state.revision()
            != self
                .admitted_history
                .current()
                .next_revision()
                .ok_or(DocumentSessionError::RevisionExhausted)?
        {
            return Err(DocumentSessionError::RevisionConflict {
                expected: source_revision,
                actual: self.admitted_history.current().revision(),
            });
        }
        let snapshot = state.snapshot(!self.saved_baseline.is_current(&state));
        let observation = SessionDocumentObservationV1::from_snapshot_with_profile(
            snapshot,
            self.depiction_profile,
        )
        .map_err(DocumentSessionError::Projection)?;
        let renderer_admission = match commit {
            ChangedTransitionCommit::Append => RendererAdmittedPending::admit(self, &observation),
            ChangedTransitionCommit::Navigate(_) => {
                RendererAdmittedPending::admit_retained_history_target(self, &observation)
            }
        }
        .map_err(|_| DocumentSessionError::RendererAdmission)?;
        effects.verify_provisional_token(self)?;
        if commit == ChangedTransitionCommit::Append {
            self.admitted_history.ensure_append_slot().map_err(|_| {
                DocumentSessionError::Operation(SessionOperationError::HistoryResourceExhausted)
            })?;
        }
        Ok(PreparedSessionTransition {
            issuer: self.authoring_capability_issuer_v1(),
            source_revision,
            source_digest,
            kind: PreparedSessionTransitionKind::Changed(Box::new(
                PreparedChangedSessionTransition {
                    state: Some(state),
                    result: Some(SessionOperationResult::new(observation.clone())),
                    observation,
                    renderer_admission,
                    effects,
                    commit,
                    outcome: Some(outcome),
                    precommit_overlay: None,
                    authorization_claim,
                },
            )),
        })
    }
}
