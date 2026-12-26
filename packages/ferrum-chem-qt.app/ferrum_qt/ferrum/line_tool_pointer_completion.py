"""Completion routing for Ferrum line-tool pointer gestures."""

# PIP3 modules
import PySide6.QtCore
import PySide6.QtGui

# local repo modules
import ferrum_qt.ferrum.document_tab_errors
import ferrum_qt.ferrum.line_tool_intent
import ferrum_qt.ferrum.line_tool_interaction
import ferrum_qt.ferrum.regular_ring

_NativeLineTool = ferrum_qt.ferrum.line_tool_intent._NativeLineTool
_LineGestureIntent = ferrum_qt.ferrum.line_tool_intent._LineGestureIntent


class FerrumNativeLineToolPointerCompletionMixin:
	"""Own terminal line-tool completion routing."""
	#============================================
	def _complete_click_presentation_gesture(self, intent: _LineGestureIntent) -> None:
		"""Complete the current click-driven path or quadratic-arrow contract."""
		if intent.tool in self._draw_path_actions:
			self._complete_presentation_path_gesture(intent)
		elif intent.terminal_arrow is not None:
			self._complete_terminal_arrow_gesture(intent)
		elif intent.curved_equilibrium_arrow is not None:
			self._complete_curved_equilibrium_arrow_gesture(intent)

	#============================================
	def _complete_line_gesture(self, intent: _LineGestureIntent,
			event: PySide6.QtGui.QMouseEvent) -> None:
		"""Commit one still-current line-tool gesture and keep its tool available."""
		if self._line_gesture_intent is not intent:
			return
		if intent.tool is _NativeLineTool.ROTATE_ATOMS:
			self._complete_rotation_gesture(intent, event)
			return
		if intent.tool is _NativeLineTool.TRANSLATE_ROOTS:
			self._complete_translation_gesture(intent, event)
			return
		if intent.tool in (
			_NativeLineTool.DRAW_ARROW,
			_NativeLineTool.DRAW_EQUILIBRIUM_ARROW,
		):
			self._complete_presentation_gesture(intent, event.position().toPoint())
			return
		if intent.tool in self._draw_vector_actions:
			self._complete_vector_gesture(intent, event.position().toPoint())
			return
		if intent.tool is _NativeLineTool.DRAW_PLUS:
			self._complete_plus_gesture(intent)
			return
		if intent.tool is _NativeLineTool.INSERT_TEXT:
			self._complete_text_placement_gesture()
			return
		# Draw Bond owns opaque Rust endpoint admission, including intentional
		# blank-canvas starts that have no durable Qt atom identifier. Complete it
		# before the generic durable-origin guard required by committed tools.
		if intent.tool is _NativeLineTool.DRAW_BOND:
			if intent.direct_bond_gesture is None:
				return
			self._update_direct_bond_gesture(intent, event.position().toPoint())
			current = self._line_gesture_intent
			if (
				current is None
				or current.tool is not _NativeLineTool.DRAW_BOND
				or current.direct_bond_gesture is None
				or current.prepared_transition is None
			):
				return
			prepared = current.prepared_transition
			self._reset_line_gesture_start()
			try:
				self._commit_direct_bond_transition(current.tab, prepared)
			except Exception as exc:
				self._cancel_line_gesture()
				self._refresh_actions()
				self._show_edit_refusal(self._unavailable_edit_refusal(str(exc)))
				return
			presentation = current.direct_bond_presentation.description()
			result_message = self.tr(
				"Added one Ferrum {0} bond; drag again or press Esc."
			).format(presentation)
			self._finish_line_gesture(current, result_message)
			return
		if (
			intent is None
			or (
				intent.tool is not _NativeLineTool.ATTACH_CYCLOHEXANE_RING
				and intent.start_scene is None
			)
			or intent.press_scene is None
			or (
				intent.tool not in (
					_NativeLineTool.CREATE_WAVY,
					_NativeLineTool.CREATE_RECTANGULAR_BRACKET,
					_NativeLineTool.CREATE_ROUND_BRACKET,
					_NativeLineTool.INSERT_REGULAR_RING,
					_NativeLineTool.ATTACH_CYCLOHEXANE_RING,
				)
				and intent.start_atom_id is None
			)
		):
			return
		if intent.tool is _NativeLineTool.INSERT_REGULAR_RING:
			center = intent.regular_ring_center
			size = intent.regular_ring_size
			if center is None or size is None:
				return
			if not self._line_gesture_is_current(intent):
				self._cancel_line_gesture()
				self._show_edit_refusal(self._unavailable_edit_refusal(
					"The document changed before the ring was inserted. Try again.",
				))
				return
			self._reset_line_gesture_start()
			try:
				ferrum_qt.ferrum.regular_ring.insert_regular_ring(intent.tab, size, center)
			except ferrum_qt.ferrum.document_tab_errors.FerrumNativeDocumentTabMutationPresentationError:
				recovered = intent.tab.refresh_authoritative()
				if not recovered:
					self._cancel_line_gesture()
					self._refresh_actions()
					self._show_edit_refusal(self._unavailable_edit_refusal(
						"The regular ring was inserted, but its authoritative display still needs "
						"recovery; refresh before saving or editing.",
					))
					return
				self._finish_line_gesture(intent, self.tr(
					"Inserted one Ferrum {0}; the display was refreshed after installation recovery.",
				).format(ferrum_qt.ferrum.regular_ring.display_name(size)))
				return
			except (
				ferrum_qt.ferrum.engine.RevisionConflictError,
				ferrum_qt.ferrum.engine.PreparedOperationStaleSnapshotError,
				ferrum_qt.ferrum.engine.PreparedOperationRendererAdmissionError,
				ferrum_qt.ferrum.engine.PreparedOperationForeignSessionError,
				ferrum_qt.ferrum.engine.PreparedOperationConsumedError,
				ferrum_qt.ferrum.engine.PreparedOperationProvisionalCapabilityError,
			) as exc:
				self._cancel_line_gesture()
				self._refresh_actions()
				refusal = self._admitted_session_transition_refusal(exc)
				if refusal is None:
					raise RuntimeError("Ferrum could not classify a generic transition refusal")
				self._show_edit_refusal(refusal)
				return
			except (ValueError, ferrum_qt.ferrum.engine.OperationValidationError) as exc:
				self._cancel_line_gesture()
				self._refresh_actions()
				self._show_edit_refusal(self._unavailable_edit_refusal(str(exc)))
				return
			self._finish_line_gesture(intent, self.tr(
				"Inserted one Ferrum {0} ring; click again or press Esc.",
			).format(ferrum_qt.ferrum.regular_ring.display_name(size)))
			return
		if intent.tool is _NativeLineTool.ATTACH_CYCLOHEXANE_RING:
			pending = intent.attached_cyclohexane_pending
			if pending is None or intent.start_atom_id is None:
				if pending is not None:
					self._cancel_line_gesture()
					self._show_edit_refusal(self._unavailable_edit_refusal(
						"The attachment anchor is no longer available. Try again.",
					))
					return
				self.statusBar().showMessage(self.tr(
					"Drag away from an eligible atom to choose an attachment direction.",
				), 5000)
				return
			if not self._line_gesture_is_current(intent):
				self._cancel_line_gesture()
				self._show_edit_refusal(self._unavailable_edit_refusal(
					"The document changed before the ring was attached. Try again.",
				))
				return
			try:
				intent.tab.commit_attached_cyclohexane(pending)
			except Exception as exc:
				self._cancel_line_gesture()
				self._refresh_actions()
				self._show_edit_refusal(self._unavailable_edit_refusal(str(exc)))
				return
			self._reset_line_gesture_start()
			self._finish_line_gesture(intent, self.tr(
				"Attached one Ferrum cyclohexane ring; drag again or press Esc.",
			))
			return
		if not self._line_gesture_is_current(intent):
			self._cancel_line_gesture()
			self._show_edit_refusal(self._unavailable_edit_refusal(
				"The document changed during the gesture; no operation was accepted.",
			))
			return
		release_point = event.position().toPoint()
		release_scene = self._line_gesture_preview_target(intent, release_point)
		self._reset_line_gesture_start()
		if intent.tool is _NativeLineTool.CREATE_WAVY:
			try:
				intent.tab.create_wavy(
					float(intent.start_scene.x()), float(intent.start_scene.y()),
					float(release_scene.x()), float(release_scene.y()),
				)
			except Exception as exc:
				self._cancel_line_gesture()
				self._refresh_actions()
				self._show_edit_refusal(self._unavailable_edit_refusal(str(exc)))
				return
			self._finish_line_gesture(
				intent,
				self.tr("Added one Ferrum Wavy line; drag again or press Esc."),
			)
			return
		if intent.tool in (
			_NativeLineTool.CREATE_RECTANGULAR_BRACKET,
			_NativeLineTool.CREATE_ROUND_BRACKET,
		):
			rectangle = ferrum_qt.ferrum.line_tool_interaction._normalized_rect(
				intent.start_scene, release_scene,
			)
			try:
				create = (
					intent.tab.create_rectangular_bracket
					if intent.tool is _NativeLineTool.CREATE_RECTANGULAR_BRACKET
					else intent.tab.create_round_bracket
				)
				create(
					float(rectangle.left()), float(rectangle.top()),
					float(rectangle.right()), float(rectangle.bottom()),
				)
			except Exception as exc:
				self._cancel_line_gesture()
				self._refresh_actions()
				self._show_edit_refusal(self._unavailable_edit_refusal(str(exc)))
				return
			self._finish_line_gesture(
				intent,
				self.tr("Added one Ferrum bracket pair; drag again or press Esc."),
			)
			return
		start_atom_id = intent.start_atom_id
		assert start_atom_id is not None
		if intent.tool is _NativeLineTool.MOVE_ATOM:
			try:
				intent.tab.move_atom_to(
					start_atom_id, float(release_scene.x()), float(release_scene.y()),
				)
			except Exception as exc:
				self._cancel_line_gesture()
				self._refresh_actions()
				self._show_edit_refusal(self._unavailable_edit_refusal(str(exc)))
				return
			result_message = self.tr("Moved one Ferrum atom; drag again or press Esc.")
			self._finish_line_gesture(intent, result_message)
