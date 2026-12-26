//! Public fenced contract for materializing one typed compact group.

use thiserror::Error;

use crate::DocumentObjectIdV1;

/// One exact-document request to replace an attached typed compact group.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentCompactGroupMaterializationRequestV1 {
    expected_revision: u64,
    expected_digest: [u8; 32],
    molecule_id: DocumentObjectIdV1,
    compact_group_id: DocumentObjectIdV1,
}

/// Closed reasons durable live targets cannot lower to one compact-group request.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum DocumentCompactGroupMaterializationTargetErrorV1 {
    /// The requested molecule ID is absent from the current document.
    #[error("selected molecule does not occur in the current document")]
    UnknownMolecule,
    /// The selected record cannot be resolved as a typed molecule.
    #[error("selected molecule is not a typed molecule")]
    InvalidMolecule,
    /// The group ID does not identify a child of the requested molecule.
    #[error("selected compact group does not occur in the selected molecule")]
    UnknownOrForeignCompactGroup,
    /// The selected child is outside the typed compact-group class.
    #[error("selected target is not a typed compact group")]
    InvalidCompactGroup,
}

impl DocumentCompactGroupMaterializationRequestV1 {
    /// Bind the selected molecule and compact group to the source observation.
    #[must_use]
    pub const fn new(
        expected_revision: u64,
        expected_digest: [u8; 32],
        molecule_id: DocumentObjectIdV1,
        compact_group_id: DocumentObjectIdV1,
    ) -> Self {
        Self {
            expected_revision,
            expected_digest,
            molecule_id,
            compact_group_id,
        }
    }
    /// Expected session revision at the start of materialization.
    #[must_use]
    pub const fn expected_revision(&self) -> u64 {
        self.expected_revision
    }
    /// Expected digest of the retained CDML for that revision.
    #[must_use]
    pub const fn expected_digest(&self) -> &[u8; 32] {
        &self.expected_digest
    }
    /// Durable identifier of the molecule containing the group.
    #[must_use]
    pub const fn molecule_id(&self) -> &DocumentObjectIdV1 {
        &self.molecule_id
    }
    /// Durable identifier of the compact group to replace.
    #[must_use]
    pub const fn compact_group_id(&self) -> &DocumentObjectIdV1 {
        &self.compact_group_id
    }
}

/// Closed reasons the source compact group cannot become ordinary editable chemistry.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum DocumentCompactGroupMaterializationRefusalV1 {
    /// The source revision differs from the current session revision.
    #[error("document revision is stale")]
    StaleObservation,
    /// The current retained CDML digest differs from the request digest.
    #[error("document digest is stale")]
    DigestMismatch,
    /// The selected group is absent or is outside a supported direct molecule.
    #[error("compact-group target is not one typed direct molecule child")]
    InvalidTarget,
    /// The catalog entry has no supported explicit atom-and-bond recipe.
    #[error("compact-group recipe is not available")]
    UnsupportedRecipe,
    /// The exterior bonds cannot be rebound to valid recipe attachment atoms.
    #[error("compact-group exterior bond topology is invalid")]
    InvalidTopology,
    /// Candidate identity allocation or binding produced invalid IDs.
    #[error("compact-group candidate IDs are invalid")]
    InvalidCandidate,
    /// The prepared candidate failed renderer admission.
    #[error("compact-group candidate was refused by renderer admission")]
    RendererAdmission,
}

/// Durable identities from one committed materialization.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentCompactGroupMaterializationResultV1 {
    molecule_id: DocumentObjectIdV1,
    compact_group_id: DocumentObjectIdV1,
    focus_atom_id: DocumentObjectIdV1,
}

impl DocumentCompactGroupMaterializationResultV1 {
    pub(crate) const fn new(
        molecule_id: DocumentObjectIdV1,
        compact_group_id: DocumentObjectIdV1,
        focus_atom_id: DocumentObjectIdV1,
    ) -> Self {
        Self {
            molecule_id,
            compact_group_id,
            focus_atom_id,
        }
    }
    /// Durable identifier of the molecule updated by materialization.
    #[must_use]
    pub const fn molecule_id(&self) -> &DocumentObjectIdV1 {
        &self.molecule_id
    }
    /// Durable identifier of the compact group replaced by materialization.
    #[must_use]
    pub const fn compact_group_id(&self) -> &DocumentObjectIdV1 {
        &self.compact_group_id
    }
    /// Durable identifier of the explicit atom to focus after the replacement.
    #[must_use]
    pub const fn focus_atom_id(&self) -> &DocumentObjectIdV1 {
        &self.focus_atom_id
    }
}
