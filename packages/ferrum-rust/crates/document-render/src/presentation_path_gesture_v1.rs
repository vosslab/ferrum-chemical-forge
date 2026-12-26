//! Renderer-preflighted multi-point Polyline and Polygon authoring.

use ferrum_document::{
    AuthoringCapabilityV1, CreatePresentationPathV1, DocumentFenceV1, DocumentSession,
    GeometricLineWidthV1, PRESENTATION_PATH_MAXIMUM_POINTS_V1, PresentationAppearanceV1,
    PresentationGesturePoint2V1, PresentationPathGestureErrorV1, PresentationPathGestureV1,
    PresentationPathKindV1, Rgb24V1, SessionOperation, SessionOperationTransitionRequestV1,
    SessionOperationV1, TransitionAuthorizationV1, TransparentOrRgb24V1,
};
use ferrum_render::{RenderPaintV3, Rgb24};
use thiserror::Error;

use crate::presentation_gesture_fence;

/// Stroke and optional fill resolved from the document standard at gesture start.
#[derive(Clone, Debug, PartialEq)]
pub struct PresentationPathAppearanceV1 {
    stroke_paint: RenderPaintV3,
    stroke_width: GeometricLineWidthV1,
    fill_paint: Option<RenderPaintV3>,
}
impl PresentationPathAppearanceV1 {
    /// Return the stroke paint selected for the path preview.
    #[must_use]
    pub const fn stroke_paint(&self) -> &RenderPaintV3 {
        &self.stroke_paint
    }
    /// Return the resolved stroke width in scene points.
    #[must_use]
    pub fn stroke_width(&self) -> f64 {
        self.stroke_width.value()
    }
    /// Return the resolved opaque fill when the standard supplies one.
    #[must_use]
    pub fn fill_paint(&self) -> Option<&RenderPaintV3> {
        self.fill_paint.as_ref()
    }
}

/// Opaque, session-fenced candidate for one incremental presentation path.
#[derive(Debug)]
pub struct PresentationPathRenderGestureV1 {
    capability: AuthoringCapabilityV1,
    fence: DocumentFenceV1,
    kind: PresentationPathKindV1,
    appearance: PresentationPathAppearanceV1,
    points: Vec<PresentationGesturePoint2V1>,
}

impl PresentationPathRenderGestureV1 {
    /// Return accepted vertices in their exact authored order.
    #[must_use]
    pub fn points(&self) -> &[PresentationGesturePoint2V1] {
        &self.points
    }
}

/// Rust-derived progress for one opaque incremental path candidate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PresentationPathProgressV1 {
    accepted_points: usize,
    minimum_points: usize,
}

impl PresentationPathProgressV1 {
    /// Return the number of distinct vertices accepted into the candidate.
    #[must_use]
    pub const fn accepted_points(self) -> usize {
        self.accepted_points
    }

    /// Return the minimum vertex count for the path family.
    #[must_use]
    pub const fn minimum_points(self) -> usize {
        self.minimum_points
    }

    /// Return whether enough vertices were accepted to attempt preparation. Further
    /// geometry checks run when constructing the preview.
    #[must_use]
    pub const fn can_prepare(self) -> bool {
        self.accepted_points >= self.minimum_points
    }
}

/// Immutable Rust-issued display state for an incremental path candidate.
#[derive(Clone, Debug)]
pub struct PresentationPathOverlayV1 {
    fence: DocumentFenceV1,
    kind: PresentationPathKindV1,
    appearance: PresentationPathAppearanceV1,
    points: Vec<PresentationGesturePoint2V1>,
    hover: Option<PresentationGesturePoint2V1>,
    path: Option<PresentationPathGestureV1>,
}

impl PresentationPathOverlayV1 {
    /// Return the immutable appearance issued by Rust for this display state.
    #[must_use]
    pub const fn appearance(&self) -> &PresentationPathAppearanceV1 {
        &self.appearance
    }

    /// Borrow the accepted vertices in authoring order.
    #[must_use]
    pub fn accepted_points(&self) -> &[PresentationGesturePoint2V1] {
        &self.points
    }

    /// Return the optional display-only cursor point.
    #[must_use]
    pub const fn hover(&self) -> Option<PresentationGesturePoint2V1> {
        self.hover
    }

    /// Borrow the validated path once enough accepted points are available.
    #[must_use]
    pub fn path(&self) -> Option<&PresentationPathGestureV1> {
        self.path.as_ref()
    }
}
/// Stable incremental-path failure categories for caller recovery.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PresentationPathRenderCategoryV1 {
    /// The source revision or digest has changed.
    StaleSnapshot,
    /// The gesture belongs to a different document session.
    ForeignSession,
    /// The overlay was issued for different candidate facts.
    MismatchedPreview,
    /// The one-use authorization has already been redeemed.
    Consumed,
    /// The cancellation boundary reports an unchanged document.
    Cancelled,
    /// The point set fails the authoring geometry contract.
    InvalidGeometry,
    /// The renderer could not resolve preview appearance.
    RenderPreparation,
    /// The document session rejected the transaction.
    SessionConflict,
}
/// Caller actions for incremental-path authoring failures.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PresentationPathRenderRecoveryV1 {
    /// Refresh the snapshot and begin a fresh path gesture.
    RefreshAndRestart,
    /// Adjust the candidate vertices to satisfy the path geometry.
    ChangeGeometry,
    /// Keep the requested path within the supported vertex limit.
    ReduceRequest,
    /// Clear the failed or cancelled preview and leave the document as it is.
    DocumentUnchanged,
}
/// Failure while capturing, previewing, or resolving an incremental path gesture.
#[derive(Clone, Debug, Error, PartialEq)]
pub enum PresentationPathRenderErrorV1 {
    /// The source revision or digest has changed or cannot be checked.
    #[error("presentation path gesture snapshot is stale")]
    StaleSnapshot,
    /// The receiving session differs from the gesture issuer.
    #[error("presentation path gesture belongs to another document session")]
    ForeignSession,
    /// The fence, kind, appearance, or accepted points differ from the overlay.
    #[error("presentation path preview belongs to another gesture")]
    MismatchedPreview,
    /// The one-use authorization has already been redeemed.
    #[error("presentation path gesture was already committed")]
    Consumed,
    /// The caller cancelled before any document transition.
    #[error("presentation path gesture was cancelled without changing the document")]
    Cancelled,
    /// The geometry or resource limit was rejected by the document path contract.
    #[error("{0}")]
    InvalidGeometry(PresentationPathGestureErrorV1),
    /// Preview appearance could not be resolved from the source snapshot.
    #[error("presentation path candidate could not be rendered for preview")]
    RenderPreparation,
    /// The document session rejected the gesture transaction.
    #[error("presentation path commit was rejected by the document session")]
    SessionConflict,
}
impl PresentationPathRenderErrorV1 {
    /// Return the stable classification without inspecting the geometry error detail.
    #[must_use]
    pub const fn category(&self) -> PresentationPathRenderCategoryV1 {
        match self {
            Self::StaleSnapshot => PresentationPathRenderCategoryV1::StaleSnapshot,
            Self::ForeignSession => PresentationPathRenderCategoryV1::ForeignSession,
            Self::MismatchedPreview => PresentationPathRenderCategoryV1::MismatchedPreview,
            Self::Consumed => PresentationPathRenderCategoryV1::Consumed,
            Self::Cancelled => PresentationPathRenderCategoryV1::Cancelled,
            Self::InvalidGeometry(_) => PresentationPathRenderCategoryV1::InvalidGeometry,
            Self::RenderPreparation => PresentationPathRenderCategoryV1::RenderPreparation,
            Self::SessionConflict => PresentationPathRenderCategoryV1::SessionConflict,
        }
    }
    /// Return the supported recovery action, including the vertex-limit case.
    #[must_use]
    pub const fn recovery(&self) -> PresentationPathRenderRecoveryV1 {
        match self {
            Self::StaleSnapshot
            | Self::ForeignSession
            | Self::MismatchedPreview
            | Self::Consumed
            | Self::SessionConflict => PresentationPathRenderRecoveryV1::RefreshAndRestart,
            Self::Cancelled => PresentationPathRenderRecoveryV1::DocumentUnchanged,
            Self::InvalidGeometry(PresentationPathGestureErrorV1::ResourceExhausted) => {
                PresentationPathRenderRecoveryV1::ReduceRequest
            }
            Self::InvalidGeometry(_) => PresentationPathRenderRecoveryV1::ChangeGeometry,
            Self::RenderPreparation => PresentationPathRenderRecoveryV1::DocumentUnchanged,
        }
    }
}

/// Begin a session-fenced incremental path from one current document snapshot.
///
/// Document preparation checks that the authoring capability came from the
/// receiving session.
///
/// # Errors
///
/// Returns an error when the fence cannot be checked against the current
/// snapshot or when the document standard cannot supply a valid appearance.
pub fn begin_presentation_path_gesture_v1(
    session: &DocumentSession,
    fence: DocumentFenceV1,
    kind: PresentationPathKindV1,
) -> Result<PresentationPathRenderGestureV1, PresentationPathRenderErrorV1> {
    presentation_gesture_fence::require_fence(session, fence)
        .map_err(|_| PresentationPathRenderErrorV1::StaleSnapshot)?;
    Ok(PresentationPathRenderGestureV1 {
        capability: session.issue_authoring_capability_v1(),
        fence,
        kind,
        appearance: appearance(session, fence)?,
        points: Vec::new(),
    })
}

/// Add exactly one finite scene point to an opaque candidate.
///
/// # Errors
///
/// Returns an error for a stale fence, a repeated point, or a candidate already
/// at the vertex limit. The accepted vertex list is preserved on failure.
pub fn add_presentation_path_gesture_point_v1(
    session: &DocumentSession,
    gesture: &mut PresentationPathRenderGestureV1,
    point: PresentationGesturePoint2V1,
) -> Result<PresentationPathProgressV1, PresentationPathRenderErrorV1> {
    presentation_gesture_fence::require_fence(session, gesture.fence)
        .map_err(|_| PresentationPathRenderErrorV1::StaleSnapshot)?;
    if gesture.points.len() >= PRESENTATION_PATH_MAXIMUM_POINTS_V1 {
        return Err(PresentationPathRenderErrorV1::InvalidGeometry(
            PresentationPathGestureErrorV1::ResourceExhausted,
        ));
    }
    if gesture.points.contains(&point) {
        return Err(PresentationPathRenderErrorV1::InvalidGeometry(
            PresentationPathGestureErrorV1::DegenerateGeometry,
        ));
    }
    gesture.points.push(point);
    Ok(progress(gesture.kind, gesture.points.len()))
}

/// Derive immutable display geometry from accepted vertices and one optional hover point.
///
/// # Errors
///
/// Returns an error for a stale fence, a hover point equal to an accepted
/// vertex, or invalid geometry in a path with enough accepted vertices.
pub fn preview_incremental_presentation_path_gesture_v1(
    session: &DocumentSession,
    gesture: &PresentationPathRenderGestureV1,
    hover: Option<PresentationGesturePoint2V1>,
) -> Result<PresentationPathOverlayV1, PresentationPathRenderErrorV1> {
    presentation_gesture_fence::require_fence(session, gesture.fence)
        .map_err(|_| PresentationPathRenderErrorV1::StaleSnapshot)?;
    if hover.is_some_and(|point| gesture.points.contains(&point)) {
        return Err(PresentationPathRenderErrorV1::InvalidGeometry(
            PresentationPathGestureErrorV1::DegenerateGeometry,
        ));
    }
    // Hover is display-only. Persistent candidates contain accepted points only.
    let path = (gesture.points.len() >= minimum_points(gesture.kind))
        .then(|| PresentationPathGestureV1::new(gesture.kind, gesture.points.clone()))
        .transpose()
        .map_err(PresentationPathRenderErrorV1::InvalidGeometry)?;
    Ok(PresentationPathOverlayV1 {
        fence: gesture.fence,
        kind: gesture.kind,
        appearance: gesture.appearance.clone(),
        points: gesture.points.clone(),
        hover,
        path,
    })
}

/// Cancel before preparation by dropping the move-only gesture; this compatibility
/// boundary reports that no document transition occurred.
///
/// # Errors
///
/// Returns the cancellation status as [PresentationPathRenderErrorV1::Cancelled]
/// after validating the fence, or a stale-snapshot error if the fence check fails.
pub fn cancel_presentation_path_gesture_v1(
    session: &DocumentSession,
    gesture: &PresentationPathRenderGestureV1,
) -> Result<(), PresentationPathRenderErrorV1> {
    presentation_gesture_fence::require_fence(session, gesture.fence)
        .map_err(|_| PresentationPathRenderErrorV1::StaleSnapshot)?;
    Err(PresentationPathRenderErrorV1::Cancelled)
}

/// Resolve a Rust-issued overlay into a generic document-transition request without mutation.
///
/// Generic document APIs own preparation and commit.
///
/// # Errors
///
/// Returns an error if the overlay differs from the gesture, the fence is stale,
/// or the overlay lacks enough accepted vertices for the required path.
pub fn resolve_incremental_presentation_path_gesture_v1(
    session: &DocumentSession,
    gesture: PresentationPathRenderGestureV1,
    overlay: PresentationPathOverlayV1,
) -> Result<SessionOperationTransitionRequestV1, PresentationPathRenderErrorV1> {
    if gesture.fence != overlay.fence
        || gesture.kind != overlay.kind
        || gesture.appearance != overlay.appearance
        || gesture.points != overlay.points
    {
        return Err(PresentationPathRenderErrorV1::MismatchedPreview);
    }
    presentation_gesture_fence::require_fence(session, gesture.fence)
        .map_err(|_| PresentationPathRenderErrorV1::StaleSnapshot)?;
    let path = overlay
        .path
        .as_ref()
        .ok_or(PresentationPathRenderErrorV1::InvalidGeometry(
            PresentationPathGestureErrorV1::InsufficientPoints,
        ))?;
    resolve_path(gesture, path)
}

fn resolve_path(
    gesture: PresentationPathRenderGestureV1,
    path: &PresentationPathGestureV1,
) -> Result<SessionOperationTransitionRequestV1, PresentationPathRenderErrorV1> {
    Ok(SessionOperationTransitionRequestV1::new(
        gesture.fence.revision(),
        SessionOperation::V1(SessionOperationV1::CreatePresentationPathV1(
            CreatePresentationPathV1::new(
                path.clone(),
                PresentationAppearanceV1::new(
                    document_rgb(&gesture.appearance.stroke_paint),
                    gesture.appearance.stroke_width,
                    gesture.appearance.fill_paint.as_ref().map(document_rgb),
                ),
            ),
        )),
        TransitionAuthorizationV1::authoring_capability(gesture.capability),
    ))
}

const fn minimum_points(kind: PresentationPathKindV1) -> usize {
    match kind {
        PresentationPathKindV1::Polyline => 2,
        PresentationPathKindV1::Polygon => 3,
    }
}

const fn progress(
    kind: PresentationPathKindV1,
    accepted_points: usize,
) -> PresentationPathProgressV1 {
    PresentationPathProgressV1 {
        accepted_points,
        minimum_points: minimum_points(kind),
    }
}

fn appearance(
    session: &DocumentSession,
    fence: DocumentFenceV1,
) -> Result<PresentationPathAppearanceV1, PresentationPathRenderErrorV1> {
    let observation = session
        .observe(fence.revision())
        .map_err(|_| PresentationPathRenderErrorV1::RenderPreparation)?;
    let standard = observation.projection().drawing_standard();
    Ok(PresentationPathAppearanceV1 {
        stroke_paint: standard
            .and_then(|value| value.line_color())
            .map(authored_paint)
            .unwrap_or_else(RenderPaintV3::document_foreground),
        stroke_width: GeometricLineWidthV1::new(
            standard
                .and_then(|value| value.line_width())
                .map_or(1.0, |value| value.value()),
        )
        .ok_or(PresentationPathRenderErrorV1::RenderPreparation)?,
        fill_paint: standard
            .and_then(|value| value.area_color())
            .and_then(|value| match value {
                TransparentOrRgb24V1::Transparent => None,
                TransparentOrRgb24V1::Rgb24(color) => Some(authored_paint(color)),
            }),
    })
}

fn authored_paint(value: &Rgb24V1) -> RenderPaintV3 {
    let rgb = value
        .as_str()
        .strip_prefix('#')
        .expect("document RGB is hash-prefixed");
    RenderPaintV3::authored_rgb24(Rgb24::new(rgb).expect("validated document RGB"))
}

fn document_rgb(value: &RenderPaintV3) -> Rgb24V1 {
    Rgb24V1::new(format!("#{}", value.export_rgb().as_str()))
        .expect("resolved render RGB is valid document RGB")
}
