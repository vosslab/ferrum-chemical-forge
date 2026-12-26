//! Product-level document operations that do not require a delivery adapter.

use ferrum_geometry::Point2;
use thiserror::Error;

use crate::{
    DocumentClipboardCutErrorV1, DocumentClipboardCutPlanV1, DocumentClipboardPasteErrorV1,
    DocumentClipboardPastePlanV1, DocumentClipboardPasteResultV1, DocumentClipboardSelectionV1,
    DocumentMoleculeInspectionErrorV1, DocumentObjectIdV1, DocumentSession, DocumentSessionError,
    DocumentUserTemplateErrorV1, DocumentUserTemplatePlanV1, DocumentUserTemplateResultV1,
    PersistentId, PreparedLinearFormConvertResultV1, SessionDocumentObservationV1,
    SessionOperation, SessionOperationResultV1, SessionOperationV1, XmlInputBudgetV1,
    direct_projection_molecule_v1, prepare_document_clipboard_cut_v1,
    prepare_document_clipboard_paste_v1, prepare_document_user_template_v1,
    verify_molecule_observation_v1,
};

/// Versioned profile name for the product-level clipboard paste defaults.
pub const DOCUMENT_CLIPBOARD_PASTE_PROFILE_V1: &str = "ferrum-document-clipboard-paste-profile-v1";
/// Fixed paste offset in document points, as `(dx, dy)`.
pub const DOCUMENT_CLIPBOARD_PASTE_TRANSLATION_V1: (f64, f64) = (20.0, 20.0);
/// Versioned profile name for the product-level user-template defaults.
pub const DOCUMENT_USER_TEMPLATE_PROFILE_V1: &str = "ferrum-document-user-template-profile-v1";

/// Shared XML limits for pasted fragments and user templates.
#[must_use]
pub const fn document_operation_budget_v1() -> XmlInputBudgetV1 {
    XmlInputBudgetV1 {
        max_utf8_bytes: 16 * 1024 * 1024,
        max_elements: 262_144,
        max_depth: 64,
        max_attributes: 1_048_576,
        max_text_bytes: 8 * 1024 * 1024,
    }
}

/// XML limits used when preparing a document clipboard paste.
#[must_use]
pub const fn document_clipboard_paste_budget_v1() -> XmlInputBudgetV1 {
    document_operation_budget_v1()
}

/// Prepare an extracted clipboard fragment and the matching deletion plan from a frozen selection.
///
/// # Errors
///
/// Returns a cut error if the selection cannot be verified, extracted, or lowered to one supported deletion.
pub fn prepare_clipboard_cut_v1(
    observation: &SessionDocumentObservationV1,
    selection: DocumentClipboardSelectionV1,
) -> Result<DocumentClipboardCutPlanV1, DocumentClipboardCutErrorV1> {
    prepare_document_clipboard_cut_v1(observation, selection)
}

/// Failure to apply a previously prepared clipboard cut.
#[derive(Debug, Error)]
pub enum DocumentClipboardCutApplyErrorV1 {
    /// The session refused to commit the plan at the requested revision and digest.
    #[error(transparent)]
    Session(#[from] DocumentSessionError),
}

/// Apply the prepared deletion through the authoritative session.
///
/// # Errors
///
/// Returns a session error if the fence is stale or the requested deletion is refused.
pub fn apply_clipboard_cut_v1(
    session: &mut DocumentSession,
    expected_revision: u64,
    expected_digest: &[u8; 32],
    plan: &DocumentClipboardCutPlanV1,
) -> Result<SessionOperationResultV1, DocumentClipboardCutApplyErrorV1> {
    session
        .cut_document_clipboard_v1(expected_revision, expected_digest, plan)
        .map_err(Into::into)
}

/// Parse clipboard CDML under the product paste profile.
///
/// # Errors
///
/// Rejects inputs outside the XML budget or the admitted clipboard fragment profile.
pub fn prepare_clipboard_paste_v1(
    source: &str,
) -> Result<DocumentClipboardPastePlanV1, DocumentClipboardPasteErrorV1> {
    prepare_document_clipboard_paste_v1(source, document_clipboard_paste_budget_v1())
}

/// Failure to apply a previously prepared clipboard paste.
#[derive(Debug, Error)]
pub enum DocumentClipboardPasteApplyErrorV1 {
    /// The session could not insert the remapped roots at the requested document state.
    #[error(transparent)]
    Session(#[from] DocumentSessionError),
}

/// Insert clipboard roots with remapped identities and the product's fixed paste offset.
///
/// # Errors
///
/// Returns a session error if the fence is stale or the translated insertion is refused.
pub fn apply_clipboard_paste_v1(
    session: &mut DocumentSession,
    expected_revision: u64,
    expected_digest: &[u8; 32],
    plan: &DocumentClipboardPastePlanV1,
) -> Result<DocumentClipboardPasteResultV1, DocumentClipboardPasteApplyErrorV1> {
    let (dx, dy) = DOCUMENT_CLIPBOARD_PASTE_TRANSLATION_V1;
    session
        .paste_document_clipboard_v1(expected_revision, expected_digest, plan, dx, dy)
        .map_err(Into::into)
}

/// XML limits used when preparing a user template.
#[must_use]
pub const fn document_user_template_budget_v1() -> XmlInputBudgetV1 {
    document_operation_budget_v1()
}

/// Prepare a user-authored molecule template under the product profile.
///
/// # Errors
///
/// Rejects inputs outside the XML budget or the admitted template profile.
pub fn prepare_user_template_v1(
    source: &str,
) -> Result<DocumentUserTemplatePlanV1, DocumentUserTemplateErrorV1> {
    prepare_document_user_template_v1(source, document_user_template_budget_v1())
}

/// Failure to insert a previously prepared user template.
#[derive(Debug, Error)]
pub enum DocumentUserTemplateApplyErrorV1 {
    /// The session could not place the template at the requested document state.
    #[error(transparent)]
    Session(#[from] DocumentSessionError),
}

/// Place the prepared molecule template at an anchor in document coordinates.
///
/// # Errors
///
/// Returns a session error if the fence is stale or the anchored insertion is refused.
pub fn apply_user_template_v1(
    session: &mut DocumentSession,
    expected_revision: u64,
    expected_digest: &[u8; 32],
    plan: &DocumentUserTemplatePlanV1,
    anchor: Point2,
) -> Result<DocumentUserTemplateResultV1, DocumentUserTemplateApplyErrorV1> {
    session
        .insert_document_user_template_v1(expected_revision, expected_digest, plan, anchor)
        .map_err(Into::into)
}

/// Immutable exact intent for one direct-root authored-name replacement or clear.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentMoleculeNameRequestV1 {
    expected_revision: u64,
    expected_digest: [u8; 32],
    molecule_id: DocumentObjectIdV1,
    name: String,
}

impl DocumentMoleculeNameRequestV1 {
    /// Bind an authored name or clear request to a molecule and the source observation.
    #[must_use]
    pub const fn new(
        expected_revision: u64,
        expected_digest: [u8; 32],
        molecule_id: DocumentObjectIdV1,
        name: String,
    ) -> Self {
        Self {
            expected_revision,
            expected_digest,
            molecule_id,
            name,
        }
    }
    /// Session revision from which the molecule was selected.
    #[must_use]
    pub const fn expected_revision(&self) -> u64 {
        self.expected_revision
    }
    /// Retained CDML digest paired with the source revision.
    #[must_use]
    pub const fn expected_digest(&self) -> &[u8; 32] {
        &self.expected_digest
    }
    /// Durable identifier of the selected direct-root molecule.
    #[must_use]
    pub const fn molecule_id(&self) -> &DocumentObjectIdV1 {
        &self.molecule_id
    }
    /// Replacement name. An empty value clears the stored name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// The name edit failed observation verification or session commit.
#[derive(Debug, Error)]
pub enum DocumentMoleculeNameErrorV1 {
    /// The document observation or its direct-root molecule selector failed verification.
    #[error(transparent)]
    Observation(#[from] DocumentMoleculeInspectionErrorV1),
    /// The session refused the observation or name edit.
    #[error(transparent)]
    Session(#[from] DocumentSessionError),
}

/// Replace or clear one exact direct-root molecule name in the authoritative session.
///
/// # Errors
///
/// Returns an error if the revision, digest, or molecule identity cannot be
/// verified or the session refuses the requested name change.
pub fn set_document_molecule_name_v1(
    session: &mut DocumentSession,
    request: DocumentMoleculeNameRequestV1,
) -> Result<SessionOperationResultV1, DocumentMoleculeNameErrorV1> {
    let observation = session.observe(request.expected_revision)?;
    verify_molecule_observation_v1(
        &observation,
        request.expected_revision,
        &request.expected_digest,
    )?;
    direct_projection_molecule_v1(observation.projection(), &request.molecule_id)?;
    let name = (!request.name.is_empty()).then_some(request.name);
    session
        .apply_document_operation_v1(
            request.expected_revision,
            SessionOperation::V1(SessionOperationV1::SetMoleculeName {
                molecule_id: request.molecule_id,
                name,
            }),
        )
        .map_err(Into::into)
}

/// Immutable exact intent for one direct-root linear-form conversion.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentLinearFormRequestV1 {
    expected_revision: u64,
    expected_digest: [u8; 32],
    molecule_id: DocumentObjectIdV1,
    selected_atom_ids: Vec<PersistentId>,
}

impl DocumentLinearFormRequestV1 {
    /// Bind one selected atom path and molecule to the exact source observation.
    #[must_use]
    pub const fn new(
        expected_revision: u64,
        expected_digest: [u8; 32],
        molecule_id: DocumentObjectIdV1,
        selected_atom_ids: Vec<PersistentId>,
    ) -> Self {
        Self {
            expected_revision,
            expected_digest,
            molecule_id,
            selected_atom_ids,
        }
    }
    /// Session revision from which the path was selected.
    #[must_use]
    pub const fn expected_revision(&self) -> u64 {
        self.expected_revision
    }
    /// Retained CDML digest paired with the source revision.
    #[must_use]
    pub const fn expected_digest(&self) -> &[u8; 32] {
        &self.expected_digest
    }
    /// Durable identifier of the molecule containing the path.
    #[must_use]
    pub const fn molecule_id(&self) -> &DocumentObjectIdV1 {
        &self.molecule_id
    }
    /// Persistent atom selectors supplied for the linear-form conversion.
    #[must_use]
    pub fn selected_atom_ids(&self) -> &[PersistentId] {
        &self.selected_atom_ids
    }
}

/// Accepted linear-form outcome with its resulting document observation.
#[derive(Debug)]
pub enum DocumentLinearFormResultV1 {
    /// The converted geometry was committed as a document change.
    Changed(SessionOperationResultV1),
    /// The accepted request required no document edit.
    NoChange(SessionOperationResultV1),
}
impl DocumentLinearFormResultV1 {
    /// Borrow the authoritative session result for either outcome.
    #[must_use]
    pub fn operation_result(&self) -> &SessionOperationResultV1 {
        match self {
            Self::Changed(result) | Self::NoChange(result) => result,
        }
    }
    /// Consume the outcome and return its authoritative session result.
    #[must_use]
    pub fn into_operation_result(self) -> SessionOperationResultV1 {
        match self {
            Self::Changed(result) | Self::NoChange(result) => result,
        }
    }
}

/// The path conversion failed observation verification, preparation, or commit.
#[derive(Debug, Error)]
pub enum DocumentLinearFormErrorV1 {
    /// The observation or selected molecule failed source identity verification.
    #[error(transparent)]
    Observation(#[from] DocumentMoleculeInspectionErrorV1),
    /// The session refused observation, conversion preparation, or commit.
    #[error(transparent)]
    Session(#[from] DocumentSessionError),
}

/// Convert one exact selected-atom path immediately in the authoritative session.
///
/// # Errors
///
/// Returns an error if the observation cannot be verified, the selection cannot
/// be lowered to a linear-form operation, or the session refuses the candidate.
pub fn convert_document_linear_form_v1(
    session: &mut DocumentSession,
    request: DocumentLinearFormRequestV1,
) -> Result<DocumentLinearFormResultV1, DocumentLinearFormErrorV1> {
    let observation = session.observe(request.expected_revision)?;
    verify_molecule_observation_v1(
        &observation,
        request.expected_revision,
        &request.expected_digest,
    )?;
    direct_projection_molecule_v1(observation.projection(), &request.molecule_id)?;
    match session.prepare_convert_linear_form_v1(
        request.expected_revision,
        &request.molecule_id,
        &request.selected_atom_ids,
    )? {
        PreparedLinearFormConvertResultV1::NoChange(result) => {
            Ok(DocumentLinearFormResultV1::NoChange(*result))
        }
        PreparedLinearFormConvertResultV1::Pending(mut pending) => session
            .commit_convert_linear_form_v1(request.expected_revision, &mut pending)
            .map(DocumentLinearFormResultV1::Changed)
            .map_err(Into::into),
    }
}
