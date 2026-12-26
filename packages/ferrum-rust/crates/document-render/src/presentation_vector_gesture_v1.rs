//! Renderer-owned vector geometry and document-owned vector transition admission.

use ferrum_document::{
    AuthoringCapabilityV1, CreatePresentationVectorV1, DocumentFenceV1, DocumentSession,
    GeometricLineWidthV1, PresentationAppearanceV1, PresentationGesturePoint2V1,
    PresentationVectorCreateKindV1, Rgb24V1, SessionOperation, SessionOperationTransitionRequestV1,
    SessionOperationV1, TransitionAuthorizationV1, TransparentOrRgb24V1,
};
use ferrum_render::{RenderPaintV3, Rgb24};
use thiserror::Error;

use crate::presentation_gesture_fence;

/// Maximum per-axis drag extent, in scene points, before aspect-ratio constraints.
pub const PRESENTATION_VECTOR_MAXIMUM_EXTENT_PT_V1: f64 = 20_000.0;

/// Closed family of line and box gestures admitted for vector authoring.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum PresentationVectorKindV1 {
    /// A straight segment whose endpoints may share one axis coordinate.
    Line,
    /// An axis-aligned box with independently sized sides.
    Rectangle,
    /// An axis-aligned box constrained to equal side lengths.
    Square,
    /// An ellipse with independently sized axes.
    Oval,
    /// An ellipse constrained to equal axis lengths.
    Circle,
}

/// Stroke and optional fill resolved against the gesture's document snapshot.
#[derive(Clone, Debug, PartialEq)]
pub struct PresentationVectorAppearanceV1 {
    stroke_paint: RenderPaintV3,
    stroke_width: GeometricLineWidthV1,
    fill_paint: Option<RenderPaintV3>,
}
impl PresentationVectorAppearanceV1 {
    /// Return the resolved stroke paint for drawing the overlay.
    #[must_use]
    pub const fn stroke_paint(&self) -> &RenderPaintV3 {
        &self.stroke_paint
    }
    /// Return the stroke width in scene points.
    #[must_use]
    pub fn stroke_width(&self) -> f64 {
        self.stroke_width.value()
    }
    /// Return the resolved opaque fill, if the drawing standard supplies one.
    #[must_use]
    pub fn fill_paint(&self) -> Option<&RenderPaintV3> {
        self.fill_paint.as_ref()
    }
}

/// Rust-issued line or box geometry ready for a caller to draw as an overlay.
#[derive(Clone, Debug, PartialEq)]
pub enum PresentationVectorOverlayV1 {
    /// A straight stroke with directional start and end points.
    Line {
        /// The scene point where the gesture began.
        start: PresentationGesturePoint2V1,
        /// The resolved scene point at the end of the stroke.
        end: PresentationGesturePoint2V1,
        /// Appearance captured when the gesture began.
        appearance: PresentationVectorAppearanceV1,
    },
    /// A rectangle, square, oval, or circle with normalized scene extents.
    Box {
        /// The authored family that determines how the box is drawn.
        kind: PresentationVectorKindV1,
        /// Minimum scene x coordinate.
        left: f64,
        /// Minimum scene y coordinate.
        top: f64,
        /// Maximum scene x coordinate.
        right: f64,
        /// Maximum scene y coordinate.
        bottom: f64,
        /// Appearance captured when the gesture began.
        appearance: PresentationVectorAppearanceV1,
    },
}
impl PresentationVectorOverlayV1 {
    /// Borrow the shared appearance regardless of the overlay's geometric family.
    #[must_use]
    pub fn appearance(&self) -> &PresentationVectorAppearanceV1 {
        match self {
            Self::Line { appearance, .. } | Self::Box { appearance, .. } => appearance,
        }
    }
}

/// Opaque vector gesture holding the source fence, shape, start, and appearance.
#[derive(Debug)]
pub struct PresentationVectorGestureV1 {
    capability: AuthoringCapabilityV1,
    fence: DocumentFenceV1,
    kind: PresentationVectorKindV1,
    start: PresentationGesturePoint2V1,
    appearance: PresentationVectorAppearanceV1,
}
/// An issued overlay plus the source facts needed to resolve the gesture.
#[derive(Clone, Debug)]
pub struct PresentationVectorPreviewV1 {
    fence: DocumentFenceV1,
    kind: PresentationVectorKindV1,
    start: PresentationGesturePoint2V1,
    appearance: PresentationVectorAppearanceV1,
    end: PresentationGesturePoint2V1,
    overlay: PresentationVectorOverlayV1,
}
impl PresentationVectorPreviewV1 {
    /// Borrow the drawable overlay before any document mutation.
    #[must_use]
    pub const fn overlay(&self) -> &PresentationVectorOverlayV1 {
        &self.overlay
    }
}
/// Stable classification of a failed vector gesture.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum PresentationVectorGestureCategoryV1 {
    /// The source snapshot can no longer be verified.
    StaleSnapshot,
    /// The gesture belongs to a different document session.
    ForeignSession,
    /// The candidate facts differ from the issued overlay's source.
    MismatchedPreview,
    /// The one-use authorization has already been redeemed.
    Consumed,
    /// The resolved endpoint is outside the finite scene point domain.
    InvalidPoint,
    /// The drag geometry is collapsed or beyond the extent limit.
    DegenerateGeometry,
    /// The requested vector family is unsupported.
    UnsupportedKind,
    /// Appearance could not be resolved from the document standard.
    UnrenderableStandard,
    /// The renderer did not admit the proposed depiction.
    RenderPreparation,
    /// The document session rejected the transaction.
    SessionConflict,
    /// The request exceeds a resource limit.
    ResourceExhausted,
}
/// Caller actions for recovering from a failed vector gesture.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum PresentationVectorGestureRecoveryV1 {
    /// Clear the failed preview and leave the document as it is.
    DocumentUnchanged,
    /// Refresh the snapshot and acquire a fresh gesture.
    RefreshAndRestart,
    /// Move the endpoint to yield valid geometry.
    ChangeGeometry,
    /// Choose a supported vector kind or drawing appearance.
    ChooseSupportedAppearance,
    /// Reduce the size of the request before trying again.
    ReduceRequest,
}
/// Failure while capturing, previewing, or resolving a vector gesture.
#[derive(Clone, Debug, Error, PartialEq)]
#[non_exhaustive]
pub enum PresentationVectorGestureErrorV1 {
    /// The source revision or digest has changed or cannot be checked.
    #[error("presentation vector gesture snapshot is stale")]
    StaleSnapshot,
    /// The receiving session differs from the gesture issuer.
    #[error("presentation vector gesture belongs to another document session")]
    ForeignSession,
    /// The preview differs in fence, kind, start position, or appearance.
    #[error("presentation vector preview belongs to another gesture")]
    MismatchedPreview,
    /// The one-use authorization has already been redeemed.
    #[error("presentation vector gesture was already committed")]
    Consumed,
    /// The constrained endpoint could not be represented as a finite point.
    #[error("presentation vector point is not finite")]
    InvalidPoint,
    /// The drag exceeds the extent limit or yields an empty segment or box.
    #[error("presentation vector requires nonzero finite geometry within the V1 extent")]
    DegenerateGeometry,
    /// The requested vector family is outside the supported authoring set.
    #[error("presentation vector kind is not supported by this V1 gesture")]
    UnsupportedKind,
    /// The source observation or its resolved stroke width is invalid.
    #[error("drawing standard cannot produce a trustworthy vector appearance")]
    UnrenderableStandard,
    /// The renderer could not prepare the proposed vector.
    #[error("presentation vector candidate could not be rendered for preview")]
    RenderPreparation,
    /// The document session rejected the requested gesture transaction.
    #[error("presentation vector commit was rejected by the document session")]
    SessionConflict,
    /// The requested operation would exceed a resource limit.
    #[error("presentation vector request exceeds an allocation bound")]
    ResourceExhausted,
}
impl PresentationVectorGestureErrorV1 {
    /// Return the stable category for presentation or telemetry.
    #[must_use]
    pub const fn category(&self) -> PresentationVectorGestureCategoryV1 {
        match self {
            Self::StaleSnapshot => PresentationVectorGestureCategoryV1::StaleSnapshot,
            Self::ForeignSession => PresentationVectorGestureCategoryV1::ForeignSession,
            Self::MismatchedPreview => PresentationVectorGestureCategoryV1::MismatchedPreview,
            Self::Consumed => PresentationVectorGestureCategoryV1::Consumed,
            Self::InvalidPoint => PresentationVectorGestureCategoryV1::InvalidPoint,
            Self::DegenerateGeometry => PresentationVectorGestureCategoryV1::DegenerateGeometry,
            Self::UnsupportedKind => PresentationVectorGestureCategoryV1::UnsupportedKind,
            Self::UnrenderableStandard => PresentationVectorGestureCategoryV1::UnrenderableStandard,
            Self::RenderPreparation => PresentationVectorGestureCategoryV1::RenderPreparation,
            Self::SessionConflict => PresentationVectorGestureCategoryV1::SessionConflict,
            Self::ResourceExhausted => PresentationVectorGestureCategoryV1::ResourceExhausted,
        }
    }
    /// Return the supported recovery action for the failure.
    #[must_use]
    pub const fn recovery(&self) -> PresentationVectorGestureRecoveryV1 {
        match self {
            Self::StaleSnapshot
            | Self::ForeignSession
            | Self::MismatchedPreview
            | Self::Consumed
            | Self::SessionConflict => PresentationVectorGestureRecoveryV1::RefreshAndRestart,
            Self::InvalidPoint | Self::RenderPreparation => {
                PresentationVectorGestureRecoveryV1::DocumentUnchanged
            }
            Self::DegenerateGeometry => PresentationVectorGestureRecoveryV1::ChangeGeometry,
            Self::UnsupportedKind | Self::UnrenderableStandard => {
                PresentationVectorGestureRecoveryV1::ChooseSupportedAppearance
            }
            Self::ResourceExhausted => PresentationVectorGestureRecoveryV1::ReduceRequest,
        }
    }
}

/// Capture the start point, shape, and resolved appearance under a source fence.
///
/// # Errors
///
/// Returns an error if the fence is stale or the session cannot resolve the
/// drawing appearance for that snapshot.
pub fn begin_presentation_vector_gesture_v1(
    session: &DocumentSession,
    fence: DocumentFenceV1,
    kind: PresentationVectorKindV1,
    start: PresentationGesturePoint2V1,
) -> Result<PresentationVectorGestureV1, PresentationVectorGestureErrorV1> {
    presentation_gesture_fence::require_fence(session, fence)
        .map_err(|_| PresentationVectorGestureErrorV1::StaleSnapshot)?;
    Ok(PresentationVectorGestureV1 {
        capability: session.issue_authoring_capability_v1(),
        fence,
        kind,
        start,
        appearance: resolve_appearance(session, fence)?,
    })
}

fn resolve_appearance(
    session: &DocumentSession,
    fence: DocumentFenceV1,
) -> Result<PresentationVectorAppearanceV1, PresentationVectorGestureErrorV1> {
    let observation = session
        .observe(fence.revision())
        .map_err(|_| PresentationVectorGestureErrorV1::UnrenderableStandard)?;
    let standard = observation.projection().drawing_standard();
    let stroke_paint = standard
        .and_then(|value| value.line_color())
        .map(authored_paint)
        .unwrap_or_else(RenderPaintV3::document_foreground);
    let stroke_width = standard
        .and_then(|value| value.line_width())
        .map_or(1.0, |value| value.value());
    let stroke_width = GeometricLineWidthV1::new(stroke_width)
        .ok_or(PresentationVectorGestureErrorV1::UnrenderableStandard)?;
    let fill_paint = standard
        .and_then(|value| value.area_color())
        .and_then(|value| match value {
            TransparentOrRgb24V1::Transparent => None,
            TransparentOrRgb24V1::Rgb24(color) => Some(authored_paint(color)),
        });
    Ok(PresentationVectorAppearanceV1 {
        stroke_paint,
        stroke_width,
        fill_paint,
    })
}
/// Create a drawable overlay from the proposed scene endpoint. Circle and
/// square drags use the smaller absolute axis displacement on both axes.
///
/// # Errors
///
/// Returns an error for a stale fence, collapsed or oversized geometry, or an
/// endpoint that cannot be represented as a finite scene point.
pub fn preview_presentation_vector_gesture_v1(
    session: &DocumentSession,
    gesture: &PresentationVectorGestureV1,
    raw_end: PresentationGesturePoint2V1,
) -> Result<PresentationVectorPreviewV1, PresentationVectorGestureErrorV1> {
    presentation_gesture_fence::require_fence(session, gesture.fence)
        .map_err(|_| PresentationVectorGestureErrorV1::StaleSnapshot)?;
    let mut dx = raw_end.x() - gesture.start.x();
    let mut dy = raw_end.y() - gesture.start.y();
    if !dx.is_finite()
        || !dy.is_finite()
        || dx.abs() > PRESENTATION_VECTOR_MAXIMUM_EXTENT_PT_V1
        || dy.abs() > PRESENTATION_VECTOR_MAXIMUM_EXTENT_PT_V1
    {
        return Err(PresentationVectorGestureErrorV1::DegenerateGeometry);
    }
    if matches!(
        gesture.kind,
        PresentationVectorKindV1::Square | PresentationVectorKindV1::Circle
    ) {
        let side = dx.abs().min(dy.abs());
        dx = dx.signum() * side;
        dy = dy.signum() * side;
    }
    if (dx == 0.0 && dy == 0.0)
        || (!matches!(gesture.kind, PresentationVectorKindV1::Line) && (dx == 0.0 || dy == 0.0))
    {
        return Err(PresentationVectorGestureErrorV1::DegenerateGeometry);
    }
    let end = PresentationGesturePoint2V1::new(gesture.start.x() + dx, gesture.start.y() + dy)
        .map_err(|_| PresentationVectorGestureErrorV1::InvalidPoint)?;
    let overlay = if gesture.kind == PresentationVectorKindV1::Line {
        PresentationVectorOverlayV1::Line {
            start: gesture.start,
            end,
            appearance: gesture.appearance.clone(),
        }
    } else {
        PresentationVectorOverlayV1::Box {
            kind: gesture.kind,
            left: gesture.start.x().min(end.x()),
            top: gesture.start.y().min(end.y()),
            right: gesture.start.x().max(end.x()),
            bottom: gesture.start.y().max(end.y()),
            appearance: gesture.appearance.clone(),
        }
    };
    Ok(PresentationVectorPreviewV1 {
        fence: gesture.fence,
        kind: gesture.kind,
        start: gesture.start,
        appearance: gesture.appearance.clone(),
        end,
        overlay,
    })
}
/// Consume a gesture and its preview to issue the document transition request.
///
/// # Errors
///
/// Returns an error if the preview belongs to different candidate facts or
/// the snapshot fence fails validation.
pub fn resolve_presentation_vector_gesture_v1(
    session: &DocumentSession,
    gesture: PresentationVectorGestureV1,
    preview: PresentationVectorPreviewV1,
) -> Result<SessionOperationTransitionRequestV1, PresentationVectorGestureErrorV1> {
    if gesture.fence != preview.fence
        || gesture.kind != preview.kind
        || gesture.start != preview.start
        || gesture.appearance != preview.appearance
    {
        return Err(PresentationVectorGestureErrorV1::MismatchedPreview);
    }
    presentation_gesture_fence::require_fence(session, gesture.fence)
        .map_err(|_| PresentationVectorGestureErrorV1::StaleSnapshot)?;
    Ok(SessionOperationTransitionRequestV1::new(
        gesture.fence.revision(),
        SessionOperation::V1(SessionOperationV1::CreatePresentationVectorV1(
            CreatePresentationVectorV1::new(
                vector_kind(gesture.kind),
                gesture.start,
                preview.end,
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

fn vector_kind(kind: PresentationVectorKindV1) -> PresentationVectorCreateKindV1 {
    match kind {
        PresentationVectorKindV1::Line => PresentationVectorCreateKindV1::Line,
        PresentationVectorKindV1::Rectangle => PresentationVectorCreateKindV1::Rectangle,
        PresentationVectorKindV1::Square => PresentationVectorCreateKindV1::Square,
        PresentationVectorKindV1::Oval => PresentationVectorCreateKindV1::Oval,
        PresentationVectorKindV1::Circle => PresentationVectorCreateKindV1::Circle,
    }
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
