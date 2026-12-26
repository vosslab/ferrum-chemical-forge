//! Shared immutable contracts for complete-document admission and molecule-label eligibility.
//!
//! # Example
//!
//! Check text segments against the bundled molecule-label repertoire before layout.
//!
//! ```
//! use ferrum_render_contract::{MoleculeLabelTextExclusion, validate_molecule_label_text_segments};
//!
//! assert_eq!(validate_molecule_label_text_segments(["H", "2", "O"]), Ok(()));
//! assert_eq!(
//!     validate_molecule_label_text_segments(["H", "2\tO"]),
//!     Err(MoleculeLabelTextExclusion::ForbiddenControlScalar {
//!         run_index: 1,
//!         scalar_index: 1,
//!     }),
//! );
//! ```

mod complete_document_admission_v1;
mod molecule_label_font_contract;
pub use complete_document_admission_v1::{
    AllowedNonvisualRootReasonV1, COMPLETE_DOCUMENT_ADMISSION_SCHEMA_V1,
    CandidateDerivationFailureV1, CompleteDocumentSourceFenceV1, CompleteRenderAdmissionRefusalV1,
    CompleteRenderPendingIdentityV1, CompleteRenderPrimitiveV1, CompleteRenderRootCandidateV1,
    CompleteRenderRootClassV1, CompleteRenderRootIdentityV1, CompleteRenderRootLoweringV1,
    DocumentCompleteRenderCandidateV1, RefusedRootReasonV1,
};
pub use molecule_label_font_contract::{
    MOLECULE_LABEL_RESOURCE_ID, MOLECULE_LABEL_SHA256, MoleculeLabelScalarCapability,
    MoleculeLabelTextExclusion, classify_molecule_label_scalar,
    validate_molecule_label_text_segments,
};
