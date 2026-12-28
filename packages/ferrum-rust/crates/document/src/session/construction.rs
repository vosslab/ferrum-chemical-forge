//! Authoritative document-session construction paths.

use super::{
    DocumentSession, DocumentSessionError, GeneratedIdSequences, RevisionState, SavedBaseline,
    TypedDocument,
};
use crate::{
    AuthoringCapabilityIssuerV1, PaperOrientationV1, PaperPropertiesPatchV1, PaperPropertyChangeV1,
};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_RENDERER_ADMISSION_ISSUER_V1: AtomicU64 = AtomicU64::new(1);

pub(crate) const EMPTY_DOCUMENT_SOURCE_V1: &str =
    r#"<cdml xmlns="urn:ferrum:cdml" version="26.07"/>"#;

impl DocumentSession {
    /// Create the canonical revision-zero baseline for one new empty CDML document.
    ///
    /// The root namespace and document version are backend-owned. This constructor
    /// does not expose an XML template, assign selectable roots, or assert the
    /// nonempty `authored-26.07` profile.
    pub fn create_empty_document_v1() -> Result<Self, DocumentSessionError> {
        Self::load(EMPTY_DOCUMENT_SOURCE_V1)
    }

    /// Create a clean revision-zero document with a named portrait page from the catalog.
    ///
    /// # Errors
    /// Returns an initial paper error for an unknown name or custom paper, or a load
    /// error if the backend-owned document cannot be admitted.
    pub fn create_empty_document_with_paper_v1(
        paper_type: String,
    ) -> Result<Self, DocumentSessionError> {
        let paper = PaperPropertiesPatchV1::new(vec![
            PaperPropertyChangeV1::Type(paper_type),
            PaperPropertyChangeV1::Orientation(PaperOrientationV1::Portrait),
        ])?;
        let document = TypedDocument::parse(EMPTY_DOCUMENT_SOURCE_V1)
            .and_then(|document| document.with_paper_properties(&paper))
            .map_err(DocumentSessionError::Load)?;
        Self::from_admitted_document(document)
    }

    /// Parse CDML into the sole authoritative retained tree.
    pub fn load(source: &str) -> Result<Self, DocumentSessionError> {
        let document = TypedDocument::parse(source).map_err(DocumentSessionError::Load)?;
        Self::from_admitted_document(document)
    }

    /// Start a revision-zero session from one backend-owned, already admitted document.
    ///
    /// This constructor accepts no source text or external storage. It initializes
    /// the same baseline and history state as [`Self::load`] without reparsing.
    pub fn from_admitted_document(document: TypedDocument) -> Result<Self, DocumentSessionError> {
        let initial =
            RevisionState::from_document(0, document).map_err(DocumentSessionError::Load)?;
        let saved_baseline = SavedBaseline::from_state(&initial);
        Ok(Self {
            depiction_profile: ferrum_render::DepictionProfileV1::ferrum_default(),
            authoring_capability_issuer: AuthoringCapabilityIssuerV1::new(),
            renderer_admission_issuer: NEXT_RENDERER_ADMISSION_ISSUER_V1
                .fetch_add(1, Ordering::Relaxed),
            next_renderer_admission_sequence: 1,
            admitted_history: super::admitted_transition_v1::initial_admitted_history_v1(initial),
            saved_baseline,
            generated_ids: GeneratedIdSequences::initial(),
        })
    }
}
