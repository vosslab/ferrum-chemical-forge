//! Opaque, revision-fenced standalone Text authoring transaction.

use crate::{
    AuthoredTextRun, AuthoredTextStyle, AuthoringCapabilityIssuerV1, AuthoringCapabilityV1,
    DocumentFenceV1, PresentationGesturePoint2V1, Rgb24V1,
    authored_text_v1::{MAX_TEXT_FONT_SIZE, MIN_TEXT_FONT_SIZE, normalize_authored_text_runs},
};
use thiserror::Error;

/// Session-issued authority for a Text placement at one anchor and document fence.
///
/// Cloning a gesture preserves its capability. A successful commit consumes the
/// capability for every clone.
#[derive(Clone, Debug)]
pub struct TextPlacementGesture {
    pub(crate) capability: AuthoringCapabilityV1,
    pub(crate) fence: DocumentFenceV1,
    pub(crate) anchor: PresentationGesturePoint2V1,
}
impl TextPlacementGesture {
    /// Return the placement anchor in document coordinates.
    #[must_use]
    pub const fn anchor(&self) -> PresentationGesturePoint2V1 {
        self.anchor
    }

    pub(crate) fn same_preparation_gesture(&self, other: &Self) -> bool {
        self.capability.same_capability(&other.capability)
            && self.fence == other.fence
            && self.anchor == other.anchor
    }
}
/// Validated formatted runs and optional drawing-standard overrides for one Text root.
#[derive(Clone, Debug, PartialEq)]
pub struct TextPlacementContent {
    runs: Vec<AuthoredTextRun>,
    font_size: Option<u16>,
    color: Option<Rgb24V1>,
}
impl TextPlacementContent {
    /// Normalize adjacent runs that share the same styles and validate Text overrides.
    ///
    /// # Errors
    ///
    /// Returns `BlankContent` for empty or whitespace-only text, `UnsupportedStyle`
    /// for bold or italic runs, or `InvalidFontOverride` for a size outside 4 through 144.
    pub fn new(
        mut runs: Vec<AuthoredTextRun>,
        font_size: Option<u16>,
        color: Option<Rgb24V1>,
    ) -> Result<Self, TextPlacementError> {
        normalize_authored_text_runs(&mut runs).map_err(|_| TextPlacementError::BlankContent)?;
        if runs.iter().any(|run| {
            run.styles()
                .iter()
                .any(|style| matches!(style, AuthoredTextStyle::Bold | AuthoredTextStyle::Italic))
        }) {
            return Err(TextPlacementError::UnsupportedStyle);
        }
        if font_size
            .is_some_and(|value| !(MIN_TEXT_FONT_SIZE..=MAX_TEXT_FONT_SIZE).contains(&value))
        {
            return Err(TextPlacementError::InvalidFontOverride);
        }
        Ok(Self {
            runs,
            font_size,
            color,
        })
    }
    /// Borrow the normalized runs in display order.
    pub fn runs(&self) -> &[AuthoredTextRun] {
        &self.runs
    }
    /// Return the explicit font size, or `None` to use the drawing standard.
    pub fn font_size(&self) -> Option<u16> {
        self.font_size
    }
    /// Return the RGB override, or `None` to use the drawing standard.
    pub fn color(&self) -> Option<&Rgb24V1> {
        self.color.as_ref()
    }
}
/// Identity and authoritative observation returned after committing one Text root.
#[derive(Clone, Debug)]
pub struct CommittedTextPlacement {
    document_object_id: crate::DocumentObjectIdV1,
    result: crate::SessionOperationResult,
}
impl CommittedTextPlacement {
    pub(crate) fn new(
        document_object_id: crate::DocumentObjectIdV1,
        result: crate::SessionOperationResult,
    ) -> Self {
        Self {
            document_object_id,
            result,
        }
    }
    /// Return the durable document identity allocated for the newly placed Text.
    pub fn document_object_id(&self) -> &crate::DocumentObjectIdV1 {
        &self.document_object_id
    }
    /// Borrow the authoritative operation result after placement.
    pub fn result(&self) -> &crate::SessionOperationResult {
        &self.result
    }
}
/// Machine-readable categories for Text authoring refusals.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextPlacementErrorCategory {
    /// The gesture no longer identifies the live snapshot.
    StaleSnapshot,
    /// The gesture or pending placement belongs to another session.
    ForeignSession,
    /// The prepared preview and gesture describe different placements.
    MismatchedPreview,
    /// The placement capability has already been consumed.
    Consumed,
    /// The proposed placement coordinates are invalid.
    InvalidAnchor,
    /// The runs contain no visible content.
    BlankContent,
    /// The authored text requests an unsupported face style.
    UnsupportedStyle,
    /// The requested font size falls outside the authored Text range.
    InvalidFontOverride,
    /// The effective drawing standard cannot render the candidate.
    UnrenderableStandard,
    /// The renderer could not prepare or admit the candidate.
    RenderPreparation,
    /// The session could not prepare or finalize the document edit.
    SessionConflict,
}
/// Recovery action associated with a Text placement refusal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextPlacementRecovery {
    /// Discard the old tool gesture and begin a fresh placement.
    RestartTool,
    /// Choose an anchor with valid coordinates.
    ChooseAnotherLocation,
    /// Correct the runs or font override before preparing again.
    CorrectText,
    /// Repair the drawing standard used to render authored text.
    RepairDrawingStandard,
    /// Recover the renderer or canvas before preparing again.
    RecoverCanvas,
    /// Refresh session state and retry the edit.
    RefreshThenRetry,
}
/// Failure during the standalone Text placement lifecycle.
#[derive(Clone, Debug, Error, PartialEq)]
pub enum TextPlacementError {
    /// The live revision or digest changed from the gesture fence.
    #[error("Text placement snapshot is stale")]
    StaleSnapshot,
    /// The gesture or pending transition was issued by a different live session.
    #[error("Text placement belongs to another session")]
    ForeignSession,
    /// The prepared preview does not correspond to the supplied gesture.
    #[error("Text placement preview does not match the gesture")]
    MismatchedPreview,
    /// A successful commit already consumed the gesture or pending placement.
    #[error("Text placement gesture was already committed")]
    Consumed,
    /// The supplied anchor contains a non-finite coordinate.
    #[error("Text placement anchor is not finite")]
    InvalidAnchor,
    /// The runs are empty or contain only whitespace.
    #[error("Text content cannot be blank")]
    BlankContent,
    /// The placement requests bold or italic, which lack supported renderer faces.
    #[error("Bold and italic text require a renderer face and are unavailable")]
    UnsupportedStyle,
    /// The explicit font size is outside the inclusive range 4 through 144.
    #[error("Text font override is invalid")]
    InvalidFontOverride,
    /// The complete renderer output has no Text overlay for the candidate.
    #[error("The drawing standard cannot render authored Text")]
    UnrenderableStandard,
    /// The renderer could not prepare or admit the placement candidate.
    #[error("The renderer could not prepare the Text preview")]
    RenderPreparation,
    /// The document session could not construct or finalize the placement transaction.
    #[error("Text placement could not be prepared by the document session")]
    SessionConflict,
}
impl TextPlacementError {
    /// Return the stable refusal category for programmatic handling.
    pub const fn category(&self) -> TextPlacementErrorCategory {
        match self {
            Self::StaleSnapshot => TextPlacementErrorCategory::StaleSnapshot,
            Self::ForeignSession => TextPlacementErrorCategory::ForeignSession,
            Self::MismatchedPreview => TextPlacementErrorCategory::MismatchedPreview,
            Self::Consumed => TextPlacementErrorCategory::Consumed,
            Self::InvalidAnchor => TextPlacementErrorCategory::InvalidAnchor,
            Self::BlankContent => TextPlacementErrorCategory::BlankContent,
            Self::UnsupportedStyle => TextPlacementErrorCategory::UnsupportedStyle,
            Self::InvalidFontOverride => TextPlacementErrorCategory::InvalidFontOverride,
            Self::UnrenderableStandard => TextPlacementErrorCategory::UnrenderableStandard,
            Self::RenderPreparation => TextPlacementErrorCategory::RenderPreparation,
            Self::SessionConflict => TextPlacementErrorCategory::SessionConflict,
        }
    }
    /// Return the recovery action associated with this refusal.
    pub const fn recovery(&self) -> TextPlacementRecovery {
        match self {
            Self::InvalidAnchor => TextPlacementRecovery::ChooseAnotherLocation,
            Self::BlankContent | Self::UnsupportedStyle | Self::InvalidFontOverride => {
                TextPlacementRecovery::CorrectText
            }
            Self::UnrenderableStandard => TextPlacementRecovery::RepairDrawingStandard,
            Self::RenderPreparation => TextPlacementRecovery::RecoverCanvas,
            Self::SessionConflict => TextPlacementRecovery::RefreshThenRetry,
            _ => TextPlacementRecovery::RestartTool,
        }
    }
}
pub(crate) fn begin(
    issuer: &AuthoringCapabilityIssuerV1,
    fence: DocumentFenceV1,
    anchor: PresentationGesturePoint2V1,
) -> Result<TextPlacementGesture, TextPlacementError> {
    if !(anchor.x().is_finite() && anchor.y().is_finite()) {
        return Err(TextPlacementError::InvalidAnchor);
    }
    Ok(TextPlacementGesture {
        capability: issuer.issue(),
        fence,
        anchor,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::DocumentSession;

    fn content(styles: Vec<AuthoredTextStyle>) -> TextPlacementContent {
        TextPlacementContent::new(
            vec![AuthoredTextRun::new("H2O", styles).expect("run")],
            None,
            None,
        )
        .expect("content")
    }

    #[test]
    fn placement_commits_one_canonical_text_and_replays_never_mutate() {
        let mut session = DocumentSession::load(
            "<cdml xmlns=\"urn:ferrum:cdml\" version='26.07'><standard font_family=\"Atkinson Hyperlegible Next\"/></cdml>",
        )
        .expect("canonical bundled face remains renderable");
        let snapshot = session.snapshot().expect("snapshot");
        let gesture = session
            .begin_text_placement_gesture(
                DocumentFenceV1::new(snapshot.revision(), *snapshot.digest()),
                PresentationGesturePoint2V1::new(72.0, 36.0).expect("point"),
            )
            .expect("gesture");
        let mut preview = session
            .prepare_text_placement_gesture(&gesture, content(vec![AuthoredTextStyle::Subscript]))
            .expect("preview");
        let commit = session
            .commit_text_placement_gesture(&mut preview)
            .expect("commit");
        assert_eq!(commit.result().observation().snapshot().revision(), 1);
        let cdml = commit.result().observation().snapshot().cdml();
        assert!(
            cdml.contains("<ftext>&lt;sub&gt;H2O&lt;/sub&gt;</ftext>"),
            "{cdml}"
        );
        assert!(matches!(
            session.commit_text_placement_gesture(&mut preview),
            Err(TextPlacementError::Consumed)
        ));
        assert_eq!(session.snapshot().expect("snapshot").revision(), 1);
    }

    #[test]
    fn unsupported_face_style_is_rejected_without_a_candidate() {
        assert!(matches!(
            TextPlacementContent::new(
                vec![AuthoredTextRun::new("x", vec![AuthoredTextStyle::Bold]).expect("run")],
                None,
                None
            ),
            Err(TextPlacementError::UnsupportedStyle)
        ));
    }

    #[test]
    fn unknown_persisted_standard_refuses_text_preview_without_mutation() {
        let mut session = DocumentSession::load(
            "<cdml xmlns=\"urn:ferrum:cdml\"><standard font_family=\"Legacy Serif\"/></cdml>",
        )
        .expect("unknown persisted standard is retained for repair");
        let before = session.snapshot().expect("snapshot");
        let gesture = session
            .begin_text_placement_gesture(
                DocumentFenceV1::new(before.revision(), *before.digest()),
                PresentationGesturePoint2V1::new(1.0, 2.0).expect("point"),
            )
            .expect("gesture");

        assert!(matches!(
            session.prepare_text_placement_gesture(&gesture, content(Vec::new())),
            Err(TextPlacementError::UnrenderableStandard)
        ));
        assert_eq!(session.snapshot().expect("snapshot"), before);
    }

    #[test]
    fn placement_normalizes_adjacent_runs_but_retains_style_boundaries() {
        let mut session =
            DocumentSession::load("<cdml xmlns=\"urn:ferrum:cdml\"/>").expect("session");
        let snapshot = session.snapshot().expect("snapshot");
        let gesture = session
            .begin_text_placement_gesture(
                DocumentFenceV1::new(snapshot.revision(), *snapshot.digest()),
                PresentationGesturePoint2V1::new(1.0, 2.0).expect("point"),
            )
            .expect("gesture");
        let content = TextPlacementContent::new(
            vec![
                AuthoredTextRun::new("H", vec![]).expect("run"),
                AuthoredTextRun::new("2", vec![AuthoredTextStyle::Subscript]).expect("run"),
                AuthoredTextRun::new("O", vec![AuthoredTextStyle::Subscript]).expect("run"),
                AuthoredTextRun::new("!", vec![]).expect("run"),
            ],
            None,
            None,
        )
        .expect("content");
        assert_eq!(content.runs().len(), 3);
        assert_eq!(content.runs()[1].text(), "2O");
        let mut preview = session
            .prepare_text_placement_gesture(&gesture, content)
            .expect("preview");
        let commit = session
            .commit_text_placement_gesture(&mut preview)
            .expect("commit");
        assert!(
            commit
                .result()
                .observation()
                .snapshot()
                .cdml()
                .contains("<ftext>H&lt;sub&gt;2O&lt;/sub&gt;!</ftext>")
        );
    }

    #[test]
    fn render_refusals_have_non_retryable_recovery() {
        assert_eq!(
            TextPlacementError::UnrenderableStandard.category(),
            TextPlacementErrorCategory::UnrenderableStandard
        );
        assert_eq!(
            TextPlacementError::UnrenderableStandard.recovery(),
            TextPlacementRecovery::RepairDrawingStandard
        );
        assert_eq!(
            TextPlacementError::RenderPreparation.category(),
            TextPlacementErrorCategory::RenderPreparation
        );
        assert_eq!(
            TextPlacementError::RenderPreparation.recovery(),
            TextPlacementRecovery::RecoverCanvas
        );
    }
}
