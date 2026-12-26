use super::*;

impl DocumentSession {
    /// Capture a text placement anchor and bind it to the supplied document fence.
    ///
    /// Preparation checks the fence and derives the preview. Commit inserts the
    /// Text root and returns its durable identity.
    ///
    /// # Errors
    ///
    /// Returns [`crate::TextPlacementErrorV1::InvalidAnchor`] if the anchor is non-finite.
    ///
    /// # Examples
    ///
    /// ```
    /// use ferrum_document::{
    ///     AuthoredTextRunV1, DocumentFenceV1, DocumentSession,
    ///     PresentationGesturePoint2V1, TextPlacementContentV1,
    /// };
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let mut session = DocumentSession::load(r#"<cdml xmlns="urn:ferrum:cdml"/>"#)?;
    /// let before = session.snapshot()?;
    /// let fence = DocumentFenceV1::new(before.revision(), *before.digest());
    /// let anchor = PresentationGesturePoint2V1::new(72.0, 36.0)?;
    /// let gesture = session.begin_text_placement_gesture_v1(fence, anchor)?;
    /// let run = AuthoredTextRunV1::new("Sample", Vec::new())?;
    /// let content = TextPlacementContentV1::new(vec![run], None, None)?;
    /// let mut pending = session.prepare_text_placement_gesture_v1(&gesture, content)?;
    /// let committed = session.commit_text_placement_gesture_v1(&mut pending)?;
    /// assert_eq!(
    ///     committed.result().observation().snapshot().revision(),
    ///     before.revision() + 1,
    /// );
    /// # Ok(())
    /// # }
    /// ```
    pub fn begin_text_placement_gesture_v1(
        &self,
        fence: DocumentFenceV1,
        anchor: PresentationGesturePoint2V1,
    ) -> Result<crate::TextPlacementGestureV1, crate::TextPlacementErrorV1> {
        crate::text_placement_gesture_v1::begin(&self.authoring_capability_issuer, fence, anchor)
    }

    /// Prepare a renderer-admitted text candidate for the gesture and authored content.
    ///
    /// # Errors
    ///
    /// Returns an error for a foreign or stale gesture, or when the session or
    /// renderer cannot admit the prospective Text root.
    pub fn prepare_text_placement_gesture_v1(
        &mut self,
        gesture: &crate::TextPlacementGestureV1,
        content: crate::TextPlacementContentV1,
    ) -> Result<PendingTextPlacementV1, crate::TextPlacementErrorV1> {
        text_placement::prepare(self, gesture, content)
    }

    /// Commit the prepared Text root and return its identity and document observation.
    ///
    /// # Errors
    ///
    /// Returns an error when the placement is foreign, stale, consumed, or no longer
    /// eligible for renderer admission.
    pub fn commit_text_placement_gesture_v1(
        &mut self,
        pending: &mut PendingTextPlacementV1,
    ) -> Result<crate::CommittedTextPlacementV1, crate::TextPlacementErrorV1> {
        text_placement::commit(self, pending)
    }

    /// Begin a straight arrow or Plus gesture on the exact live document fence.
    ///
    /// # Errors
    ///
    /// Returns an error if the fence is stale or the style does not match the
    /// requested tool kind.
    pub fn begin_presentation_creation_gesture_v1(
        &self,
        fence: DocumentFenceV1,
        kind: PresentationGestureKindV1,
        start: PresentationGesturePoint2V1,
        style: PresentationGestureStyleV1,
        snap: PresentationGestureSnapPolicyV1,
    ) -> Result<PresentationCreationGestureV1, PresentationGestureErrorV1> {
        presentation_gesture::begin(self, fence, kind, start, style, snap)
    }

    /// Resolve the current pointer position into display geometry for the gesture.
    ///
    /// # Errors
    ///
    /// Returns an error for a foreign or stale gesture, for an arrow endpoint
    /// that produces invalid geometry, or if preview lowering fails.
    pub fn preview_presentation_creation_gesture_v1(
        &self,
        gesture: &PresentationCreationGestureV1,
        end: PresentationGesturePoint2V1,
    ) -> Result<PresentationCreationPreviewV1, PresentationGestureErrorV1> {
        presentation_gesture::preview(self, gesture, end)
    }

    /// Turn a matching gesture preview into a request for the session transition lifecycle.
    ///
    /// # Errors
    ///
    /// Returns an error if the capabilities are foreign or consumed, the preview
    /// belongs to a different gesture, or the fence is stale.
    pub fn resolve_presentation_creation_gesture_v1(
        &self,
        gesture: &PresentationCreationGestureV1,
        preview: &PresentationCreationPreviewV1,
    ) -> Result<SessionOperationTransitionRequestV1, PresentationGestureErrorV1> {
        presentation_gesture::resolve(self, gesture, preview)
    }
}
