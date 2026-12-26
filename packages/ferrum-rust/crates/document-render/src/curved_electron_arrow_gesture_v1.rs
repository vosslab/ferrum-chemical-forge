//! Renderer-preflighted, Rust-owned quadratic electron-arrow authoring.

use ferrum_document::{
    ArrowProjectionKindV1, AuthoringCapabilityV1, CreateCurvedTerminalArrowV1,
    CurvedTerminalArrowKindV1, DocumentFenceV1, DocumentSession, Point3V1, PositiveFiniteV1,
    PresentationArrowPreviewRequestV1, PresentationFactProvenanceV1, PresentationGesturePoint2V1,
    PresentationStrokeV1, Rgb24V1, SessionOperation, SessionOperationTransitionRequestV1,
    SessionOperationV1, TransitionAuthorizationV1,
};
use ferrum_render::{PresentationPreviewRenderPlanV1, lower_arrow_preview_v1};
use thiserror::Error;

const MINIMUM_SPAN_PT: f64 = 2.0;
const MINIMUM_CONTROL_DISTANCE_PT: f64 = 1.0;
const MAXIMUM_EXTENT_PT: f64 = 20_000.0;

/// An opaque authoring capability with the fence, family, and fixed start and
/// control points for a curved terminal arrow.
#[derive(Debug)]
pub struct CurvedElectronArrowGestureV1 {
    kind: CurvedTerminalArrowKindV1,
    capability: AuthoringCapabilityV1,
    fence: DocumentFenceV1,
    start: PresentationGesturePoint2V1,
    control: PresentationGesturePoint2V1,
}

/// A render plan for a candidate end point and the source facts used to issue it.
#[derive(Clone, Debug)]
pub struct CurvedElectronArrowPreviewV1 {
    kind: CurvedTerminalArrowKindV1,
    fence: DocumentFenceV1,
    start: PresentationGesturePoint2V1,
    control: PresentationGesturePoint2V1,
    end: PresentationGesturePoint2V1,
    plan: PresentationPreviewRenderPlanV1,
}

impl CurvedElectronArrowPreviewV1 {
    /// Borrow the renderer's resolved preview geometry for drawing the overlay.
    #[must_use]
    pub const fn plan(&self) -> &PresentationPreviewRenderPlanV1 {
        &self.plan
    }
}

/// Stable failure categories shared by the curved terminal-arrow families.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CurvedElectronArrowGestureCategoryV1 {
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
pub enum CurvedElectronArrowGestureRecoveryV1 {
    /// Refresh the snapshot and acquire a new gesture from the issuing session.
    RefreshAndRestart,
    /// Adjust the start, control, or end point and try the gesture again.
    ChangeGeometry,
    /// Clear the failed preview and leave the document as it is.
    DocumentUnchanged,
}

/// Failure while preparing or resolving a curved terminal-arrow gesture.
#[derive(Clone, Debug, Error, PartialEq)]
pub enum CurvedElectronArrowGestureErrorV1 {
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

impl CurvedElectronArrowGestureErrorV1 {
    /// Return the stable category for presenting the failure.
    #[must_use]
    pub const fn category(&self) -> CurvedElectronArrowGestureCategoryV1 {
        match self {
            Self::ForeignSession => CurvedElectronArrowGestureCategoryV1::ForeignSession,
            Self::StaleSnapshot => CurvedElectronArrowGestureCategoryV1::StaleSnapshot,
            Self::MismatchedPreview => CurvedElectronArrowGestureCategoryV1::MismatchedPreview,
            Self::Consumed => CurvedElectronArrowGestureCategoryV1::Consumed,
            Self::InvalidPoint => CurvedElectronArrowGestureCategoryV1::InvalidPoint,
            Self::CollapsedSpan => CurvedElectronArrowGestureCategoryV1::CollapsedSpan,
            Self::ControlTooNearChord => CurvedElectronArrowGestureCategoryV1::ControlTooNearChord,
            Self::ExceedsGeometryLimit => {
                CurvedElectronArrowGestureCategoryV1::ExceedsGeometryLimit
            }
            Self::RenderPreparation => CurvedElectronArrowGestureCategoryV1::RenderPreparation,
            Self::SessionConflict => CurvedElectronArrowGestureCategoryV1::SessionConflict,
        }
    }
    /// Return the recovery action associated with this failure.
    #[must_use]
    pub const fn recovery(&self) -> CurvedElectronArrowGestureRecoveryV1 {
        match self {
            Self::ForeignSession
            | Self::StaleSnapshot
            | Self::MismatchedPreview
            | Self::Consumed
            | Self::SessionConflict => CurvedElectronArrowGestureRecoveryV1::RefreshAndRestart,
            Self::CollapsedSpan | Self::ControlTooNearChord | Self::ExceedsGeometryLimit => {
                CurvedElectronArrowGestureRecoveryV1::ChangeGeometry
            }
            Self::InvalidPoint | Self::RenderPreparation => {
                CurvedElectronArrowGestureRecoveryV1::DocumentUnchanged
            }
        }
    }
}

/// Capture the start and control points for a curved electron-flow arrow.
///
/// # Errors
///
/// Returns an error if the session snapshot is unavailable or the fence is stale.
pub fn begin_curved_electron_arrow_gesture_v1(
    session: &DocumentSession,
    fence: DocumentFenceV1,
    start: PresentationGesturePoint2V1,
    control: PresentationGesturePoint2V1,
) -> Result<CurvedElectronArrowGestureV1, CurvedElectronArrowGestureErrorV1> {
    begin_curved_terminal_arrow_gesture_v1(
        session,
        fence,
        start,
        control,
        CurvedTerminalArrowKindV1::Electron,
    )
}

fn begin_curved_terminal_arrow_gesture_v1(
    session: &DocumentSession,
    fence: DocumentFenceV1,
    start: PresentationGesturePoint2V1,
    control: PresentationGesturePoint2V1,
    kind: CurvedTerminalArrowKindV1,
) -> Result<CurvedElectronArrowGestureV1, CurvedElectronArrowGestureErrorV1> {
    require_fence(session, fence)?;
    Ok(CurvedElectronArrowGestureV1 {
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
pub fn preview_curved_electron_arrow_gesture_v1(
    session: &DocumentSession,
    gesture: &CurvedElectronArrowGestureV1,
    end: PresentationGesturePoint2V1,
) -> Result<CurvedElectronArrowPreviewV1, CurvedElectronArrowGestureErrorV1> {
    require_fence(session, gesture.fence)?;
    let plan = preview_plan(gesture.kind, gesture.start, gesture.control, end)?;
    Ok(CurvedElectronArrowPreviewV1 {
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
pub fn resolve_curved_electron_arrow_gesture_v1(
    session: &DocumentSession,
    gesture: CurvedElectronArrowGestureV1,
    preview: CurvedElectronArrowPreviewV1,
) -> Result<SessionOperationTransitionRequestV1, CurvedElectronArrowGestureErrorV1> {
    if gesture.kind != preview.kind
        || gesture.fence != preview.fence
        || gesture.start != preview.start
        || gesture.control != preview.control
    {
        return Err(CurvedElectronArrowGestureErrorV1::MismatchedPreview);
    }
    require_fence(session, gesture.fence)?;
    Ok(SessionOperationTransitionRequestV1::new(
        gesture.fence.revision(),
        SessionOperation::V1(SessionOperationV1::CreateCurvedTerminalArrowV1(
            CreateCurvedTerminalArrowV1::new(
                gesture.kind,
                gesture.start,
                gesture.control,
                preview.end,
            ),
        )),
        TransitionAuthorizationV1::authoring_capability(gesture.capability),
    ))
}

fn require_fence(
    session: &DocumentSession,
    fence: DocumentFenceV1,
) -> Result<(), CurvedElectronArrowGestureErrorV1> {
    let snapshot = session
        .snapshot()
        .map_err(|_| CurvedElectronArrowGestureErrorV1::SessionConflict)?;
    (snapshot.revision() == fence.revision() && snapshot.digest() == &fence.digest())
        .then_some(())
        .ok_or(CurvedElectronArrowGestureErrorV1::StaleSnapshot)
}

fn preview_plan(
    kind: CurvedTerminalArrowKindV1,
    start: PresentationGesturePoint2V1,
    control: PresentationGesturePoint2V1,
    end: PresentationGesturePoint2V1,
) -> Result<PresentationPreviewRenderPlanV1, CurvedElectronArrowGestureErrorV1> {
    let dx = end.x() - start.x();
    let dy = end.y() - start.y();
    let span = dx.hypot(dy);
    if !span.is_finite() || span < MINIMUM_SPAN_PT {
        return Err(CurvedElectronArrowGestureErrorV1::CollapsedSpan);
    }
    if [start, control, end]
        .into_iter()
        .any(|point| point.x().abs() > MAXIMUM_EXTENT_PT || point.y().abs() > MAXIMUM_EXTENT_PT)
    {
        return Err(CurvedElectronArrowGestureErrorV1::ExceedsGeometryLimit);
    }
    let distance = ((control.x() - start.x()) * dy - (control.y() - start.y()) * dx).abs() / span;
    if !distance.is_finite() || distance < MINIMUM_CONTROL_DISTANCE_PT {
        return Err(CurvedElectronArrowGestureErrorV1::ControlTooNearChord);
    }
    let tangent_x = end.x() - control.x();
    let tangent_y = end.y() - control.y();
    let tangent = tangent_x.hypot(tangent_y);
    if tangent < MINIMUM_CONTROL_DISTANCE_PT {
        return Err(CurvedElectronArrowGestureErrorV1::ControlTooNearChord);
    }
    let request = PresentationArrowPreviewRequestV1::new(
        vec![point3(start), point3(control), point3(end)],
        ArrowProjectionKindV1::CurvedTerminal {
            terminal_kind: kind,
        },
        builtin_stroke(),
    )
    .map_err(|_| CurvedElectronArrowGestureErrorV1::InvalidPoint)?;
    lower_arrow_preview_v1(&request)
        .map_err(|_| CurvedElectronArrowGestureErrorV1::ControlTooNearChord)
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

/// Closed retro-arrow aliases retain the trusted opaque lifecycle while the
/// document-owned policy selects the persisted `type="retro"` grammar.
pub type CurvedRetroArrowGestureV1 = CurvedElectronArrowGestureV1;
/// Renderer-issued overlay and source facts for a curved retrosynthetic arrow.
pub type CurvedRetroArrowPreviewV1 = CurvedElectronArrowPreviewV1;
/// Stable curved-arrow failure categories for retrosynthetic authoring.
pub type CurvedRetroArrowGestureCategoryV1 = CurvedElectronArrowGestureCategoryV1;
/// Supported recovery actions for a failed curved retrosynthetic gesture.
pub type CurvedRetroArrowGestureRecoveryV1 = CurvedElectronArrowGestureRecoveryV1;
/// Failure while previewing or resolving a curved retrosynthetic arrow.
pub type CurvedRetroArrowGestureErrorV1 = CurvedElectronArrowGestureErrorV1;

/// Capture the start and control points for a curved retrosynthetic arrow.
///
/// # Errors
///
/// Returns an error if the session snapshot is unavailable or the fence is stale.
pub fn begin_curved_retro_arrow_gesture_v1(
    session: &DocumentSession,
    fence: DocumentFenceV1,
    start: PresentationGesturePoint2V1,
    control: PresentationGesturePoint2V1,
) -> Result<CurvedRetroArrowGestureV1, CurvedRetroArrowGestureErrorV1> {
    begin_curved_terminal_arrow_gesture_v1(
        session,
        fence,
        start,
        control,
        CurvedTerminalArrowKindV1::Retro,
    )
}

/// Derive the curved retrosynthetic overlay for the proposed end point.
///
/// # Errors
///
/// Uses the fence and geometry checks of [preview_curved_electron_arrow_gesture_v1].
pub fn preview_curved_retro_arrow_gesture_v1(
    session: &DocumentSession,
    gesture: &CurvedRetroArrowGestureV1,
    end: PresentationGesturePoint2V1,
) -> Result<CurvedRetroArrowPreviewV1, CurvedRetroArrowGestureErrorV1> {
    preview_curved_electron_arrow_gesture_v1(session, gesture, end)
}

/// Consume a retrosynthetic gesture and its preview to issue a transition request.
///
/// # Errors
///
/// Uses the preview and snapshot checks of [resolve_curved_electron_arrow_gesture_v1].
pub fn resolve_curved_retro_arrow_gesture_v1(
    session: &DocumentSession,
    gesture: CurvedRetroArrowGestureV1,
    preview: CurvedRetroArrowPreviewV1,
) -> Result<SessionOperationTransitionRequestV1, CurvedRetroArrowGestureErrorV1> {
    resolve_curved_electron_arrow_gesture_v1(session, gesture, preview)
}

/// Closed curved-normal-reaction-arrow aliases retain the shared opaque lifecycle.
pub type CurvedNormalReactionArrowGestureV1 = CurvedElectronArrowGestureV1;
/// Renderer-issued overlay and source facts for a curved normal reaction arrow.
pub type CurvedNormalReactionArrowPreviewV1 = CurvedElectronArrowPreviewV1;
/// Stable curved-arrow failure categories for curved normal reaction authoring.
pub type CurvedNormalReactionArrowGestureCategoryV1 = CurvedElectronArrowGestureCategoryV1;
/// Supported recovery actions for a failed curved normal reaction gesture.
pub type CurvedNormalReactionArrowGestureRecoveryV1 = CurvedElectronArrowGestureRecoveryV1;
/// Failure while previewing or resolving a curved normal reaction arrow.
pub type CurvedNormalReactionArrowGestureErrorV1 = CurvedElectronArrowGestureErrorV1;

/// Capture the start and control points for a curved normal reaction arrow.
///
/// # Errors
///
/// Returns an error if the session snapshot is unavailable or the fence is stale.
pub fn begin_curved_normal_reaction_arrow_gesture_v1(
    session: &DocumentSession,
    fence: DocumentFenceV1,
    start: PresentationGesturePoint2V1,
    control: PresentationGesturePoint2V1,
) -> Result<CurvedNormalReactionArrowGestureV1, CurvedNormalReactionArrowGestureErrorV1> {
    begin_curved_terminal_arrow_gesture_v1(
        session,
        fence,
        start,
        control,
        CurvedTerminalArrowKindV1::Normal,
    )
}

/// Derive the curved normal reaction overlay for the proposed end point.
///
/// # Errors
///
/// Uses the fence and geometry checks of [preview_curved_electron_arrow_gesture_v1].
pub fn preview_curved_normal_reaction_arrow_gesture_v1(
    session: &DocumentSession,
    gesture: &CurvedNormalReactionArrowGestureV1,
    end: PresentationGesturePoint2V1,
) -> Result<CurvedNormalReactionArrowPreviewV1, CurvedNormalReactionArrowGestureErrorV1> {
    preview_curved_electron_arrow_gesture_v1(session, gesture, end)
}

/// Consume a normal reaction arrow gesture and its preview to issue a transition request.
///
/// # Errors
///
/// Uses the preview and snapshot checks of [resolve_curved_electron_arrow_gesture_v1].
pub fn resolve_curved_normal_reaction_arrow_gesture_v1(
    session: &DocumentSession,
    gesture: CurvedNormalReactionArrowGestureV1,
    preview: CurvedNormalReactionArrowPreviewV1,
) -> Result<SessionOperationTransitionRequestV1, CurvedNormalReactionArrowGestureErrorV1> {
    resolve_curved_electron_arrow_gesture_v1(session, gesture, preview)
}
