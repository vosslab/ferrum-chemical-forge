//! Renderer-backed gestures and selection for a live Ferrum document.
//!
//! Presentation gestures capture source facts, issue previews, and resolve
//! accepted previews into document transition requests. The document session
//! owns admission, commit, and history. [`RenderInteractionSessionV1`] also
//! issues fenced root and structure selections from renderer evidence.
//!
//! A vector gesture can issue a transition request after the caller accepts
//! its preview.
//!
//! ```
//! use ferrum_document::{DocumentFenceV1, DocumentSession, PresentationGesturePoint2V1};
//! use ferrum_document_render::{
//!     PresentationVectorKindV1, begin_presentation_vector_gesture_v1,
//!     preview_presentation_vector_gesture_v1, resolve_presentation_vector_gesture_v1,
//! };
//!
//! let session = DocumentSession::load(
//!     r#"<cdml xmlns="urn:ferrum:cdml" version="26.07"/>"#,
//! )?;
//! let snapshot = session.snapshot()?;
//! let fence = DocumentFenceV1::new(snapshot.revision(), *snapshot.digest());
//! let start = PresentationGesturePoint2V1::new(0.0, 0.0)?;
//! let end = PresentationGesturePoint2V1::new(20.0, 10.0)?;
//! let gesture = begin_presentation_vector_gesture_v1(
//!     &session,
//!     fence,
//!     PresentationVectorKindV1::Rectangle,
//!     start,
//! )?;
//! let preview = preview_presentation_vector_gesture_v1(&session, &gesture, end)?;
//! // Draw preview.overlay() and resolve after the caller accepts that geometry.
//! let request = resolve_presentation_vector_gesture_v1(&session, gesture, preview)?;
//! // The document session prepares and commits this request.
//! # let _ = request;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod curved_electron_arrow_gesture_v1;
mod curved_equilibrium_arrow_gesture_v1;
mod direct_bond_admission;
mod direct_bond_lifecycle;
mod direct_bond_pointer;
mod direct_bond_probe_resolution;
mod presentation_gesture_fence;
mod presentation_path_gesture_v1;
mod presentation_vector_gesture_v1;
mod render_interaction_v1;

pub use curved_electron_arrow_gesture_v1::{
    CurvedElectronArrowGestureCategoryV1, CurvedElectronArrowGestureErrorV1,
    CurvedElectronArrowGestureRecoveryV1, CurvedElectronArrowGestureV1,
    CurvedElectronArrowPreviewV1, CurvedNormalReactionArrowGestureCategoryV1,
    CurvedNormalReactionArrowGestureErrorV1, CurvedNormalReactionArrowGestureRecoveryV1,
    CurvedNormalReactionArrowGestureV1, CurvedNormalReactionArrowPreviewV1,
    CurvedRetroArrowGestureCategoryV1, CurvedRetroArrowGestureErrorV1,
    CurvedRetroArrowGestureRecoveryV1, CurvedRetroArrowGestureV1, CurvedRetroArrowPreviewV1,
    begin_curved_electron_arrow_gesture_v1, begin_curved_normal_reaction_arrow_gesture_v1,
    begin_curved_retro_arrow_gesture_v1, preview_curved_electron_arrow_gesture_v1,
    preview_curved_normal_reaction_arrow_gesture_v1, preview_curved_retro_arrow_gesture_v1,
    resolve_curved_electron_arrow_gesture_v1, resolve_curved_normal_reaction_arrow_gesture_v1,
    resolve_curved_retro_arrow_gesture_v1,
};
pub use curved_equilibrium_arrow_gesture_v1::{
    CurvedEquilibriumArrowGestureCategoryV1, CurvedEquilibriumArrowGestureErrorV1,
    CurvedEquilibriumArrowGestureRecoveryV1, CurvedEquilibriumArrowGestureV1,
    CurvedEquilibriumArrowPreviewV1, begin_curved_equilibrium_arrow_gesture_v1,
    preview_curved_equilibrium_arrow_gesture_v1, resolve_curved_equilibrium_arrow_gesture_v1,
};
pub use direct_bond_admission::{begin_direct_bond_gesture, resolve_direct_bond_end};
pub use direct_bond_pointer::{
    DirectBondAdmissionCategory, DirectBondAdmissionError, DirectBondAdmissionRecovery,
    DirectBondAdmissionRefusal, DirectBondGesture, DirectBondPointerHitState,
    DirectBondPointerProbe, DirectBondPointerProbeCategory, DirectBondPointerProbeError,
    DirectBondPointerProbeRecovery, DirectBondViewportToScene,
};
pub use presentation_path_gesture_v1::{
    PresentationPathAppearanceV1, PresentationPathOverlayV1, PresentationPathProgressV1,
    PresentationPathRenderCategoryV1, PresentationPathRenderErrorV1,
    PresentationPathRenderGestureV1, PresentationPathRenderRecoveryV1,
    add_presentation_path_gesture_point_v1, begin_presentation_path_gesture_v1,
    cancel_presentation_path_gesture_v1, preview_incremental_presentation_path_gesture_v1,
    resolve_incremental_presentation_path_gesture_v1,
};
pub use presentation_vector_gesture_v1::{
    PRESENTATION_VECTOR_MAXIMUM_EXTENT_PT_V1, PresentationVectorAppearanceV1,
    PresentationVectorGestureCategoryV1, PresentationVectorGestureErrorV1,
    PresentationVectorGestureRecoveryV1, PresentationVectorGestureV1, PresentationVectorKindV1,
    PresentationVectorOverlayV1, PresentationVectorPreviewV1, begin_presentation_vector_gesture_v1,
    preview_presentation_vector_gesture_v1, resolve_presentation_vector_gesture_v1,
};
pub use render_interaction_v1::{
    CommittedRenderInteractionTranslationV1, CommittedStructureDeletionV1,
    ReactionAuthoringChoiceAvailabilityV1, ReactionAuthoringChoiceKindV1,
    ReactionAuthoringChoiceV1, ReactionAuthoringExclusionReasonV1,
    ReactionAuthoringExclusionRecoveryV1, ReactionAuthoringExclusionV1,
    ReactionAuthoringObservationV1, RenderInteractionAxisV1, RenderInteractionBoundsV1,
    RenderInteractionErrorV1, RenderInteractionExclusionReasonV1, RenderInteractionExclusionV1,
    RenderInteractionGridSnapPolicyV1, RenderInteractionModifierV1, RenderInteractionObservationV1,
    RenderInteractionQueryV1, RenderInteractionRootV1, RenderInteractionSelectionV1,
    RenderInteractionSessionV1, RenderInteractionSnapV1, RenderInteractionTranslationGestureV1,
    RenderInteractionTranslationPreviewV1, StructureInteractionObservationV1,
    StructureInteractionQueryV1, StructureInteractionSelectionV1, StructureInteractionTargetV1,
    StructureTargetKindV1,
};

#[cfg(test)]
mod presentation_authoring_tests;
