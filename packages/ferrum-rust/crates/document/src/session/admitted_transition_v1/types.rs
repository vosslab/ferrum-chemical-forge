use std::fmt;

use crate::PersistentId;

use super::*;

/// Closed refusal set for a document-owned admitted transition.
///
/// The pending value remains owned by its source session after every refusal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdmittedSessionTransitionRefusal {
    /// The opaque transition was prepared by another live session.
    ForeignSession,
    /// The opaque transition was already consumed.
    Consumed,
    /// The source revision or digest no longer identifies the current state.
    StaleSnapshot,
    /// The renderer no longer accepts the exact prospective observation.
    RendererAdmission,
    /// A deferred session capability can no longer be committed.
    ProvisionalCapability,
}

/// Closed authorization supplied beside one semantic session operation.
#[derive(Debug)]
pub enum TransitionAuthorization {
    /// Explicitly authorize an operation that requires no authoring receipt.
    None,
    /// Move one opaque authoring receipt into generic transition preparation.
    AuthoringCapability(AuthoringCapabilityV1),
}

impl TransitionAuthorization {
    /// Authorize an operation whose contract requires no authoring capability.
    #[must_use]
    pub const fn none() -> Self {
        Self::None
    }

    /// Transfer the one-use capability required by a semantic operation.
    #[must_use]
    pub fn authoring_capability(capability: AuthoringCapabilityV1) -> Self {
        Self::AuthoringCapability(capability)
    }
}

/// Opaque input for one generic renderer-admitted session transition.
///
/// The request moves a semantic operation and its authorization together into
/// [`DocumentSession::prepare_session_operation_transition`]. Its fields
/// remain private so only the generic transition lifecycle can inspect the
/// revision fence, operation facts, or capability-bearing authorization.
#[derive(Debug)]
pub struct SessionOperationTransitionRequest {
    pub(super) expected_revision: u64,
    pub(super) operation: SessionOperation,
    pub(super) authorization: TransitionAuthorization,
}

impl SessionOperationTransitionRequest {
    /// Assemble the complete input consumed by generic transition preparation.
    #[must_use]
    pub const fn new(
        expected_revision: u64,
        operation: SessionOperation,
        authorization: TransitionAuthorization,
    ) -> Self {
        Self {
            expected_revision,
            operation,
            authorization,
        }
    }
}

/// Closed refusal set for semantic-operation authorization.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransitionAuthorizationRefusal {
    /// The semantic operation requires an authoring capability.
    AuthoringCapabilityRequired,
    /// The semantic operation accepts only explicit absent authorization.
    UnexpectedAuthoringCapability,
    /// The supplied capability belongs to another live document session.
    ForeignSession,
    /// The supplied capability is already claimed or terminally consumed.
    Consumed,
}

/// Opaque prepared session transition.
///
/// It deliberately exposes neither candidate CDML, mutable state, renderer proof,
/// pending identity, nor deferred session effects. Callers can only commit it through
/// [`DocumentSession::commit_session_operation_transition`] or cancel it through
/// [`DocumentSession::cancel_session_operation_transition`].
pub struct PreparedSessionTransition {
    pub(super) issuer: AuthoringCapabilityIssuerV1,
    pub(super) source_revision: u64,
    pub(super) source_digest: [u8; 32],
    pub(super) kind: PreparedSessionTransitionKind,
}

impl fmt::Debug for PreparedSessionTransition {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let lifecycle = if self.is_consumed() {
            "consumed"
        } else {
            "pending"
        };
        formatter
            .debug_struct("PreparedSessionTransition")
            .field("lifecycle", &lifecycle)
            .finish()
    }
}

/// Immutable display facts copied from one live prepared session transition.
///
/// This value is deliberately detached from the transition that produced it.
/// It carries only inert precommit paint content. It cannot commit, cancel,
/// expose prospective document identifiers, or otherwise affect the source
/// transition.
#[derive(Clone, Debug, PartialEq)]
pub struct PreparedSessionTransitionPresentation {
    pub(super) precommit_overlay: Option<ferrum_render::DocumentPrecommitOverlayV1>,
}

impl PreparedSessionTransitionPresentation {
    /// Return the copied inert precommit paint subset when the transition has one.
    #[must_use]
    pub const fn precommit_overlay(&self) -> Option<&ferrum_render::DocumentPrecommitOverlayV1> {
        self.precommit_overlay.as_ref()
    }
}

/// Refusal from extracting a display value from a prepared transition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PreparedSessionTransitionPresentationRefusal {
    /// The source transition was already consumed.
    Consumed,
}

#[derive(Debug)]
pub(super) enum PreparedSessionTransitionKind {
    NoChange(Box<PreparedNoChangeSessionTransition>),
    Changed(Box<PreparedChangedSessionTransition>),
}

#[derive(Debug)]
pub(super) struct PreparedNoChangeSessionTransition {
    pub(super) result: Option<SessionOperationResult>,
}

/// Candidate facts that remain fenced together until one changed transition commits.
#[derive(Debug)]
pub(in crate::session) struct ChangedSessionTransitionRequest {
    pub(super) source_revision: u64,
    pub(super) source_digest: [u8; 32],
    pub(super) state: RevisionState,
    pub(super) effects: SessionTransitionEffects,
}

impl ChangedSessionTransitionRequest {
    #[must_use]
    pub(in crate::session) const fn new(
        source_revision: u64,
        source_digest: [u8; 32],
        state: RevisionState,
        effects: SessionTransitionEffects,
    ) -> Self {
        Self {
            source_revision,
            source_digest,
            state,
            effects,
        }
    }
}

/// Commit-only facts applied atomically with one fenced changed candidate.
#[derive(Debug)]
pub(in crate::session) struct ChangedSessionTransitionCommitRequest {
    pub(super) commit: ChangedTransitionCommit,
    pub(super) outcome: SessionOperationOutcomeStaging,
    pub(super) authorization_claim: Option<AuthoringCapabilityClaimV1>,
}

impl ChangedSessionTransitionCommitRequest {
    #[must_use]
    pub(in crate::session) const fn new(
        commit: ChangedTransitionCommit,
        outcome: SessionOperationOutcomeStaging,
        authorization_claim: Option<AuthoringCapabilityClaimV1>,
    ) -> Self {
        Self {
            commit,
            outcome,
            authorization_claim,
        }
    }
}

#[derive(Debug)]
pub(super) struct PreparedChangedSessionTransition {
    pub(super) state: Option<RevisionState>,
    pub(super) observation: SessionDocumentObservationV1,
    pub(super) renderer_admission: RendererAdmittedPending,
    pub(super) effects: SessionTransitionEffects,
    pub(super) commit: ChangedTransitionCommit,
    pub(super) result: Option<SessionOperationResult>,
    pub(super) outcome: Option<SessionOperationOutcomeStaging>,
    pub(super) precommit_overlay: Option<ferrum_render::DocumentPrecommitOverlayV1>,
    pub(super) authorization_claim: Option<AuthoringCapabilityClaimV1>,
}

impl PreparedChangedSessionTransition {
    pub(super) fn consume_authorization_claim(&mut self) {
        if let Some(claim) = self.authorization_claim.take() {
            claim.consume();
        }
    }
}

#[derive(Debug)]
pub(in crate::session) enum SessionOperationOutcomeStaging {
    Standard,
    DirectBond(super::super::direct_bond::DirectBondOutcomeStaging),
    AtomCreated(PersistentId),
    BondCreated(PersistentId),
    MoleculeHydrogensMaterialized(crate::DocumentMoleculeHydrogenMaterializationResultV1),
    CompactGroupMaterialized(crate::DocumentCompactGroupMaterializationResultV1),
    MoleculeInserted {
        molecule_identifier: PersistentId,
        atom_identifiers: Vec<PersistentId>,
        bond_identifiers: Vec<PersistentId>,
    },
    InterchangeRecordBatchInserted(Vec<(PersistentId, Vec<PersistentId>, Vec<PersistentId>)>),
    CatalogMoleculePlacement(
        super::super::catalog_molecule_placement::CatalogMoleculePlacementOutcomeStaging,
    ),
    CreatedPresentationRoot(
        crate::PresentationRootSelectorV1,
        CreatedPresentationRootKind,
    ),
    ReactionCreated(crate::DocumentObjectIdV1),
    ReactionMembershipReplaced(crate::DocumentObjectIdV1),
    ReactionDefinitionDeleted(crate::DocumentObjectIdV1),
}

impl PreparedSessionTransition {
    /// Consume any retained authorization and discard the transition exactly once.
    ///
    /// The caller reaches this only after ownership and all fallible commit
    /// preflight have succeeded, or while terminally retiring the transition.
    pub(super) fn consume_terminal_authorization(&mut self) {
        match &mut self.kind {
            PreparedSessionTransitionKind::NoChange(no_change) => {
                let _ = no_change.result.take();
            }
            PreparedSessionTransitionKind::Changed(changed) => {
                changed.consume_authorization_claim();
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::session) enum ChangedTransitionCommit {
    Append,
    Navigate(HistoryNavigationDirection),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::session) enum HistoryNavigationDirection {
    Undo,
    Redo,
}

/// Deferred document-owned effects applied with one changed transition.
///
/// Routes add effects here instead of mutating the live document during preparation.
#[derive(Debug, Default)]
pub(in crate::session) struct SessionTransitionEffects {
    provisional_token: Option<ProvisionalToken>,
    next_generated_ids: Option<super::super::GeneratedIdSequences>,
}

/// Refusal from combining two document-owned deferred effect sets.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::session) enum SessionTransitionEffectCompositionRefusal {
    /// Both effect sets attempted to consume a provisional token.
    DuplicateProvisionalToken,
    /// Both effect sets attempted to install generated-ID sequences.
    DuplicateGeneratedIds,
}

impl SessionTransitionEffects {
    pub(in crate::session) fn none() -> Self {
        Self::default()
    }

    /// Add a capability consumption to this deferred transition.
    #[must_use]
    pub(in crate::session) fn consuming_provisional_token(
        mut self,
        token: ProvisionalToken,
    ) -> Self {
        self.provisional_token = Some(token);
        self
    }

    /// Add installation of one tentative generated-ID sequence set.
    #[must_use]
    pub(in crate::session) fn installing_generated_ids(
        mut self,
        next_generated_ids: super::super::GeneratedIdSequences,
    ) -> Self {
        self.next_generated_ids = Some(next_generated_ids);
        self
    }

    pub(super) fn compose(
        self,
        extension: Self,
    ) -> Result<Self, SessionTransitionEffectCompositionRefusal> {
        let provisional_token = match (self.provisional_token, extension.provisional_token) {
            (Some(_), Some(_)) => {
                return Err(SessionTransitionEffectCompositionRefusal::DuplicateProvisionalToken);
            }
            (primary, extension) => primary.or(extension),
        };
        let next_generated_ids = match (self.next_generated_ids, extension.next_generated_ids) {
            (Some(_), Some(_)) => {
                return Err(SessionTransitionEffectCompositionRefusal::DuplicateGeneratedIds);
            }
            (primary, extension) => primary.or(extension),
        };
        Ok(Self {
            provisional_token,
            next_generated_ids,
        })
    }

    pub(super) fn verify_provisional_token(
        &self,
        session: &DocumentSession,
    ) -> Result<(), DocumentSessionError> {
        if let Some(token) = &self.provisional_token {
            session
                .admitted_history
                .current()
                .document()
                .verify_provisional_token(token)
                .map_err(super::super::prepared::map_prepared_token_error)?;
        }
        Ok(())
    }

    pub(super) fn consume_provisional_token(&self, session: &mut DocumentSession) {
        if let Some(token) = &self.provisional_token {
            session
                .admitted_history
                .current_mut()
                .document_mut()
                .consume_provisional_token(token)
                .expect(
                    "the immediately preceding capability verification established this invariant",
                );
        }
    }

    pub(super) fn install_generated_ids(&self, session: &mut DocumentSession) {
        if let Some(next_generated_ids) = self.next_generated_ids {
            session.generated_ids = next_generated_ids;
        }
    }
}

impl PreparedSessionTransition {
    /// Return whether this prepared transition was already consumed.
    #[must_use]
    pub fn is_consumed(&self) -> bool {
        match &self.kind {
            PreparedSessionTransitionKind::NoChange(no_change) => no_change.result.is_none(),
            PreparedSessionTransitionKind::Changed(changed) => changed.state.is_none(),
        }
    }

    /// Copy the immutable display facts from one live prepared transition.
    ///
    /// This read-only extraction leaves the transition redeemable by its owner.
    pub fn presentation(
        &self,
    ) -> Result<PreparedSessionTransitionPresentation, PreparedSessionTransitionPresentationRefusal>
    {
        let precommit_overlay = match &self.kind {
            PreparedSessionTransitionKind::NoChange(no_change) if no_change.result.is_some() => {
                None
            }
            PreparedSessionTransitionKind::Changed(changed)
                if changed.state.is_some() && changed.result.is_some() =>
            {
                changed.precommit_overlay.as_ref()
            }
            _ => return Err(PreparedSessionTransitionPresentationRefusal::Consumed),
        };
        Ok(PreparedSessionTransitionPresentation {
            precommit_overlay: precommit_overlay.cloned(),
        })
    }

    pub(crate) fn install_precommit_overlay(
        &mut self,
        overlay: ferrum_render::DocumentPrecommitOverlayV1,
    ) -> Result<(), PreparedSessionTransitionPresentationRefusal> {
        let PreparedSessionTransitionKind::Changed(changed) = &mut self.kind else {
            return Err(PreparedSessionTransitionPresentationRefusal::Consumed);
        };
        if changed.state.is_none() || changed.result.is_none() {
            return Err(PreparedSessionTransitionPresentationRefusal::Consumed);
        }
        changed.precommit_overlay = Some(overlay);
        Ok(())
    }

    pub(crate) fn renderer_precommit_overlay(
        &self,
        request: &ferrum_render::AcceptedRenderOverlayRequestV1,
    ) -> Result<
        ferrum_render::DocumentPrecommitOverlayV1,
        PreparedSessionTransitionPresentationRefusal,
    > {
        let PreparedSessionTransitionKind::Changed(changed) = &self.kind else {
            return Err(PreparedSessionTransitionPresentationRefusal::Consumed);
        };
        if changed.state.is_none() || changed.result.is_none() {
            return Err(PreparedSessionTransitionPresentationRefusal::Consumed);
        }
        changed
            .renderer_admission
            .precommit_overlay(request)
            .map_err(|_| PreparedSessionTransitionPresentationRefusal::Consumed)
    }
}

impl Drop for PreparedSessionTransition {
    fn drop(&mut self) {
        self.consume_terminal_authorization();
    }
}
