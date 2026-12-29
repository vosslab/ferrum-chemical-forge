//! Request routing and authorization claims for admitted session transitions.

use super::super::types::{
    ChangedSessionTransitionCommitRequest, ChangedSessionTransitionRequest,
    ChangedTransitionCommit, PreparedNoChangeSessionTransition, PreparedSessionTransition,
    PreparedSessionTransitionKind, SessionOperationTransitionRequest, SessionTransitionEffects,
    TransitionAuthorization, TransitionAuthorizationRefusal,
};
use super::map_authorization_access_error;
use crate::session::{DocumentSession, DocumentSessionError, RevisionState, SessionOperation};
use crate::session_operation::{Candidate, CreatedPresentationRootKind};

impl DocumentSession {
    /// Consume one opaque generic request through the document-owned transition lifecycle.
    pub(super) fn prepare_session_operation_transition_request(
        &mut self,
        SessionOperationTransitionRequest {
            expected_revision,
            operation,
            authorization,
        }: SessionOperationTransitionRequest,
    ) -> Result<PreparedSessionTransition, DocumentSessionError> {
        let requires_authoring = matches!(
            &operation,
            SessionOperation::CreateDirectBond(_)
                | SessionOperation::CreateAtom(_)
                | SessionOperation::CreateBond(_)
                | SessionOperation::CreateHaworthMolecule(_)
                | SessionOperation::CreateCurvedTerminalArrow(_)
                | SessionOperation::CreateCurvedEquilibriumArrow(_)
                | SessionOperation::CreatePresentationPath(_)
                | SessionOperation::CreatePresentationVector(_)
                | SessionOperation::CreatePresentationRoot(_)
                | SessionOperation::CreateReaction(_)
                | SessionOperation::ReplaceReactionMembers(_)
                | SessionOperation::DeleteReaction(_)
                | SessionOperation::TranslateTopLevelRoots(_)
        );
        let authorization_claim = match (requires_authoring, authorization) {
            (true, TransitionAuthorization::AuthoringCapability(capability)) => Some(
                capability
                    .claim_for_commit(&self.authoring_capability_issuer_v1())
                    .map_err(map_authorization_access_error)?,
            ),
            (true, TransitionAuthorization::None) => {
                return Err(DocumentSessionError::TransitionAuthorization(
                    TransitionAuthorizationRefusal::AuthoringCapabilityRequired,
                ));
            }
            (false, TransitionAuthorization::None) => None,
            (false, TransitionAuthorization::AuthoringCapability(_)) => {
                return Err(DocumentSessionError::TransitionAuthorization(
                    TransitionAuthorizationRefusal::UnexpectedAuthoringCapability,
                ));
            }
        };
        if let SessionOperation::CreateDirectBond(request) = operation {
            self.require_current(request.fence().revision())?;
            return self
                .prepare_create_direct_bond_v1(
                    request,
                    authorization_claim.expect("direct-bond authorization requirement was checked"),
                )
                .map_err(Into::into);
        }
        if let SessionOperation::CreateAtom(request) = operation {
            return self.prepare_create_atom_transition_v1(
                expected_revision,
                request,
                authorization_claim.expect("atom authorization requirement was checked"),
            );
        }
        if let SessionOperation::CreateBond(request) = operation {
            return self.prepare_create_bond_transition_v1(
                expected_revision,
                request,
                authorization_claim.expect("bond authorization requirement was checked"),
            );
        }
        if let SessionOperation::CreateHaworthMolecule(request) = operation {
            return self.prepare_create_haworth_molecule_transition_v1(
                expected_revision,
                request,
                authorization_claim.expect("Haworth authorization requirement was checked"),
            );
        }
        if let SessionOperation::InsertMolecule(molecule) = &operation {
            return self.prepare_insert_molecule_transition_v1(expected_revision, molecule);
        }
        if let SessionOperation::InsertInterchangeRecordBatch(batch) = &operation {
            return self
                .prepare_insert_interchange_record_batch_transition_v1(expected_revision, batch);
        }
        if let SessionOperation::MaterializeMoleculeHydrogens(request) = operation {
            return self
                .prepare_materialize_molecule_hydrogens_transition_v1(expected_revision, request);
        }
        if let SessionOperation::MaterializeCompactGroup(request) = operation {
            return self
                .prepare_materialize_compact_group_transition_v1(expected_revision, request);
        }
        let presentation = match operation {
            SessionOperation::CreateCurvedTerminalArrow(ref request) => Some((
                crate::PresentationCreateRequestV1::CurvedTerminalArrow {
                    kind: request.kind(),
                    start: request.start(),
                    control: request.control(),
                    end: request.end(),
                },
                CreatedPresentationRootKind::CurvedTerminalArrow,
            )),
            SessionOperation::CreateCurvedEquilibriumArrow(ref request) => Some((
                crate::PresentationCreateRequestV1::CurvedEquilibriumArrow {
                    start: request.start(),
                    control: request.control(),
                    end: request.end(),
                },
                CreatedPresentationRootKind::CurvedEquilibriumArrow,
            )),
            SessionOperation::CreatePresentationPath(ref request) => Some((
                crate::PresentationCreateRequestV1::Path {
                    path: request.path().clone(),
                    appearance: request.appearance().clone(),
                },
                CreatedPresentationRootKind::Path,
            )),
            SessionOperation::CreatePresentationVector(ref request) => Some((
                crate::PresentationCreateRequestV1::Vector {
                    kind: request.kind(),
                    start: request.start(),
                    end: request.end(),
                    appearance: request.appearance().clone(),
                },
                CreatedPresentationRootKind::Vector,
            )),
            SessionOperation::CreatePresentationRoot(ref request) => match request {
                crate::CreatePresentationRoot::StraightNormalArrow { start, end, style } => Some((
                    crate::PresentationCreateRequestV1::StraightNormalArrow {
                        start: *start,
                        end: *end,
                        style: *style,
                    },
                    CreatedPresentationRootKind::StraightNormalArrow,
                )),
                crate::CreatePresentationRoot::StraightEquilibriumArrow { start, end } => Some((
                    crate::PresentationCreateRequestV1::StraightEquilibriumArrow {
                        start: *start,
                        end: *end,
                    },
                    CreatedPresentationRootKind::StraightEquilibriumArrow,
                )),
                crate::CreatePresentationRoot::StandardPlus { anchor } => Some((
                    crate::PresentationCreateRequestV1::StandardPlus { anchor: *anchor },
                    CreatedPresentationRootKind::Plus,
                )),
            },
            _ => None,
        };
        if let Some((request, kind)) = presentation {
            return self.prepare_create_presentation_transition_v1(
                expected_revision,
                request,
                kind,
                authorization_claim.expect("presentation authorization requirement was checked"),
            );
        }
        if let SessionOperation::PlaceCatalogMolecule(request) = operation {
            return self.prepare_place_catalog_molecule_v1(expected_revision, request);
        }
        self.require_current(expected_revision)?;
        let current = self.admitted_history.current();
        let source_revision = current.revision();
        let source_digest = *current.digest();
        let issuer = self.authoring_capability_issuer_v1();
        let (candidate, reaction_outcome) = operation.prepare_with_outcome_v1(
            current.document(),
            source_revision,
            &source_digest,
        )?;
        let outcome = super::outcome::stage_reaction_operation_outcome(reaction_outcome);
        match candidate {
            Candidate::NoChange => Ok(PreparedSessionTransition {
                issuer,
                source_revision,
                source_digest,
                kind: PreparedSessionTransitionKind::NoChange(Box::new(
                    PreparedNoChangeSessionTransition {
                        result: Some(self.operation_result()?),
                    },
                )),
            }),
            Candidate::Changed(document) => {
                let revision = current
                    .next_revision()
                    .ok_or(DocumentSessionError::RevisionExhausted)?;
                let state = RevisionState::from_document(revision, *document)
                    .map_err(DocumentSessionError::Load)?;
                self.prepare_changed_session_transition_with_commit(
                    ChangedSessionTransitionRequest::new(
                        source_revision,
                        source_digest,
                        state,
                        SessionTransitionEffects::none(),
                    ),
                    ChangedSessionTransitionCommitRequest::new(
                        ChangedTransitionCommit::Append,
                        outcome,
                        authorization_claim,
                    ),
                )
            }
        }
    }
}
