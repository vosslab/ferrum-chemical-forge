//! Renderer-preflighted, Rust-owned quadratic terminal-arrow authoring.

use ferrum_document::{
    ArrowProjectionKindV1, AuthoringCapabilityV1, CreateCurvedTerminalArrow,
    CurvedTerminalArrowKind, DocumentFenceV1, DocumentSession, Point3V1, PositiveFiniteV1,
    PresentationArrowPreviewRequestV1, PresentationFactProvenanceV1, PresentationGesturePoint2V1,
    PresentationStrokeV1, Rgb24V1, SessionOperation, SessionOperationTransitionRequest,
    TransitionAuthorization,
};
use ferrum_render::{PresentationPreviewRenderPlanV1, lower_arrow_preview_v1};
use thiserror::Error;

const MINIMUM_SPAN_PT: f64 = 2.0;
const MINIMUM_CONTROL_DISTANCE_PT: f64 = 1.0;
const MAXIMUM_EXTENT_PT: f64 = 20_000.0;

/// An opaque authoring capability with the fence, family, and fixed start and
/// control points for a curved terminal arrow.
#[derive(Debug)]
pub struct CurvedTerminalArrowGesture {
    kind: CurvedTerminalArrowKind,
    capability: AuthoringCapabilityV1,
    fence: DocumentFenceV1,
    start: PresentationGesturePoint2V1,
    control: PresentationGesturePoint2V1,
}

/// A render plan for a candidate end point and the source facts used to issue it.
#[derive(Clone, Debug)]
pub struct CurvedTerminalArrowPreview {
    kind: CurvedTerminalArrowKind,
    fence: DocumentFenceV1,
    start: PresentationGesturePoint2V1,
    control: PresentationGesturePoint2V1,
    end: PresentationGesturePoint2V1,
    plan: PresentationPreviewRenderPlanV1,
}

impl CurvedTerminalArrowPreview {
    /// Borrow the renderer's resolved preview geometry for drawing the overlay.
    #[must_use]
    pub const fn plan(&self) -> &PresentationPreviewRenderPlanV1 {
        &self.plan
    }
}

/// Stable failure categories shared by the curved terminal-arrow families.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CurvedTerminalArrowGestureCategory {
    /// The issuer differs from the receiving document session.
    ForeignSession,
    /// The source revision or digest has changed.
    StaleSnapshot,
    /// The preview does not match the gesture's source facts.
    MismatchedPreview,
    /// The one-use authorization has already been redeemed.
    Consumed,
    /// A point could not be represented in the preview request.
    InvalidPoint,
    /// The start and end fail the minimum span requirement.
    CollapsedSpan,
    /// The control geometry cannot supply a supported curve and terminal tangent.
    ControlTooNearChord,
    /// A point exceeds the supported scene extent.
    ExceedsGeometryLimit,
    /// The candidate did not pass renderer preflight.
    RenderPreparation,
    /// The document session could not support the requested transaction.
    SessionConflict,
}

/// Caller actions for recovering from a curved terminal-arrow authoring failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CurvedTerminalArrowGestureRecovery {
    /// Refresh the snapshot and acquire a new gesture from the issuing session.
    RefreshAndRestart,
    /// Adjust the start, control, or end point and try the gesture again.
    ChangeGeometry,
    /// Clear the failed preview and leave the document as it is.
    DocumentUnchanged,
}

/// Failure while preparing or resolving a curved terminal-arrow gesture.
#[derive(Clone, Debug, Error, PartialEq)]
pub enum CurvedTerminalArrowGestureError {
    /// The issuer differs from the receiving document session.
    #[error("curved terminal-arrow belongs to a different document session")]
    ForeignSession,
    /// The source revision or digest has changed.
    #[error("curved terminal-arrow snapshot is stale")]
    StaleSnapshot,
    /// The preview differs in family, fence, start, or control point.
    #[error("curved terminal-arrow preview belongs to a different gesture")]
    MismatchedPreview,
    /// The one-use authorization has already been redeemed.
    #[error("curved terminal-arrow receipt was already consumed")]
    Consumed,
    /// A point could not be represented in the preview request.
    #[error("curved terminal-arrow point is invalid")]
    InvalidPoint,
    /// The chord is shorter than two scene points or its length is nonfinite.
    #[error("curved terminal-arrow start and end are too close")]
    CollapsedSpan,
    /// The control point is too near the chord or end, or rendering rejected the curve.
    #[error("curved terminal-arrow control point is too close to its chord")]
    ControlTooNearChord,
    /// A coordinate of a source point exceeds the supported absolute scene extent.
    #[error("curved terminal-arrow exceeds the geometry limit")]
    ExceedsGeometryLimit,
    /// The candidate did not pass renderer preflight.
    #[error("curved terminal-arrow candidate failed renderer preflight")]
    RenderPreparation,
    /// The document session could not produce a snapshot or support the transaction.
    #[error("curved terminal-arrow session transaction failed")]
    SessionConflict,
}

impl CurvedTerminalArrowGestureError {
    /// Return the stable category for presenting the failure.
    #[must_use]
    pub const fn category(&self) -> CurvedTerminalArrowGestureCategory {
        match self {
            Self::ForeignSession => CurvedTerminalArrowGestureCategory::ForeignSession,
            Self::StaleSnapshot => CurvedTerminalArrowGestureCategory::StaleSnapshot,
            Self::MismatchedPreview => CurvedTerminalArrowGestureCategory::MismatchedPreview,
            Self::Consumed => CurvedTerminalArrowGestureCategory::Consumed,
            Self::InvalidPoint => CurvedTerminalArrowGestureCategory::InvalidPoint,
            Self::CollapsedSpan => CurvedTerminalArrowGestureCategory::CollapsedSpan,
            Self::ControlTooNearChord => CurvedTerminalArrowGestureCategory::ControlTooNearChord,
            Self::ExceedsGeometryLimit => CurvedTerminalArrowGestureCategory::ExceedsGeometryLimit,
            Self::RenderPreparation => CurvedTerminalArrowGestureCategory::RenderPreparation,
            Self::SessionConflict => CurvedTerminalArrowGestureCategory::SessionConflict,
        }
    }
    /// Return the recovery action associated with this failure.
    #[must_use]
    pub const fn recovery(&self) -> CurvedTerminalArrowGestureRecovery {
        match self {
            Self::ForeignSession
            | Self::StaleSnapshot
            | Self::MismatchedPreview
            | Self::Consumed
            | Self::SessionConflict => CurvedTerminalArrowGestureRecovery::RefreshAndRestart,
            Self::CollapsedSpan | Self::ControlTooNearChord | Self::ExceedsGeometryLimit => {
                CurvedTerminalArrowGestureRecovery::ChangeGeometry
            }
            Self::InvalidPoint | Self::RenderPreparation => {
                CurvedTerminalArrowGestureRecovery::DocumentUnchanged
            }
        }
    }
}

/// Capture the start and control points for a curved terminal arrow.
///
/// # Errors
///
/// Returns an error if the session snapshot is unavailable or the fence is stale.
pub fn begin_curved_terminal_arrow_gesture(
    session: &DocumentSession,
    fence: DocumentFenceV1,
    start: PresentationGesturePoint2V1,
    control: PresentationGesturePoint2V1,
    kind: CurvedTerminalArrowKind,
) -> Result<CurvedTerminalArrowGesture, CurvedTerminalArrowGestureError> {
    require_fence(session, fence)?;
    Ok(CurvedTerminalArrowGesture {
        kind,
        capability: session.issue_authoring_capability_v1(),
        fence,
        start,
        control,
    })
}

/// Resolve a candidate end point into a drawable quadratic arrow preview.
///
/// # Errors
///
/// Returns an error if the fence is stale, the snapshot is unavailable, or the
/// coordinates, chord, or control geometry cannot yield a supported preview.
pub fn preview_curved_terminal_arrow_gesture(
    session: &DocumentSession,
    gesture: &CurvedTerminalArrowGesture,
    end: PresentationGesturePoint2V1,
) -> Result<CurvedTerminalArrowPreview, CurvedTerminalArrowGestureError> {
    require_fence(session, gesture.fence)?;
    let plan = preview_plan(gesture.kind, gesture.start, gesture.control, end)?;
    Ok(CurvedTerminalArrowPreview {
        kind: gesture.kind,
        fence: gesture.fence,
        start: gesture.start,
        control: gesture.control,
        end,
        plan,
    })
}

/// Consume the gesture and preview to issue a document transition request. Submit
/// the request to the document session for preparation and commit.
///
/// # Errors
///
/// Returns an error if the preview's source facts differ from the gesture,
/// the snapshot is unavailable, or the fence is stale.
pub fn resolve_curved_terminal_arrow_gesture(
    session: &DocumentSession,
    gesture: CurvedTerminalArrowGesture,
    preview: CurvedTerminalArrowPreview,
) -> Result<SessionOperationTransitionRequest, CurvedTerminalArrowGestureError> {
    if gesture.kind != preview.kind
        || gesture.fence != preview.fence
        || gesture.start != preview.start
        || gesture.control != preview.control
    {
        return Err(CurvedTerminalArrowGestureError::MismatchedPreview);
    }
    require_fence(session, gesture.fence)?;
    Ok(SessionOperationTransitionRequest::new(
        gesture.fence.revision(),
        SessionOperation::CreateCurvedTerminalArrow(CreateCurvedTerminalArrow::new(
            gesture.kind,
            gesture.start,
            gesture.control,
            preview.end,
        )),
        TransitionAuthorization::authoring_capability(gesture.capability),
    ))
}

fn require_fence(
    session: &DocumentSession,
    fence: DocumentFenceV1,
) -> Result<(), CurvedTerminalArrowGestureError> {
    let snapshot = session
        .snapshot()
        .map_err(|_| CurvedTerminalArrowGestureError::SessionConflict)?;
    (snapshot.revision() == fence.revision() && snapshot.digest() == &fence.digest())
        .then_some(())
        .ok_or(CurvedTerminalArrowGestureError::StaleSnapshot)
}

fn preview_plan(
    kind: CurvedTerminalArrowKind,
    start: PresentationGesturePoint2V1,
    control: PresentationGesturePoint2V1,
    end: PresentationGesturePoint2V1,
) -> Result<PresentationPreviewRenderPlanV1, CurvedTerminalArrowGestureError> {
    let dx = end.x() - start.x();
    let dy = end.y() - start.y();
    let span = dx.hypot(dy);
    if !span.is_finite() || span < MINIMUM_SPAN_PT {
        return Err(CurvedTerminalArrowGestureError::CollapsedSpan);
    }
    if [start, control, end]
        .into_iter()
        .any(|point| point.x().abs() > MAXIMUM_EXTENT_PT || point.y().abs() > MAXIMUM_EXTENT_PT)
    {
        return Err(CurvedTerminalArrowGestureError::ExceedsGeometryLimit);
    }
    let distance = ((control.x() - start.x()) * dy - (control.y() - start.y()) * dx).abs() / span;
    if !distance.is_finite() || distance < MINIMUM_CONTROL_DISTANCE_PT {
        return Err(CurvedTerminalArrowGestureError::ControlTooNearChord);
    }
    let tangent_x = end.x() - control.x();
    let tangent_y = end.y() - control.y();
    let tangent = tangent_x.hypot(tangent_y);
    if tangent < MINIMUM_CONTROL_DISTANCE_PT {
        return Err(CurvedTerminalArrowGestureError::ControlTooNearChord);
    }
    let request = PresentationArrowPreviewRequestV1::new(
        vec![point3(start), point3(control), point3(end)],
        ArrowProjectionKindV1::CurvedTerminal {
            terminal_kind: kind,
        },
        builtin_stroke(),
    )
    .map_err(|_| CurvedTerminalArrowGestureError::InvalidPoint)?;
    lower_arrow_preview_v1(&request)
        .map_err(|_| CurvedTerminalArrowGestureError::ControlTooNearChord)
}

fn point3(point: PresentationGesturePoint2V1) -> Point3V1 {
    Point3V1::new(point.x(), point.y(), 0.0).expect("validated finite geometry")
}

fn builtin_stroke() -> PresentationStrokeV1 {
    PresentationStrokeV1::new(
        Rgb24V1::new("#000000").expect("closed builtin arrow color is valid"),
        PresentationFactProvenanceV1::Builtin,
        PositiveFiniteV1::new(1.0).expect("closed builtin arrow width is positive"),
        PresentationFactProvenanceV1::Builtin,
    )
    .expect("closed builtin arrow stroke is coherent")
}
