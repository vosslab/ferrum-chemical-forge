"""Ferrum pointer capture and primary line-gesture dispatch."""

# Standard Library
import dataclasses
import math

# PIP3 modules
import PySide6.QtCore
import PySide6.QtGui
import PySide6.QtWidgets

# local repo modules
import ferrum_qt.ferrum.direct_bond_gesture_tab
import ferrum_qt.ferrum.direct_root_preview
import ferrum_qt.ferrum.curved_equilibrium_arrow
import ferrum_qt.ferrum.line_tool_intent
import ferrum_qt.ferrum.presentation_creation_preview
import ferrum_qt.ferrum.presentation_vector_preview
import ferrum_qt.ferrum.presentation_path_preview
import ferrum_qt.ferrum.regular_ring
import ferrum_qt.ferrum.rotation
import ferrum_qt.ferrum.terminal_arrow
import ferrum_qt.ferrum.text_placement
import ferrum_qt.ferrum.text_placement_preview
import ferrum_qt.ferrum.native_mode_input
import ferrum_qt.ferrum.document_tab_errors
import ferrum_qt.ferrum.line_tool_interaction
import ferrum_qt.ferrum.line_tool_pointer_completion
import ferrum_qt.ferrum.line_tool_pointer_presentation
import ferrum_qt.modes.base_mode

_NativeLineTool = ferrum_qt.ferrum.line_tool_intent._NativeLineTool
_LineGestureIntent = ferrum_qt.ferrum.line_tool_intent._LineGestureIntent


class FerrumNativeLineToolPointerMixin(
		ferrum_qt.ferrum.line_tool_pointer_presentation.FerrumNativeLineToolPresentationPointerMixin,
		ferrum_qt.ferrum.line_tool_pointer_completion.FerrumNativeLineToolPointerCompletionMixin,
		):
	"""Own pointer capture and primary gesture state transitions."""
	_dispatch_native_mode_input = ferrum_qt.ferrum.native_mode_input.dispatch_native_mode_input
	_dispatch_line_mode_intent = ferrum_qt.ferrum.native_mode_input.dispatch_line_mode_intent
	def eventFilter(self, watched: PySide6.QtCore.QObject,
			event: PySide6.QtCore.QEvent) -> bool:
		"""Capture Ferrum pointer intent for native creation and Rust-issued overlays."""
		if self._dispatch_native_mode_input(watched, event):
			return True
		line_intent = self._line_gesture_intent
		if line_intent is not None and watched is line_intent.viewport:
			return self._line_gesture_event(event)
		intent = self._atom_insertion_intent
		if intent is None or watched is not intent.viewport:
			return super().eventFilter(watched, event)
		if event.type() == PySide6.QtCore.QEvent.Type.KeyPress:
			if (
				self._line_gesture_intent is not None
				and self._line_gesture_intent.tool in self._completion_click_actions
				and event.key() in (PySide6.QtCore.Qt.Key.Key_Return, PySide6.QtCore.Qt.Key.Key_Enter)
			):
				self._complete_click_presentation_gesture(self._line_gesture_intent)
				return True
			if (
				self._line_gesture_intent is not None
				and self._line_gesture_intent.tool in self._draw_path_actions
				and event.key() is PySide6.QtCore.Qt.Key.Key_Escape
			):
				self._cancel_presentation_path_gesture(self._line_gesture_intent)
				return True
			if self._keyboard_canvas_key_event(event):
				return True
			return super().eventFilter(watched, event)
		if event.type() != PySide6.QtCore.QEvent.Type.MouseButtonPress:
			return super().eventFilter(watched, event)
		if event.button() != PySide6.QtCore.Qt.MouseButton.LeftButton:
			return False
		self._complete_atom_insertion(event)
		return True

	#============================================
	def _line_gesture_event(self, event: PySide6.QtCore.QEvent) -> bool:
		"""Consume one pointer gesture without creating a Qt document model."""
		intent = self._line_gesture_intent
		if event.type() == PySide6.QtCore.QEvent.Type.KeyPress:
			if (
				intent is not None
				and intent.tool in self._completion_click_actions
				and event.key() in (PySide6.QtCore.Qt.Key.Key_Return, PySide6.QtCore.Qt.Key.Key_Enter)
			):
				self._complete_click_presentation_gesture(intent)
				return True
			if (
				intent is not None
				and intent.tool in self._draw_path_actions
				and event.key() is PySide6.QtCore.Qt.Key.Key_Escape
			):
				self._cancel_presentation_path_gesture(intent)
				return True
			if self._keyboard_canvas_key_event(event):
				return True
			return False
		if event.type() == PySide6.QtCore.QEvent.Type.FocusOut:
			if intent is not None:
				self._cancel_line_tool_after_focus_handoff(intent)
			return False
		if event.type() in (
			PySide6.QtCore.QEvent.Type.UngrabMouse,
			PySide6.QtCore.QEvent.Type.Hide,
		):
			self._cancel_line_gesture()
			return False
		if event.type() == PySide6.QtCore.QEvent.Type.MouseButtonPress:
			if event.button() != PySide6.QtCore.Qt.MouseButton.LeftButton:
				return False
			try:
				if (
					intent is not None
					and intent.tool in self._completion_click_actions
					and (
						intent.path_gesture is not None
					or intent.presentation_gesture is not None
					or intent.curved_equilibrium_arrow is not None
						or intent.terminal_arrow is not None
					)
				):
					self._append_click_presentation_point(intent, event)
					return True
				self._start_line_gesture(event)
			except (TypeError, ValueError) as exc:
				self._cancel_line_gesture()
				self._show_edit_refusal(self._unavailable_edit_refusal(str(exc)))
			return True
		if event.type() == PySide6.QtCore.QEvent.Type.MouseButtonDblClick:
			if event.button() != PySide6.QtCore.Qt.MouseButton.LeftButton:
				return False
			if intent is not None and intent.tool in self._completion_click_actions:
				if intent.tool in self._draw_path_actions:
					current = intent
					if (
						current is not None
						and event.position().toPoint()
						!= current.last_accepted_path_press_viewport
					):
						self._append_presentation_path_point(
							current, event, record_press_token=False,
						)
					current = self._line_gesture_intent
					if current is not None:
						self._complete_click_presentation_gesture(current)
				else:
					current = intent
					if current is not None:
						self._append_click_presentation_point(current, event)
					current = self._line_gesture_intent
					if current is not None:
						self._complete_click_presentation_gesture(current)
				return True
		if event.type() == PySide6.QtCore.QEvent.Type.MouseMove:
			try:
				self._update_line_gesture(event)
			except (TypeError, ValueError) as exc:
				self._cancel_line_gesture()
				self._show_edit_refusal(self._unavailable_edit_refusal(str(exc)))
			return self._line_gesture_intent is not None
		if event.type() == PySide6.QtCore.QEvent.Type.MouseButtonRelease:
			if event.button() != PySide6.QtCore.Qt.MouseButton.LeftButton:
				return False
			if intent is not None and intent.tool in self._draw_path_actions:
				return True
			try:
				if intent is not None:
					self._complete_line_gesture(intent, event)
			except (TypeError, ValueError) as exc:
				self._cancel_line_gesture()
				self._show_edit_refusal(self._unavailable_edit_refusal(str(exc)))
			return True
		return False

	#============================================
	def _restore_line_tool_focus_on_next_turn(self, intent: _LineGestureIntent) -> None:
		"""Reclaim the viewport after a menu action finishes its focus teardown."""
		PySide6.QtCore.QTimer.singleShot(
			0, lambda: self._restore_line_tool_focus_if_current(intent),
		)

	#============================================
	def _restore_line_tool_focus_if_current(self, intent: _LineGestureIntent) -> None:
		"""Request focus only for the same still-armed pointer intent."""
		if self._line_gesture_intent is intent:
			intent.viewport.setFocus()

	#============================================
	def _cancel_line_tool_after_focus_handoff(self, intent: _LineGestureIntent) -> None:
		"""Defer focus-loss cancellation so a popup-to-canvas handoff can settle."""
		PySide6.QtCore.QTimer.singleShot(
			0, lambda: self._cancel_line_tool_if_still_unfocused(intent),
		)

	#============================================
	def _cancel_line_tool_if_still_unfocused(self, intent: _LineGestureIntent) -> None:
		"""Cancel only the exact intent that still owns an unfocused viewport."""
		if self._line_gesture_intent is intent and not intent.viewport.hasFocus():
			self._cancel_line_gesture()

	#============================================
	def _start_line_gesture(self, event: PySide6.QtGui.QMouseEvent) -> None:
		"""Capture a durable start atom and create one disposable local preview."""
		intent = self._line_gesture_intent
		if intent is None:
			return
		if not self._line_gesture_is_current(intent):
			self._cancel_line_gesture()
			self._show_edit_refusal(self._unavailable_edit_refusal(
				"The document changed before the gesture; start the tool again.",
			))
			return
		point = event.position().toPoint()
		press_scene = intent.tab.view.mapToScene(point)
		if intent.tool in (
			_NativeLineTool.DRAW_ARROW,
			_NativeLineTool.DRAW_EQUILIBRIUM_ARROW,
		):
			try:
				import ferrum_qt.ferrum.engine as engine
				if intent.tool is _NativeLineTool.DRAW_ARROW:
					gesture = intent.tab.begin_straight_normal_arrow_gesture(
						float(press_scene.x()), float(press_scene.y()),
						engine.PresentationGestureSnapPolicyV1(),
					)
				else:
					gesture = intent.tab.begin_straight_equilibrium_arrow_gesture(
						float(press_scene.x()), float(press_scene.y()),
						engine.PresentationGestureSnapPolicyV1(),
					)
			except Exception as exc:
				self._cancel_line_gesture()
				self._show_edit_refusal(self._presentation_gesture_refusal(exc, intent.tool))
				return
			self._line_gesture_intent = dataclasses.replace(
				intent, press_scene=press_scene, presentation_gesture=gesture,
			)
			return
		if intent.tool in self._draw_vector_actions:
			try:
				import ferrum_qt.ferrum.engine as engine
				kind = {
					_NativeLineTool.DRAW_LINE: engine.PresentationVectorKindV1.line,
					_NativeLineTool.DRAW_RECTANGLE: engine.PresentationVectorKindV1.rectangle,
					_NativeLineTool.DRAW_SQUARE: engine.PresentationVectorKindV1.square,
					_NativeLineTool.DRAW_OVAL: engine.PresentationVectorKindV1.oval,
					_NativeLineTool.DRAW_CIRCLE: engine.PresentationVectorKindV1.circle,
				}[intent.tool]
				gesture = intent.tab.begin_presentation_vector_gesture(
					kind, float(press_scene.x()), float(press_scene.y()),
				)
			except Exception as exc:
				self._cancel_line_gesture()
				self._show_edit_refusal(self._vector_gesture_refusal(exc))
				return
			self._line_gesture_intent = dataclasses.replace(
				intent, press_scene=press_scene, vector_gesture=gesture,
			)
			return
		if intent.tool in self._draw_path_actions:
			import ferrum_qt.ferrum.engine as engine
			try:
				kind = {
					_NativeLineTool.DRAW_POLYLINE: engine.PresentationPathKindV1.polyline,
					_NativeLineTool.DRAW_POLYGON: engine.PresentationPathKindV1.polygon,
				}[intent.tool]
				gesture = intent.tab.begin_presentation_path_gesture(kind)
				progress = intent.tab.add_presentation_path_gesture_point(
					gesture, float(press_scene.x()), float(press_scene.y()),
				)
			except engine.PresentationPathGestureError as exc:
				self._cancel_line_gesture()
				self._show_presentation_path_refusal(exc)
				return
			self._line_gesture_intent = dataclasses.replace(
				intent, path_gesture=gesture,
				path_progress=progress,
				last_accepted_path_press_viewport=(
					point if progress.accepted_point_count > 0 else None
				),
			)
			self._show_presentation_path_point_guidance(intent.tool, progress)
			self._update_presentation_path_gesture(self._line_gesture_intent, None)
			return
		if intent.tool in (
				_NativeLineTool.DRAW_CURVED_ELECTRON_ARROW,
				_NativeLineTool.DRAW_CURVED_RETRO_ARROW,
				_NativeLineTool.DRAW_CURVED_REACTION_ARROW,
			):
			kind = ferrum_qt.ferrum.terminal_arrow.TerminalArrowKind.from_line_tool_value(
				intent.tool.value,
			)
			self._line_gesture_intent = dataclasses.replace(
				intent, press_scene=press_scene,
				terminal_arrow=ferrum_qt.ferrum.terminal_arrow.TerminalArrowState(
					kind, ((float(press_scene.x()), float(press_scene.y())),),
				),
			)
			self._show_terminal_arrow_point_guidance(kind, 1)
			return
		if intent.tool is _NativeLineTool.DRAW_CURVED_EQUILIBRIUM_ARROW:
			self._line_gesture_intent = dataclasses.replace(
				intent, press_scene=press_scene,
				curved_equilibrium_arrow=(
					ferrum_qt.ferrum.curved_equilibrium_arrow.CurvedEquilibriumArrowState(
						((float(press_scene.x()), float(press_scene.y())),),
					)
				),
			)
			self._show_curved_equilibrium_arrow_point_guidance(1)
			return
		if intent.tool is _NativeLineTool.DRAW_PLUS:
			try:
				gesture = intent.tab.begin_plus_placement_gesture(
					float(press_scene.x()), float(press_scene.y()),
				)
				preview = intent.tab.preview_plus_placement_gesture(
					gesture, float(press_scene.x()), float(press_scene.y()),
				)
				overlay = ferrum_qt.ferrum.presentation_creation_preview.create_presentation_preview(
					intent.tab, preview.plan,
				)
			except Exception as exc:
				self._cancel_line_gesture()
				self._show_edit_refusal(self._presentation_gesture_refusal(exc))
				return
			self._line_gesture_intent = dataclasses.replace(
				intent, press_scene=press_scene, presentation_gesture=gesture,
				presentation_preview=preview, preview=overlay,
			)
			return
		if intent.tool is _NativeLineTool.INSERT_TEXT:
			dialog = None
			font_changes = None
			runs = None
			try:
				gesture = intent.tab.begin_text_placement_gesture(
					float(press_scene.x()), float(press_scene.y()),
				)
				defaults = intent.tab.text_placement_defaults(gesture)
				model = ferrum_qt.ferrum.text_placement.dialog_model_from_defaults(defaults)
				dialog = ferrum_qt.ferrum.text_placement.dialog_for_placement(
					model, self, intent.tab.document_display_palette,
				)
				result = PySide6.QtWidgets.QDialog.DialogCode(dialog.exec())
				accepted = result is PySide6.QtWidgets.QDialog.DialogCode.Accepted
				if accepted:
					font_changes = dict(dialog.changes())
					runs = ferrum_qt.ferrum.text_placement.runs_from_dialog(dialog.get_runs())
			except Exception as exc:
				self._cancel_line_gesture()
				self._show_edit_refusal(self._text_placement_refusal(exc))
				return
			finally:
				if dialog is not None:
					dialog.deleteLater()
			if not accepted:
				self._cancel_line_gesture(clear_status=False)
				intent.viewport.setFocus()
				self.statusBar().showMessage(self.tr(
					"Text insertion cancelled. Selection and document are unchanged.",
				), 5000)
				return
			try:
				if type(font_changes) is not dict or type(runs) is not tuple:
					raise RuntimeError("Ferrum Text dialog did not return immutable authoring values")
				preview = intent.tab.preview_text_placement_gesture(
					gesture, runs,
					font_changes.get("font_size"),
					font_changes.get("font_color"),
				)
				overlay = ferrum_qt.ferrum.text_placement_preview.create_text_placement_overlay(
					intent.tab, preview.overlay,
				)
			except Exception as exc:
				self._cancel_line_gesture()
				self._show_edit_refusal(self._text_placement_refusal(exc))
				return
			self._line_gesture_intent = dataclasses.replace(
				intent, press_scene=press_scene, text_gesture=gesture,
				text_preview=preview, preview=overlay,
			)
			self._complete_text_placement_gesture()
			return
		if intent.tool is _NativeLineTool.INSERT_REGULAR_RING:
			center = intent.tab.view.snap_authored_scene_point(press_scene)
			if (
				intent.tab.durable_atom_at_viewport_point(point) is not None
				or intent.tab.durable_atom_at_viewport_point(
					intent.tab.view.mapFromScene(center),
				) is not None
			):
				self.statusBar().showMessage(
					self.tr("Choose an empty page location to insert a separate ring."), 5000,
				)
				return
			try:
				if not math.isfinite(center.x()) or not math.isfinite(center.y()):
					raise ValueError("Choose a finite empty page location to insert a separate ring.")
			except Exception as exc:
				self._cancel_line_gesture()
				self._show_edit_refusal(self._unavailable_edit_refusal(str(exc)))
				return
			self._line_gesture_intent = dataclasses.replace(
				intent, start_scene=center, press_scene=press_scene,
				regular_ring_center=PySide6.QtCore.QPointF(center),
			)
			return
		if intent.tool is _NativeLineTool.ATTACH_CYCLOHEXANE_RING:
			atom_id = intent.tab.durable_attachment_atom_at_viewport_point(point)
			if atom_id is None:
				self.statusBar().showMessage(self.tr(
					"Attach Cyclohexane Ring needs an eligible existing atom; try again.",
				), 5000)
				return
			self._line_gesture_intent = dataclasses.replace(
				intent, start_atom_id=atom_id, press_scene=press_scene,
			)
			return
		if intent.tool is _NativeLineTool.DRAW_BOND:
			try:
				start_probe = intent.tab.direct_bond_pointer_probe_at_viewport_point(point)
				# Freeze the current shared next-drawing choice with the  probe.
				drawing = self._drawing_parameters.snapshot()
				gesture = intent.tab.begin_direct_bond_gesture(
					start_probe,
					drawing.bond_presentation(intent.direct_bond_presentation),
					intent.tab.view.hex_grid_snap_enabled,
				)
			except Exception as exc:
				self._cancel_line_gesture()
				if not self._is_direct_bond_begin_refusal(exc):
					raise
				self._show_direct_bond_refusal(exc)
				return
			presentation = intent.direct_bond_presentation.description()
			message = (
				self.tr("Drawing a normal {0} bond. Release over an atom or empty space.").format(
					drawing.order_name,
				)
				if intent.direct_bond_presentation is (
					ferrum_qt.ferrum.drawing_parameters.DirectBondPresentation.NORMAL
				)
				else self.tr(
					"Drawing a {0} bond from stereo tip to base. Release over an atom or empty space."
				).format(presentation)
			)
			self.statusBar().showMessage(message)
			self._line_gesture_intent = dataclasses.replace(
				intent,
				drawing=drawing,
				start_scene=press_scene,
				press_scene=press_scene,
				direct_bond_start_probe=start_probe,
				direct_bond_snap_enabled=intent.tab.view.hex_grid_snap_enabled,
				direct_bond_gesture=gesture,
			)
			return
		if intent.tool is _NativeLineTool.ROTATE_ATOMS:
			self._start_rotation_gesture(intent, press_scene)
			return
		if intent.tool is _NativeLineTool.TRANSLATE_ROOTS:
			self._start_translation_gesture(intent, press_scene, event.modifiers())
			return
		if intent.tool in (
			_NativeLineTool.CREATE_WAVY,
			_NativeLineTool.CREATE_RECTANGULAR_BRACKET,
			_NativeLineTool.CREATE_ROUND_BRACKET,
		):
			start_scene = intent.tab.view.snap_authored_scene_point(press_scene)
			try:
				preview = (
					self._new_bracket_preview(intent.tab, start_scene)
					if intent.tool in (
						_NativeLineTool.CREATE_RECTANGULAR_BRACKET,
						_NativeLineTool.CREATE_ROUND_BRACKET,
					)
					else self._new_line_preview(intent.tab, start_scene)
				)
			except Exception as exc:
				self._cancel_line_gesture()
				self._show_direct_bond_refusal(exc)
				return
			self._line_gesture_intent = dataclasses.replace(
				intent, start_scene=start_scene, press_scene=press_scene, preview=preview,
			)
			return
		atom_id = intent.tab.durable_atom_at_viewport_point(point)
		if atom_id is None:
			message = (
				self.tr("Draw Bond must start on an existing atom.")
				if intent.tool is _NativeLineTool.DRAW_BOND
				else self.tr("Move Atom must start on an existing atom.")
			)
			self.statusBar().showMessage(message, 5000)
			return
		start_scene = intent.tab.durable_atom_scene_position(atom_id)
		try:
			preview = self._new_line_preview(intent.tab, start_scene)
		except Exception as exc:
			self._cancel_line_gesture()
			self._show_edit_refusal(self._unavailable_edit_refusal(str(exc)))
			return
		self._line_gesture_intent = dataclasses.replace(
			intent, start_atom_id=atom_id, start_scene=start_scene,
			press_scene=press_scene, preview=preview,
		)

	#============================================
	@staticmethod
	def _is_direct_bond_begin_refusal(error: Exception) -> bool:
		"""Accept only typed  failures with a closed nonmodal recovery."""
		import ferrum_qt.ferrum.engine as engine
		return type(error) in (
			engine.DirectBondPointerProbeError,
			engine.DirectBondAdmissionRefusal,
		)

	#============================================
	def _update_line_gesture(self, event: PySide6.QtGui.QMouseEvent) -> None:
		"""Move only the disposable Qt-local preview line."""
		intent = self._line_gesture_intent
		if intent is not None and intent.tool is _NativeLineTool.ROTATE_ATOMS:
			self._update_rotation_gesture(intent, event)
			return
		if intent is not None and intent.tool is _NativeLineTool.TRANSLATE_ROOTS:
			self._update_translation_gesture(intent, event)
			return
		if intent is not None and intent.tool in (
			_NativeLineTool.DRAW_ARROW,
			_NativeLineTool.DRAW_EQUILIBRIUM_ARROW,
		):
			self._update_presentation_gesture(intent, event.position().toPoint())
			return
		if intent is not None and intent.tool in self._draw_vector_actions:
			self._update_vector_gesture(intent, event.position().toPoint())
			return
		if intent is not None and intent.tool in self._draw_path_actions:
			self._update_presentation_path_gesture(intent, event.position().toPoint())
			return
		if intent is not None and intent.terminal_arrow is not None:
			self._update_terminal_arrow_gesture(intent, event.position().toPoint())
			return
		if intent is not None and intent.curved_equilibrium_arrow is not None:
			self._update_curved_equilibrium_arrow_gesture(intent, event.position().toPoint())
			return
		if intent is not None and intent.tool is _NativeLineTool.ATTACH_CYCLOHEXANE_RING:
			if intent.start_atom_id is None or intent.attached_cyclohexane_pending is not None:
				return
			try:
				pending = intent.tab.begin_attached_cyclohexane(
					intent.start_atom_id,
					intent.tab.view.mapToScene(event.position().toPoint()),
				)
				overlay = intent.tab.preview_attached_cyclohexane(pending)
				preview = ferrum_qt.ferrum.direct_bond_overlay.create_overlay(
					intent.tab, overlay,
				)
			except Exception as exc:
				self._cancel_line_gesture()
				self._show_edit_refusal(self._unavailable_edit_refusal(str(exc)))
				return
			self._line_gesture_intent = dataclasses.replace(
				intent, preview=preview, attached_cyclohexane_pending=pending,
			)
			return
		if intent is None or intent.preview is None or intent.start_scene is None:
			if (
				intent is not None
				and intent.tool is _NativeLineTool.DRAW_BOND
				and intent.direct_bond_gesture is not None
			):
				self._update_direct_bond_gesture(intent, event.position().toPoint())
			return
		if intent.tool is _NativeLineTool.INSERT_REGULAR_RING:
			return
		if intent.tool is _NativeLineTool.DRAW_BOND and intent.direct_bond_gesture is not None:
			self._update_direct_bond_gesture(intent, event.position().toPoint())
			return
		if not self._line_gesture_is_current(intent):
			self._cancel_line_gesture()
			self._show_edit_refusal(self._unavailable_edit_refusal(
				"The document changed during the gesture; no operation was accepted.",
			))
			return
		if not ferrum_qt.canvas.graphics_disposal.is_valid_native_wrapper(intent.preview):
			self._cancel_line_gesture()
			return
		current = self._line_gesture_preview_target(intent, event.position().toPoint())
		if intent.tool in (
			_NativeLineTool.CREATE_RECTANGULAR_BRACKET,
			_NativeLineTool.CREATE_ROUND_BRACKET,
		):
			assert isinstance(intent.preview, PySide6.QtWidgets.QGraphicsRectItem)
			intent.preview.setRect(ferrum_qt.ferrum.line_tool_interaction._normalized_rect(
				intent.start_scene, current,
			))
		else:
			self._update_line_preview(intent, current)

