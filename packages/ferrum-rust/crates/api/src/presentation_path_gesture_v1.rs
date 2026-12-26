//! Thin opaque adapters for renderer-preflighted multi-point path authoring.

use ferrum_document::{
    DocumentFenceV1, DocumentSession, PresentationGesturePoint2V1, PresentationPathKindV1,
    SessionOperationTransitionRequestV1,
};
use ferrum_document_render::{PresentationPathOverlayV1, PresentationPathRenderGestureV1};
pub use ferrum_document_render::{
    PresentationPathProgressV1, PresentationPathRenderCategoryV1, PresentationPathRenderErrorV1,
    PresentationPathRenderRecoveryV1,
};

/// Session-fenced path gesture that accumulates accepted scene points.
#[derive(Debug)]
pub struct ApiPresentationPathGestureV1(PresentationPathRenderGestureV1);
/// Immutable preview with accepted vertices and an optional display-only hover point.
#[derive(Clone, Debug)]
pub struct ApiPresentationPathOverlayV1(PresentationPathOverlayV1);

impl ApiPresentationPathOverlayV1 {
    /// Borrow the renderer-issued geometry and appearance of the path.
    #[must_use]
    pub fn presentation(&self) -> &PresentationPathOverlayV1 {
        &self.0
    }
}

/// Start a new incremental path with no accepted points.
///
/// # Errors
///
/// Returns an error if the fence is stale or the renderer cannot obtain a
/// supported appearance from the current drawing standard.
pub fn begin_api_presentation_path_gesture_v1(
    session: &DocumentSession,
    fence: DocumentFenceV1,
    kind: PresentationPathKindV1,
) -> Result<ApiPresentationPathGestureV1, PresentationPathRenderErrorV1> {
    ferrum_document_render::begin_presentation_path_gesture_v1(session, fence, kind)
        .map(ApiPresentationPathGestureV1)
}
/// Add one accepted scene point to the opaque incremental candidate.
///
/// # Errors
///
/// Rejects a stale fence, a duplicate point, or a gesture at its point limit.
pub fn add_api_presentation_path_gesture_point_v1(
    session: &DocumentSession,
    gesture: &mut ApiPresentationPathGestureV1,
    point: PresentationGesturePoint2V1,
) -> Result<PresentationPathProgressV1, PresentationPathRenderErrorV1> {
    ferrum_document_render::add_presentation_path_gesture_point_v1(session, &mut gesture.0, point)
}

/// Return the immutable Rust-issued overlay for an optional hover point.
///
/// # Errors
///
/// Rejects a stale fence, duplicate hover point, or invalid path geometry.
pub fn preview_incremental_api_presentation_path_gesture_v1(
    session: &DocumentSession,
    gesture: &ApiPresentationPathGestureV1,
    hover: Option<PresentationGesturePoint2V1>,
) -> Result<ApiPresentationPathOverlayV1, PresentationPathRenderErrorV1> {
    ferrum_document_render::preview_incremental_presentation_path_gesture_v1(
        session, &gesture.0, hover,
    )
    .map(ApiPresentationPathOverlayV1)
}
/// Resolve a complete Rust-issued incremental overlay into the canonical transition request.
///
/// The caller uses the returned request to prepare and commit the document change.
///
/// # Errors
///
/// Rejects a stale fence, an overlay that no longer matches the gesture, or an
/// incomplete path.
pub fn resolve_incremental_api_presentation_path_gesture_v1(
    session: &DocumentSession,
    gesture: ApiPresentationPathGestureV1,
    overlay: ApiPresentationPathOverlayV1,
) -> Result<SessionOperationTransitionRequestV1, PresentationPathRenderErrorV1> {
    ferrum_document_render::resolve_incremental_presentation_path_gesture_v1(
        session, gesture.0, overlay.0,
    )
}

/// Check cancellation of an opaque candidate before any document mutation.
/// Drop the gesture to release it.
///
/// # Errors
///
/// Returns [`PresentationPathRenderErrorV1::Cancelled`] for a current fence
/// and [`PresentationPathRenderErrorV1::StaleSnapshot`] for a stale fence.
pub fn cancel_api_presentation_path_gesture_v1(
    session: &DocumentSession,
    gesture: &ApiPresentationPathGestureV1,
) -> Result<(), PresentationPathRenderErrorV1> {
    ferrum_document_render::cancel_presentation_path_gesture_v1(session, &gesture.0)
}
