//! Changed-state admission and append-slot preparation for admitted transitions.

use super::super::types::{
    ChangedSessionTransitionCommitRequestV1, ChangedSessionTransitionRequestV1,
    ChangedTransitionCommitV1, PreparedChangedSessionTransitionV1, PreparedSessionTransitionKindV1,
    PreparedSessionTransitionV1, SessionOperationOutcomeStagingV1, SessionTransitionEffectsV1,
};
use crate::session::{
    DocumentSession, DocumentSessionError, GeneratedIdSequences, RendererAdmittedPending,
    RevisionState, SessionOperationError, SessionOperationResultV1,
};
use crate::{
    AuthoringCapabilityClaimV1, IndexedDocument, PersistentId, SessionDocumentObservationV1,
    session_operation::CreatedPresentationRootKindV1,
};

impl DocumentSession {
    /// Build one changed renderer-admitted transition from a session-owned candidate.
    pub(in crate::session) fn prepare_changed_session_transition_v1(
        &mut self,
        source_revision: u64,
        source_digest: [u8; 32],
        state: RevisionState,
        effects: SessionTransitionEffectsV1,
    ) -> Result<PreparedSessionTransitionV1, DocumentSessionError> {
        self.prepare_changed_session_transition_with_commit_v1(
            ChangedSessionTransitionRequestV1::new(source_revision, source_digest, state, effects),
            ChangedSessionTransitionCommitRequestV1::new(
                ChangedTransitionCommitV1::Append,
                SessionOperationOutcomeStagingV1::Standard,
                None,
            ),
        )
    }

    pub(in crate::session) fn prepare_changed_session_transition_with_direct_bond_outcome_v1(
        &mut self,
        source_revision: u64,
        source_digest: [u8; 32],
        state: RevisionState,
        effects: SessionTransitionEffectsV1,
        outcome: crate::session::direct_bond::DirectBondOutcomeStagingV1,
        authorization_claim: AuthoringCapabilityClaimV1,
    ) -> Result<PreparedSessionTransitionV1, DocumentSessionError> {
        self.prepare_changed_session_transition_with_commit_v1(
            ChangedSessionTransitionRequestV1::new(source_revision, source_digest, state, effects),
            ChangedSessionTransitionCommitRequestV1::new(
                ChangedTransitionCommitV1::Append,
                SessionOperationOutcomeStagingV1::DirectBondV1(outcome),
                Some(authorization_claim),
            ),
        )
    }

    pub(in crate::session) fn prepare_changed_session_transition_with_presentation_outcome_v1(
        &mut self,
        request: ChangedSessionTransitionRequestV1,
        root: crate::PresentationRootSelectorV1,
        kind: CreatedPresentationRootKindV1,
        authorization_claim: AuthoringCapabilityClaimV1,
    ) -> Result<PreparedSessionTransitionV1, DocumentSessionError> {
        self.prepare_changed_session_transition_with_commit_v1(
            request,
            ChangedSessionTransitionCommitRequestV1::new(
                ChangedTransitionCommitV1::Append,
                SessionOperationOutcomeStagingV1::CreatedPresentationRootV1(root, kind),
                Some(authorization_claim),
            ),
        )
    }

    pub(in crate::session) fn prepare_changed_session_transition_with_catalog_outcome_v1(
        &mut self,
        source_revision: u64,
        source_digest: [u8; 32],
        state: RevisionState,
        effects: SessionTransitionEffectsV1,
        outcome: crate::session::catalog_molecule_placement::CatalogMoleculePlacementOutcomeStagingV1,
    ) -> Result<PreparedSessionTransitionV1, DocumentSessionError> {
        self.prepare_changed_session_transition_with_commit_v1(
            ChangedSessionTransitionRequestV1::new(source_revision, source_digest, state, effects),
            ChangedSessionTransitionCommitRequestV1::new(
                ChangedTransitionCommitV1::Append,
                SessionOperationOutcomeStagingV1::CatalogMoleculePlacementV1(outcome),
                None,
            ),
        )
    }

    pub(in crate::session) fn prepare_changed_session_transition_with_molecule_insertion_outcome_v1(
        &mut self,
        request: ChangedSessionTransitionRequestV1,
        molecule_identifier: PersistentId,
        atom_identifiers: Vec<PersistentId>,
        bond_identifiers: Vec<PersistentId>,
    ) -> Result<PreparedSessionTransitionV1, DocumentSessionError> {
        self.prepare_changed_session_transition_with_commit_v1(
            request,
            ChangedSessionTransitionCommitRequestV1::new(
                ChangedTransitionCommitV1::Append,
                SessionOperationOutcomeStagingV1::MoleculeInsertedV1 {
                    molecule_identifier,
                    atom_identifiers,
                    bond_identifiers,
                },
                None,
            ),
        )
    }

    pub(in crate::session) fn prepare_changed_session_transition_with_authorized_molecule_insertion_outcome_v1(
        &mut self,
        request: ChangedSessionTransitionRequestV1,
        molecule_identifier: PersistentId,
        atom_identifiers: Vec<PersistentId>,
        bond_identifiers: Vec<PersistentId>,
        authorization_claim: AuthoringCapabilityClaimV1,
    ) -> Result<PreparedSessionTransitionV1, DocumentSessionError> {
        self.prepare_changed_session_transition_with_commit_v1(
            request,
            ChangedSessionTransitionCommitRequestV1::new(
                ChangedTransitionCommitV1::Append,
                SessionOperationOutcomeStagingV1::MoleculeInsertedV1 {
                    molecule_identifier,
                    atom_identifiers,
                    bond_identifiers,
                },
                Some(authorization_claim),
            ),
        )
    }

    pub(in crate::session) fn prepare_changed_session_transition_with_interchange_batch_outcome_v1(
        &mut self,
        source_revision: u64,
        source_digest: [u8; 32],
        state: RevisionState,
        effects: SessionTransitionEffectsV1,
        records: Vec<(PersistentId, Vec<PersistentId>, Vec<PersistentId>)>,
    ) -> Result<PreparedSessionTransitionV1, DocumentSessionError> {
        self.prepare_changed_session_transition_with_commit_v1(
            ChangedSessionTransitionRequestV1::new(source_revision, source_digest, state, effects),
            ChangedSessionTransitionCommitRequestV1::new(
                ChangedTransitionCommitV1::Append,
                SessionOperationOutcomeStagingV1::InterchangeRecordBatchInsertedV1(records),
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
    ) -> Result<(T, SessionTransitionEffectsV1), SessionOperationError> {
        let (value, next_generated_ids) = reserve(
            self.generated_ids,
            self.admitted_history.current().document().indexed(),
        )?;
        Ok((
            value,
            SessionTransitionEffectsV1::none().installing_generated_ids(next_generated_ids),
        ))
    }

    pub(in crate::session) fn prepare_changed_session_transition_with_commit_v1(
        &mut self,
        request: ChangedSessionTransitionRequestV1,
        commit_request: ChangedSessionTransitionCommitRequestV1,
    ) -> Result<PreparedSessionTransitionV1, DocumentSessionError> {
        let ChangedSessionTransitionRequestV1 {
            source_revision,
            source_digest,
            state,
            effects,
        } = request;
        let ChangedSessionTransitionCommitRequestV1 {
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
            ChangedTransitionCommitV1::Append => RendererAdmittedPending::admit(self, &observation),
            ChangedTransitionCommitV1::Navigate(_) => {
                RendererAdmittedPending::admit_retained_history_target(self, &observation)
            }
        }
        .map_err(|_| DocumentSessionError::RendererAdmission)?;
        effects.verify_provisional_token(self)?;
        if commit == ChangedTransitionCommitV1::Append {
            self.admitted_history.ensure_append_slot().map_err(|_| {
                DocumentSessionError::Operation(SessionOperationError::HistoryResourceExhausted)
            })?;
        }
        Ok(PreparedSessionTransitionV1 {
            issuer: self.authoring_capability_issuer_v1(),
            source_revision,
            source_digest,
            kind: PreparedSessionTransitionKindV1::Changed(Box::new(
                PreparedChangedSessionTransitionV1 {
                    state: Some(state),
                    result: Some(SessionOperationResultV1::new(observation.clone())),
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
