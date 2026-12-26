//! Request routing and authorization claims for admitted session transitions.

use super::super::types::{
    ChangedSessionTransitionCommitRequestV1, ChangedSessionTransitionRequestV1,
    ChangedTransitionCommitV1, PreparedNoChangeSessionTransitionV1,
    PreparedSessionTransitionKindV1, PreparedSessionTransitionV1,
    SessionOperationTransitionRequestV1, SessionTransitionEffectsV1,
    TransitionAuthorizationRefusalV1, TransitionAuthorizationV1,
};
use super::map_authorization_access_error_v1;
use crate::session::{DocumentSession, DocumentSessionError, RevisionState, SessionOperation};
use crate::session_operation::{Candidate, CreatedPresentationRootKindV1, SessionOperationV1};

impl DocumentSession {
    /// Consume one opaque generic request through the document-owned transition lifecycle.
    pub(super) fn prepare_session_operation_transition_request_v1(
        &mut self,
        SessionOperationTransitionRequestV1 {
            expected_revision,
            operation,
            authorization,
        }: SessionOperationTransitionRequestV1,
    ) -> Result<PreparedSessionTransitionV1, DocumentSessionError> {
        let authorization_claim = match (&operation, authorization) {
            (
                SessionOperation::V1(
                    SessionOperationV1::CreateDirectBondV1(_)
                    | SessionOperationV1::CreateAtomV1(_)
                    | SessionOperationV1::CreateBondV1(_)
                    | SessionOperationV1::CreateHaworthMoleculeV1(_)
                    | SessionOperationV1::CreateCurvedTerminalArrowV1(_)
                    | SessionOperationV1::CreateCurvedEquilibriumArrowV1(_)
                    | SessionOperationV1::CreatePresentationPathV1(_)
                    | SessionOperationV1::CreatePresentationVectorV1(_)
                    | SessionOperationV1::CreatePresentationRootV1(_)
                    | SessionOperationV1::CreateReactionV1(_)
                    | SessionOperationV1::ReplaceReactionMembersV1(_)
                    | SessionOperationV1::DeleteReactionV1(_)
                    | SessionOperationV1::TranslateTopLevelRootsV1(_),
                ),
                TransitionAuthorizationV1::AuthoringCapability(capability),
            ) => Some(
                capability
                    .claim_for_commit(&self.authoring_capability_issuer_v1())
                    .map_err(map_authorization_access_error_v1)?,
            ),
            (
                SessionOperation::V1(
                    SessionOperationV1::CreateDirectBondV1(_)
                    | SessionOperationV1::CreateAtomV1(_)
                    | SessionOperationV1::CreateBondV1(_)
                    | SessionOperationV1::CreateHaworthMoleculeV1(_)
                    | SessionOperationV1::CreateCurvedTerminalArrowV1(_)
                    | SessionOperationV1::CreateCurvedEquilibriumArrowV1(_)
                    | SessionOperationV1::CreatePresentationPathV1(_)
                    | SessionOperationV1::CreatePresentationVectorV1(_)
                    | SessionOperationV1::CreatePresentationRootV1(_)
                    | SessionOperationV1::CreateReactionV1(_)
                    | SessionOperationV1::ReplaceReactionMembersV1(_)
                    | SessionOperationV1::DeleteReactionV1(_)
                    | SessionOperationV1::TranslateTopLevelRootsV1(_),
                ),
                _,
            ) => {
                return Err(DocumentSessionError::TransitionAuthorization(
                    TransitionAuthorizationRefusalV1::AuthoringCapabilityRequired,
                ));
            }
            (_, TransitionAuthorizationV1::None) => None,
            (_, TransitionAuthorizationV1::AuthoringCapability(_)) => {
                return Err(DocumentSessionError::TransitionAuthorization(
                    TransitionAuthorizationRefusalV1::UnexpectedAuthoringCapability,
                ));
            }
        };
        if let SessionOperation::V1(SessionOperationV1::CreateDirectBondV1(request)) = operation {
            self.require_current(request.fence().revision())?;
            return self
                .prepare_create_direct_bond_v1(
                    request,
                    authorization_claim.expect("direct-bond authorization requirement was checked"),
                )
                .map_err(Into::into);
        }
        if let SessionOperation::V1(SessionOperationV1::CreateAtomV1(request)) = operation {
            return self.prepare_create_atom_transition_v1(
                expected_revision,
                request,
                authorization_claim.expect("atom authorization requirement was checked"),
            );
        }
        if let SessionOperation::V1(SessionOperationV1::CreateBondV1(request)) = operation {
            return self.prepare_create_bond_transition_v1(
                expected_revision,
                request,
                authorization_claim.expect("bond authorization requirement was checked"),
            );
        }
        if let SessionOperation::V1(SessionOperationV1::CreateHaworthMoleculeV1(request)) =
            operation
        {
            return self.prepare_create_haworth_molecule_transition_v1(
                expected_revision,
                request,
                authorization_claim.expect("Haworth authorization requirement was checked"),
            );
        }
        if let SessionOperation::V1(SessionOperationV1::InsertMoleculeV1(molecule)) = &operation {
            return self.prepare_insert_molecule_transition_v1(expected_revision, molecule);
        }
        if let SessionOperation::V1(SessionOperationV1::InsertInterchangeRecordBatchV1(batch)) =
            &operation
        {
            return self
                .prepare_insert_interchange_record_batch_transition_v1(expected_revision, batch);
        }
        if let SessionOperation::V1(SessionOperationV1::MaterializeMoleculeHydrogensV1(request)) =
            operation
        {
            return self
                .prepare_materialize_molecule_hydrogens_transition_v1(expected_revision, request);
        }
        if let SessionOperation::V1(SessionOperationV1::MaterializeCompactGroupV1(request)) =
            operation
        {
            return self
                .prepare_materialize_compact_group_transition_v1(expected_revision, request);
        }
        let presentation = match operation {
            SessionOperation::V1(SessionOperationV1::CreateCurvedTerminalArrowV1(ref request)) => {
                Some((
                    crate::PresentationCreateRequestV1::CurvedTerminalArrow {
                        kind: request.kind(),
                        start: request.start(),
                        control: request.control(),
                        end: request.end(),
                    },
                    CreatedPresentationRootKindV1::CurvedTerminalArrow,
                ))
            }
            SessionOperation::V1(SessionOperationV1::CreateCurvedEquilibriumArrowV1(
                ref request,
            )) => Some((
                crate::PresentationCreateRequestV1::CurvedEquilibriumArrow {
                    start: request.start(),
                    control: request.control(),
                    end: request.end(),
                },
                CreatedPresentationRootKindV1::CurvedEquilibriumArrow,
            )),
            SessionOperation::V1(SessionOperationV1::CreatePresentationPathV1(ref request)) => {
                Some((
                    crate::PresentationCreateRequestV1::Path {
                        path: request.path().clone(),
                        appearance: request.appearance().clone(),
                    },
                    CreatedPresentationRootKindV1::Path,
                ))
            }
            SessionOperation::V1(SessionOperationV1::CreatePresentationVectorV1(ref request)) => {
                Some((
                    crate::PresentationCreateRequestV1::Vector {
                        kind: request.kind(),
                        start: request.start(),
                        end: request.end(),
                        appearance: request.appearance().clone(),
                    },
                    CreatedPresentationRootKindV1::Vector,
                ))
            }
            SessionOperation::V1(SessionOperationV1::CreatePresentationRootV1(ref request)) => {
                match request {
                    crate::CreatePresentationRootV1::StraightNormalArrow { start, end, style } => {
                        Some((
                            crate::PresentationCreateRequestV1::StraightNormalArrow {
                                start: *start,
                                end: *end,
                                style: *style,
                            },
                            CreatedPresentationRootKindV1::StraightNormalArrow,
                        ))
                    }
                    crate::CreatePresentationRootV1::StraightEquilibriumArrow { start, end } => {
                        Some((
                            crate::PresentationCreateRequestV1::StraightEquilibriumArrow {
                                start: *start,
                                end: *end,
                            },
                            CreatedPresentationRootKindV1::StraightEquilibriumArrow,
                        ))
                    }
                    crate::CreatePresentationRootV1::StandardPlus { anchor } => Some((
                        crate::PresentationCreateRequestV1::StandardPlus { anchor: *anchor },
                        CreatedPresentationRootKindV1::Plus,
                    )),
                }
            }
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
        if let SessionOperation::V1(SessionOperationV1::PlaceCatalogMoleculeV1(request)) = operation
        {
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
            Candidate::NoChange => Ok(PreparedSessionTransitionV1 {
                issuer,
                source_revision,
                source_digest,
                kind: PreparedSessionTransitionKindV1::NoChange(Box::new(
                    PreparedNoChangeSessionTransitionV1 {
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
                self.prepare_changed_session_transition_with_commit_v1(
                    ChangedSessionTransitionRequestV1::new(
                        source_revision,
                        source_digest,
                        state,
                        SessionTransitionEffectsV1::none(),
                    ),
                    ChangedSessionTransitionCommitRequestV1::new(
                        ChangedTransitionCommitV1::Append,
                        outcome,
                        authorization_claim,
                    ),
                )
            }
        }
    }
}
