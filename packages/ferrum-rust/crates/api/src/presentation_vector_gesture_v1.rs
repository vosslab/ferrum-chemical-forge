//! Thin safe vector-gesture adapters for request-owned API callers.
//!
//! The renderer bridge owns complete renderer admission. This module carries
//! no candidate state, preflight receipt, nonce, or commit authority of its own.

use ferrum_document::{
    DocumentFenceV1, DocumentSession, PresentationGesturePoint2V1,
    SessionOperationTransitionRequestV1,
};
pub use ferrum_document_render::{
    PresentationVectorGestureCategoryV1, PresentationVectorGestureErrorV1,
    PresentationVectorGestureRecoveryV1, PresentationVectorKindV1, PresentationVectorOverlayV1,
};
use ferrum_document_render::{PresentationVectorGestureV1, PresentationVectorPreviewV1};

/// Session-fenced line or shape gesture with a fixed start and appearance.
#[derive(Debug)]
pub struct ApiPresentationVectorGestureV1(PresentationVectorGestureV1);

/// Renderer-issued preview with the resolved endpoint and overlay geometry.
#[derive(Clone, Debug)]
pub struct ApiPresentationVectorPreviewV1(PresentationVectorPreviewV1);

impl ApiPresentationVectorPreviewV1 {
    /// Borrow the line or shape overlay to draw during the gesture.
    #[must_use]
    pub fn overlay(&self) -> &PresentationVectorOverlayV1 {
        self.0.overlay()
    }
}

/// Start a vector gesture from one scene point and the effective drawing standard.
///
/// # Errors
///
/// Rejects a stale fence or a drawing standard with no renderable appearance.
pub fn begin_api_presentation_vector_gesture_v1(
    session: &DocumentSession,
    fence: DocumentFenceV1,
    kind: PresentationVectorKindV1,
    start: PresentationGesturePoint2V1,
) -> Result<ApiPresentationVectorGestureV1, PresentationVectorGestureErrorV1> {
    ferrum_document_render::begin_presentation_vector_gesture_v1(session, fence, kind, start)
        .map(ApiPresentationVectorGestureV1)
}

/// Preview the vector at the supplied scene point using its shape constraints.
///
/// # Errors
///
/// Rejects a stale fence or degenerate, oversized, or otherwise invalid geometry.
pub fn preview_api_presentation_vector_gesture_v1(
    session: &DocumentSession,
    gesture: &ApiPresentationVectorGestureV1,
    end: PresentationGesturePoint2V1,
) -> Result<ApiPresentationVectorPreviewV1, PresentationVectorGestureErrorV1> {
    ferrum_document_render::preview_presentation_vector_gesture_v1(session, &gesture.0, end)
        .map(ApiPresentationVectorPreviewV1)
}

/// Consume a gesture and its preview to issue a document transition request.
/// The caller prepares and commits that request through the session.
///
/// # Errors
///
/// Rejects a stale fence or a preview that disagrees with the gesture.
pub fn resolve_api_presentation_vector_gesture_v1(
    session: &DocumentSession,
    gesture: ApiPresentationVectorGestureV1,
    preview: ApiPresentationVectorPreviewV1,
) -> Result<SessionOperationTransitionRequestV1, PresentationVectorGestureErrorV1> {
    ferrum_document_render::resolve_presentation_vector_gesture_v1(session, gesture.0, preview.0)
}
