"""Text completion for Ferrum line gestures."""

# local repo modules
import ferrum_qt.ferrum.line_tool_intent

_NativeLineTool = ferrum_qt.ferrum.line_tool_intent._NativeLineTool


class FerrumNativeLineToolTextCompletionMixin:
	"""Own one cohesive line-tool completion responsibility."""
	#============================================
	def _complete_text_placement_gesture(self) -> None:
		"""Commit one exact Text preview, then select its durable Rust root."""
		intent = self._line_gesture_intent
		if (
			intent is None or intent.tool is not _NativeLineTool.INSERT_TEXT
			or not self._line_gesture_is_current(intent)
			or intent.text_gesture is None or intent.text_preview is None
		):
			return
		try:
			commit = intent.tab.commit_text_placement_gesture(
				intent.text_gesture, intent.text_preview,
			)
		except ferrum_qt.ferrum.document_tab.FerrumNativeDocumentTabMutationPresentationError:
			self._replace_render_interaction_selection(None, intent.tab)
			recovered = intent.tab.refresh_authoritative()
			self._finish_line_gesture(intent, self.tr(
				"Text added; the display was refreshed after installation recovery."
				if recovered else
				"Text added. Display recovery is required before further editing.",
			))
			self._show_edit_refusal(self._unavailable_edit_refusal(
				"Text was added. Ferrum refreshed the authoritative Rust display; select it again before moving it."
				if recovered else
				"Text was added, but its authoritative display still needs recovery; refresh or reopen before saving or editing.",
			))
			return
		except Exception as exc:
			self._cancel_line_gesture()
			self._refresh_actions()
			self._show_edit_refusal(self._text_placement_refusal(exc))
			return
		if not self._restore_created_presentation_root_selection(
				intent.tab, commit.document_object_id,
		):
			recovered = intent.tab.refresh_authoritative()
			self._finish_line_gesture(intent, self.tr(
				"Text added; the display was refreshed after selection recovery."
				if recovered else
				"Text added. Display recovery is required before further editing.",
			))
			self._show_edit_refusal(self._unavailable_edit_refusal(
				"Text was added. Ferrum refreshed the authoritative Rust display; select it again before moving it."
				if recovered else
				"Text was added, but its durable selection could not be restored; refresh or reopen before selecting or moving it.",
			))
			return
		self._finish_line_gesture(intent, self.tr(
			"Text added; click another page location or press Esc.",
		))

	#============================================
	def _text_placement_refusal(self, error: Exception) -> object:
		"""Present closed Rust Text failures without parsing error prose for policy."""
		import ferrum_qt.ferrum.engine as engine
		category = getattr(error, "category", None)
		if category is engine.TextPlacementErrorCategoryV1.unrenderable_standard:
			message = "Text insertion is unchanged. Repair the drawing standard, then start the tool again."
		elif category in (
			engine.TextPlacementErrorCategoryV1.blank_content,
			engine.TextPlacementErrorCategoryV1.unsupported_style,
			engine.TextPlacementErrorCategoryV1.invalid_font_override,
		):
			message = "Text insertion is unchanged. Correct the text or supported formatting and try again."
		elif category in (
			engine.TextPlacementErrorCategoryV1.stale_snapshot,
			engine.TextPlacementErrorCategoryV1.session_conflict,
		):
			message = "Text insertion is unchanged. Refresh the Rust view and start the tool again."
		else:
			message = "Text insertion is unchanged. Choose another location or restart the tool."
		return self._unavailable_edit_refusal(message)
