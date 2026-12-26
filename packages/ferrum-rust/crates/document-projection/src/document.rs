//! Outer immutable document-projection aggregate and provenance.

use std::collections::BTreeSet;

use serde::Serialize;
use thiserror::Error;

use crate::{
    DocumentObjectIdV1, DrawingStandardV1, MoleculeProjectionV1, PaperLayoutProjectionV1,
    PresentationProjectionIssueCodeV1, PresentationRecordKindV1, PresentationStackProjectionV1,
    ProjectionIssueV1,
};

/// Stable schema identifier for [`DocumentProjectionV1`].
pub const DOCUMENT_PROJECTION_SCHEMA_V1: &str = "ferrum-document-projection-v1";

/// Snapshot provenance for one immutable document projection.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentProjectionProvenanceV1 {
    revision: u64,
    digest: [u8; 32],
    is_dirty: bool,
}

impl DocumentProjectionProvenanceV1 {
    /// Capture the revision, digest, and unsaved-change status of the same source snapshot.
    #[must_use]
    pub const fn new(revision: u64, digest: [u8; 32], is_dirty: bool) -> Self {
        Self {
            revision,
            digest,
            is_dirty,
        }
    }

    /// Return the source revision for correlating observations within a document session.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    /// Return the digest supplied by the owning document snapshot.
    #[must_use]
    pub const fn digest(&self) -> &[u8; 32] {
        &self.digest
    }

    /// Return whether the source snapshot has unsaved changes.
    #[must_use]
    pub const fn is_dirty(&self) -> bool {
        self.is_dirty
    }
}

/// Failure while composing immutable values from one snapshot.
#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum DocumentProjectionV1Error {
    /// The presentation stack refers to a different revision.
    #[error("presentation stack revision differs from document projection provenance")]
    PresentationRevisionMismatch,
    /// The presentation stack carries a different snapshot digest.
    #[error("presentation stack digest differs from document projection provenance")]
    PresentationDigestMismatch,
    #[error(
        "document direct-root paint order must strictly increase: {previous_paint_order} before {paint_order}"
    )]
    /// The document-wide paint sequence repeated a position or moved backwards.
    UnorderedDirectRootPaintOrder {
        /// Paint position of the preceding root.
        previous_paint_order: u32,
        /// Paint position of the first out-of-order root.
        paint_order: u32,
    },
    /// A durable target appears more than once in the direct-root inventory.
    #[error("document direct-root durable target is duplicated: {document_object_id}")]
    DuplicateDirectRootDocumentObjectId {
        /// Stable wire spelling of the repeated durable target.
        document_object_id: String,
    },
    /// The requested carrier marks refer to a molecule absent from this projection.
    #[error("stereo depiction names a molecule outside this projection: {molecule_id}")]
    StereoDepictionMoleculeMissing {
        /// Stable wire spelling of the requested molecule ID.
        molecule_id: String,
    },
}

/// Closed direct-root category assigned by the document-wide ordering authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentDirectRootKindV1 {
    /// A molecular structure directly under the document root.
    Molecule,
    /// A supported presentation root with a projected display record.
    Presentation(PresentationRecordKindV1),
    /// A retained presentation root whose display projection was rejected.
    RejectedPresentation(PresentationProjectionIssueCodeV1),
}

/// One durable direct-root target at its exact document-wide paint position.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DocumentDirectRootV1 {
    document_object_id: DocumentObjectIdV1,
    paint_order: u32,
    kind: DocumentDirectRootKindV1,
}

impl DocumentDirectRootV1 {
    /// Pair a durable direct-root identity with its assigned paint position and category.
    #[must_use]
    pub const fn new(
        document_object_id: DocumentObjectIdV1,
        paint_order: u32,
        kind: DocumentDirectRootKindV1,
    ) -> Self {
        Self {
            document_object_id,
            paint_order,
            kind,
        }
    }

    /// Return the durable ID used for operations on this root.
    #[must_use]
    pub const fn document_object_id(&self) -> &DocumentObjectIdV1 {
        &self.document_object_id
    }

    /// Return the position across both structure and presentation roots.
    #[must_use]
    pub const fn paint_order(&self) -> u32 {
        self.paint_order
    }

    /// Return the projection outcome for this direct root.
    #[must_use]
    pub const fn kind(&self) -> DocumentDirectRootKindV1 {
        self.kind
    }
}

/// Immutable V1 projection from one authoritative document snapshot.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DocumentProjectionV1 {
    schema: &'static str,
    provenance: DocumentProjectionProvenanceV1,
    drawing_standard: Option<DrawingStandardV1>,
    paper_layout: PaperLayoutProjectionV1,
    molecules: Vec<MoleculeProjectionV1>,
    direct_roots: Vec<DocumentDirectRootV1>,
    presentation_stack: PresentationStackProjectionV1,
    issues: Vec<ProjectionIssueV1>,
}

impl DocumentProjectionV1 {
    /// Construct one complete immutable projection with a single snapshot provenance.
    ///
    /// # Errors
    ///
    /// Returns an error if the presentation stack's revision or digest differs from
    /// the supplied provenance or if the direct-root list repeats an ID or fails to
    /// increase strictly in paint order.
    pub fn try_new(
        provenance: DocumentProjectionProvenanceV1,
        drawing_standard: Option<DrawingStandardV1>,
        paper_layout: PaperLayoutProjectionV1,
        molecules: Vec<MoleculeProjectionV1>,
        direct_roots: Vec<DocumentDirectRootV1>,
        presentation_stack: PresentationStackProjectionV1,
        issues: Vec<ProjectionIssueV1>,
    ) -> Result<Self, DocumentProjectionV1Error> {
        if presentation_stack.revision() != provenance.revision() {
            return Err(DocumentProjectionV1Error::PresentationRevisionMismatch);
        }
        if presentation_stack.digest() != provenance.digest() {
            return Err(DocumentProjectionV1Error::PresentationDigestMismatch);
        }
        validate_direct_roots(&direct_roots)?;
        Ok(Self {
            schema: DOCUMENT_PROJECTION_SCHEMA_V1,
            provenance,
            drawing_standard,
            paper_layout,
            molecules,
            direct_roots,
            presentation_stack,
            issues,
        })
    }

    /// Return the schema tag serialized with this projection.
    #[must_use]
    pub const fn schema(&self) -> &'static str {
        self.schema
    }

    /// Return the source revision for correlating related observations.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.provenance.revision()
    }

    /// Return the source digest for checking snapshot provenance.
    #[must_use]
    pub const fn digest(&self) -> &[u8; 32] {
        self.provenance.digest()
    }

    /// Return whether the source snapshot has unsaved changes.
    #[must_use]
    pub const fn is_dirty(&self) -> bool {
        self.provenance.is_dirty()
    }

    /// Return the extracted drawing standard, if the snapshot supplies one.
    #[must_use]
    pub fn drawing_standard(&self) -> Option<&DrawingStandardV1> {
        self.drawing_standard.as_ref()
    }

    /// Return the snapshot's resolved paper attributes and scene page geometry.
    #[must_use]
    pub const fn paper_layout(&self) -> &PaperLayoutProjectionV1 {
        &self.paper_layout
    }

    /// Return the projected molecular structures. Use [Self::direct_roots] for paint
    /// order across structures and presentation records.
    #[must_use]
    pub fn molecules(&self) -> &[MoleculeProjectionV1] {
        &self.molecules
    }

    /// Return durable direct-root targets in exact document-wide paint order.
    #[must_use]
    pub fn direct_roots(&self) -> &[DocumentDirectRootV1] {
        &self.direct_roots
    }

    /// Return the snapshot's presentation roots, bracket pairs, and rendering issues.
    #[must_use]
    pub const fn presentation_stack(&self) -> &PresentationStackProjectionV1 {
        &self.presentation_stack
    }

    /// Return general source diagnostics outside the presentation stack's issue list.
    #[must_use]
    pub fn issues(&self) -> &[ProjectionIssueV1] {
        &self.issues
    }

    /// Attach resolved E/Z drawing facts to one existing molecule projection.
    ///
    /// # Errors
    ///
    /// Returns [DocumentProjectionV1Error::StereoDepictionMoleculeMissing] when
    /// the supplied durable ID is absent from the projected molecule inventory.
    pub fn with_molecule_double_bond_carrier_marks(
        mut self,
        molecule_id: &crate::DocumentObjectIdV1,
        marks: Vec<crate::DoubleBondCarrierMarkProjectionV1>,
    ) -> Result<Self, DocumentProjectionV1Error> {
        let Some(molecule) = self
            .molecules
            .iter_mut()
            .find(|molecule| molecule.document_object_id() == molecule_id)
        else {
            return Err(DocumentProjectionV1Error::StereoDepictionMoleculeMissing {
                molecule_id: molecule_id.as_str().to_owned(),
            });
        };
        *molecule = molecule.clone().with_double_bond_carrier_marks(marks);
        Ok(self)
    }
}

fn validate_direct_roots(
    direct_roots: &[DocumentDirectRootV1],
) -> Result<(), DocumentProjectionV1Error> {
    let mut previous_paint_order = None;
    let mut document_object_ids = BTreeSet::new();
    for direct_root in direct_roots {
        if let Some(previous_paint_order) = previous_paint_order
            && direct_root.paint_order() <= previous_paint_order
        {
            return Err(DocumentProjectionV1Error::UnorderedDirectRootPaintOrder {
                previous_paint_order,
                paint_order: direct_root.paint_order(),
            });
        }
        if !document_object_ids.insert(direct_root.document_object_id().as_str()) {
            return Err(
                DocumentProjectionV1Error::DuplicateDirectRootDocumentObjectId {
                    document_object_id: direct_root.document_object_id().as_str().to_owned(),
                },
            );
        }
        previous_paint_order = Some(direct_root.paint_order());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        DOCUMENT_PROJECTION_SCHEMA_V1, DocumentDirectRootKindV1, DocumentDirectRootV1,
        DocumentProjectionProvenanceV1, DocumentProjectionV1, DocumentProjectionV1Error,
    };
    use crate::{
        DocumentObjectIdV1, PaperAttributesV1, PaperLayoutFactsV1, PaperLayoutProjectionV1,
        PaperOrientationV1, PaperPageV1, PositiveFiniteV1, PresentationRecordKindV1,
        PresentationStackProjectionV1, ViewportAttributesV1,
    };

    fn stack(revision: u64, digest: [u8; 32]) -> PresentationStackProjectionV1 {
        PresentationStackProjectionV1::new(revision, digest, Vec::new(), Vec::new(), Vec::new())
            .expect("an empty presentation stack is valid")
    }

    fn aggregate(
        provenance: DocumentProjectionProvenanceV1,
        presentation_stack: PresentationStackProjectionV1,
    ) -> Result<DocumentProjectionV1, DocumentProjectionV1Error> {
        DocumentProjectionV1::try_new(
            provenance,
            None,
            paper_layout(),
            Vec::new(),
            Vec::new(),
            presentation_stack,
            Vec::new(),
        )
    }

    fn paper_layout() -> PaperLayoutProjectionV1 {
        PaperLayoutProjectionV1::new(
            0,
            [0; 32],
            PaperLayoutFactsV1 {
                paper_present: false,
                paper_attributes: PaperAttributesV1::default(),
                effective_paper_attributes: PaperAttributesV1::default(),
                viewport_attributes: ViewportAttributesV1::default(),
                default_type: "A4".to_owned(),
                default_orientation: PaperOrientationV1::Portrait,
                page: PaperPageV1::from_resolved_dimensions(
                    PositiveFiniteV1::new(210.0).expect("A4 width is positive"),
                    PositiveFiniteV1::new(297.0).expect("A4 height is positive"),
                    PaperOrientationV1::Portrait,
                    None,
                )
                .expect("A4 dimensions have finite scene bounds"),
            },
        )
    }

    #[test]
    fn aggregate_keeps_schema_and_authoritative_provenance() {
        let projection = aggregate(
            DocumentProjectionProvenanceV1::new(7, [3; 32], true),
            stack(7, [3; 32]),
        )
        .expect("matching snapshot provenance is valid");

        assert_eq!(projection.schema(), DOCUMENT_PROJECTION_SCHEMA_V1);
        assert_eq!(projection.revision(), 7);
        assert_eq!(projection.digest(), &[3; 32]);
        assert!(projection.is_dirty());
    }

    #[test]
    fn aggregate_refuses_stack_revision_from_another_snapshot() {
        assert_eq!(
            aggregate(
                DocumentProjectionProvenanceV1::new(7, [3; 32], false),
                stack(8, [3; 32]),
            ),
            Err(DocumentProjectionV1Error::PresentationRevisionMismatch)
        );
    }

    #[test]
    fn aggregate_refuses_stack_digest_from_another_snapshot() {
        assert_eq!(
            aggregate(
                DocumentProjectionProvenanceV1::new(7, [3; 32], false),
                stack(7, [4; 32]),
            ),
            Err(DocumentProjectionV1Error::PresentationDigestMismatch)
        );
    }

    #[test]
    fn aggregate_owns_sparse_document_wide_direct_root_paint_order() {
        let molecule_id = DocumentObjectIdV1::from_entropy_bytes([1; 16]);
        let presentation_id = DocumentObjectIdV1::from_entropy_bytes([2; 16]);
        let projection = DocumentProjectionV1::try_new(
            DocumentProjectionProvenanceV1::new(7, [3; 32], false),
            None,
            paper_layout(),
            Vec::new(),
            vec![
                DocumentDirectRootV1::new(
                    molecule_id.clone(),
                    3,
                    DocumentDirectRootKindV1::Molecule,
                ),
                DocumentDirectRootV1::new(
                    presentation_id.clone(),
                    8,
                    DocumentDirectRootKindV1::Presentation(PresentationRecordKindV1::Text),
                ),
            ],
            stack(7, [3; 32]),
            Vec::new(),
        )
        .expect("strictly ordered durable direct roots are valid");

        assert_eq!(
            projection.direct_roots()[0].document_object_id(),
            &molecule_id
        );
        assert_eq!(projection.direct_roots()[1].paint_order(), 8);
        assert_eq!(
            projection.direct_roots()[1].kind(),
            DocumentDirectRootKindV1::Presentation(PresentationRecordKindV1::Text)
        );
    }

    #[test]
    fn aggregate_refuses_unordered_or_duplicate_direct_root_targets() {
        let root_id = DocumentObjectIdV1::from_entropy_bytes([1; 16]);
        let unordered = DocumentProjectionV1::try_new(
            DocumentProjectionProvenanceV1::new(7, [3; 32], false),
            None,
            paper_layout(),
            Vec::new(),
            vec![
                DocumentDirectRootV1::new(root_id.clone(), 8, DocumentDirectRootKindV1::Molecule),
                DocumentDirectRootV1::new(
                    DocumentObjectIdV1::from_entropy_bytes([2; 16]),
                    3,
                    DocumentDirectRootKindV1::Molecule,
                ),
            ],
            stack(7, [3; 32]),
            Vec::new(),
        );
        assert!(matches!(
            unordered,
            Err(DocumentProjectionV1Error::UnorderedDirectRootPaintOrder { .. })
        ));

        let duplicate = DocumentProjectionV1::try_new(
            DocumentProjectionProvenanceV1::new(7, [3; 32], false),
            None,
            paper_layout(),
            Vec::new(),
            vec![
                DocumentDirectRootV1::new(root_id.clone(), 3, DocumentDirectRootKindV1::Molecule),
                DocumentDirectRootV1::new(root_id, 8, DocumentDirectRootKindV1::Molecule),
            ],
            stack(7, [3; 32]),
            Vec::new(),
        );
        assert!(matches!(
            duplicate,
            Err(DocumentProjectionV1Error::DuplicateDirectRootDocumentObjectId { .. })
        ));
    }
}
