//! Authenticated explicit-fragment creation and read-only observation.

use crate::{
    DocumentExplicitFragmentObservationV1, DocumentExplicitFragmentRecordV1, DocumentObjectIdV1,
    DocumentSession, DocumentSessionError, PersistentId, SessionDocumentObservationV1,
    SessionOperationResultV1, TypedDocument, observe_explicit_fragments_v1,
};
use thiserror::Error;

use crate::{
    DocumentMoleculeInspectionErrorV1, direct_projection_molecule_v1,
    verify_molecule_observation_v1,
};

/// Stable schema for exact explicit-fragment observation facts.
pub const DOCUMENT_EXPLICIT_FRAGMENT_SCHEMA_V1: &str = "ferrum-document-explicit-fragment-v1";

/// Immutable creation intent bound to one installed direct molecule observation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentExplicitFragmentRequestV1 {
    expected_revision: u64,
    expected_digest: [u8; 32],
    molecule_id: DocumentObjectIdV1,
    name: String,
    selected_atom_ids: Vec<PersistentId>,
    selected_bond_ids: Vec<PersistentId>,
}

impl DocumentExplicitFragmentRequestV1 {
    /// Capture a named selection of atoms and bonds from one revision and molecule.
    #[must_use]
    pub const fn new(
        expected_revision: u64,
        expected_digest: [u8; 32],
        molecule_id: DocumentObjectIdV1,
        name: String,
        selected_atom_ids: Vec<PersistentId>,
        selected_bond_ids: Vec<PersistentId>,
    ) -> Self {
        Self {
            expected_revision,
            expected_digest,
            molecule_id,
            name,
            selected_atom_ids,
            selected_bond_ids,
        }
    }
    /// Session revision from which the selection was made.
    #[must_use]
    pub const fn expected_revision(&self) -> u64 {
        self.expected_revision
    }
    /// Digest of the retained CDML from which the selection was made.
    #[must_use]
    pub const fn expected_digest(&self) -> &[u8; 32] {
        &self.expected_digest
    }
    /// Durable identifier of the molecule containing all selected members.
    #[must_use]
    pub const fn molecule_id(&self) -> &DocumentObjectIdV1 {
        &self.molecule_id
    }
}

/// Immutable accepted creation facts plus the authoritative changed observation.
#[derive(Clone, Debug, PartialEq)]
pub struct DocumentExplicitFragmentCreateResultV1 {
    record: DocumentExplicitFragmentRecordV1,
    operation: SessionOperationResultV1,
}
impl DocumentExplicitFragmentCreateResultV1 {
    /// Persisted fragment identity and canonical membership after creation.
    #[must_use]
    pub fn record(&self) -> &DocumentExplicitFragmentRecordV1 {
        &self.record
    }
    /// Accepted operation outcome and resulting document observation.
    #[must_use]
    pub fn operation(&self) -> &SessionOperationResultV1 {
        &self.operation
    }
    /// Consume the receipt and take the full accepted session operation result.
    #[must_use]
    pub fn into_operation(self) -> SessionOperationResultV1 {
        self.operation
    }
}

/// Exact read-only metadata facts for one frozen observation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentExplicitFragmentObservationReceiptV1 {
    schema: &'static str,
    source_revision: u64,
    source_digest: [u8; 32],
    facts: DocumentExplicitFragmentObservationV1,
}
impl DocumentExplicitFragmentObservationReceiptV1 {
    /// Versioned schema identifier for this observation receipt.
    #[must_use]
    pub const fn schema(&self) -> &'static str {
        self.schema
    }
    /// Revision of the frozen document used for inspection.
    #[must_use]
    pub const fn source_revision(&self) -> u64 {
        self.source_revision
    }
    /// Digest of the retained CDML used for inspection.
    #[must_use]
    pub const fn source_digest(&self) -> &[u8; 32] {
        &self.source_digest
    }
    /// Recognized explicit fragment records from the frozen source.
    #[must_use]
    pub fn records(&self) -> &[DocumentExplicitFragmentRecordV1] {
        self.facts.records()
    }
    /// Whether recognized fragment elements were retained outside the exact V1 profile.
    #[must_use]
    pub const fn has_retained_fragment_metadata(&self) -> bool {
        self.facts.has_retained_fragment_metadata()
    }
}

/// Failure to observe or author explicit fragment metadata through the session API.
#[derive(Debug, Error)]
pub enum DocumentExplicitFragmentApiErrorV1 {
    /// The observation failed source or molecule identity verification.
    #[error(transparent)]
    Observation(#[from] DocumentMoleculeInspectionErrorV1),
    /// The session refused the requested observation or fragment operation.
    #[error(transparent)]
    Session(#[from] DocumentSessionError),
    /// The frozen CDML could not be reauthenticated as a typed document.
    #[error("explicit fragment observation could not reauthenticate retained CDML: {0}")]
    Document(#[from] crate::TypedDocumentError),
    /// The selection or retained explicit fragment data failed fragment validation.
    #[error(transparent)]
    ExplicitFragment(#[from] crate::explicit_fragment_v1::DocumentExplicitFragmentErrorV1),
}

/// Create exactly one explicit fragment through the authoritative one-use session flow.
///
/// # Errors
///
/// Returns an error if the source observation or molecule cannot be verified,
/// the fragment selection is invalid, or the session refuses the edit.
pub fn create_document_explicit_fragment_v1(
    session: &mut DocumentSession,
    request: DocumentExplicitFragmentRequestV1,
) -> Result<DocumentExplicitFragmentCreateResultV1, DocumentExplicitFragmentApiErrorV1> {
    let observation = session.observe(request.expected_revision)?;
    verify_molecule_observation_v1(
        &observation,
        request.expected_revision,
        &request.expected_digest,
    )?;
    direct_projection_molecule_v1(observation.projection(), &request.molecule_id)?;
    let mut pending = session.prepare_create_explicit_fragment_v1(
        request.expected_revision,
        &request.molecule_id,
        &request.name,
        &request.selected_atom_ids,
        &request.selected_bond_ids,
    )?;
    let record = pending.record().clone();
    let operation =
        session.commit_create_explicit_fragment_v1(request.expected_revision, &mut pending)?;
    Ok(DocumentExplicitFragmentCreateResultV1 { record, operation })
}

/// Observe exact V1 metadata only after revision/digest reauthentication.
///
/// # Errors
///
/// Returns an error if snapshot authentication, typed CDML parsing, or molecule
/// identity projection fails.
pub fn inspect_document_explicit_fragments_v1(
    observation: &SessionDocumentObservationV1,
    expected_revision: u64,
    expected_digest: [u8; 32],
) -> Result<DocumentExplicitFragmentObservationReceiptV1, DocumentExplicitFragmentApiErrorV1> {
    verify_molecule_observation_v1(observation, expected_revision, &expected_digest)?;
    let document = TypedDocument::parse(observation.snapshot().cdml())?;
    Ok(DocumentExplicitFragmentObservationReceiptV1 {
        schema: DOCUMENT_EXPLICIT_FRAGMENT_SCHEMA_V1,
        source_revision: expected_revision,
        source_digest: expected_digest,
        facts: observe_explicit_fragments_v1(&document)?,
    })
}
