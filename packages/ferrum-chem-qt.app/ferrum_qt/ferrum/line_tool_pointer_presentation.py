"""Presentation click collection for Ferrum line-tool gestures."""

# Standard Library
import dataclasses

# PIP3 modules
import PySide6.QtCore
import PySide6.QtGui

# local repo modules
import ferrum_qt.ferrum.curved_equilibrium_arrow
import ferrum_qt.ferrum.line_tool_intent
import ferrum_qt.ferrum.terminal_arrow

_NativeLineTool = ferrum_qt.ferrum.line_tool_intent._NativeLineTool
_LineGestureIntent = ferrum_qt.ferrum.line_tool_intent._LineGestureIntent


class FerrumNativeLineToolPresentationPointerMixin:
	"""Own presentation click collection, cancellation, and preview targets."""
	#============================================
	def _append_presentation_path_point(self, intent: _LineGestureIntent,
			event: PySide6.QtGui.QMouseEvent,
			record_press_token: bool = True) -> bool:
		"""Add one click through the opaque Rust path capability."""
		if self._line_gesture_intent is not intent or intent.path_gesture is None:
			return False
		viewport_point = event.position().toPoint()
		point = intent.tab.view.mapToScene(viewport_point)
		accepted_point_count = intent.path_progress.accepted_point_count
		import ferrum_qt.ferrum.engine as engine
		try:
			progress = intent.tab.add_presentation_path_gesture_point(
				intent.path_gesture, float(point.x()), float(point.y()),
			)
		except engine.PresentationPathGestureError as exc:
			if self._presentation_path_refusal_allows_continuation(exc):
				self._line_gesture_intent = dataclasses.replace(
					intent, last_accepted_path_press_viewport=None,
				)
				current = self._line_gesture_intent
				if current is not None:
					self._update_presentation_path_gesture(current, None)
			else:
				self._cancel_line_gesture(clear_status=False)
			self._show_presentation_path_refusal(exc)
			return False
		last_accepted_path_press_viewport = intent.last_accepted_path_press_viewport
		if record_press_token and progress.accepted_point_count > accepted_point_count:
			last_accepted_path_press_viewport = viewport_point
		self._line_gesture_intent = dataclasses.replace(
			intent,
			path_progress=progress,
			last_accepted_path_press_viewport=last_accepted_path_press_viewport,
		)
		current = self._line_gesture_intent
		if current is not None:
			self._show_presentation_path_point_guidance(intent.tool, progress)
			self._update_presentation_path_gesture(current, None)
		return self._line_gesture_intent is not None

	#============================================
	def _cancel_presentation_path_gesture(self, intent: _LineGestureIntent) -> None:
		"""Consume an active Rust path gesture before retiring its Qt routing state."""
		if intent.path_gesture is not None:
			import ferrum_qt.ferrum.engine as engine
			try:
				intent.tab.cancel_presentation_path_gesture(intent.path_gesture)
			except engine.PresentationPathGestureError as exc:
				self._show_presentation_path_refusal(exc)
		self._cancel_line_gesture()

	#============================================
	def _append_click_presentation_point(self, intent: _LineGestureIntent,
			event: PySide6.QtGui.QMouseEvent) -> None:
		"""Route one click to the exact multi-click presentation authoring contract."""
		if self._line_gesture_intent is not intent:
			return
		if intent.tool in self._draw_path_actions:
			self._append_presentation_path_point(intent, event)
		elif intent.terminal_arrow is not None:
			self._append_terminal_arrow_point(intent, event)
		elif intent.curved_equilibrium_arrow is not None:
			self._append_curved_equilibrium_arrow_point(intent, event)

	#============================================
	def _append_terminal_arrow_point(self, intent: _LineGestureIntent,
			event: PySide6.QtGui.QMouseEvent) -> None:
		"""Capture only start/control/end points; Rust owns all curve geometry."""
		if self._line_gesture_intent is not intent or intent.terminal_arrow is None:
			return
		point = intent.tab.view.mapToScene(event.position().toPoint())
		coordinate = (float(point.x()), float(point.y()))
		state = intent.terminal_arrow.append(coordinate)
		if state is intent.terminal_arrow:
			return
		if len(state.points) == 2:
			try:
				gesture = intent.tab.begin_terminal_arrow_gesture(
					state.kind, state.points[0], state.points[1],
				)
			except Exception as exc:
				self._cancel_line_gesture(clear_status=False)
				if ferrum_qt.ferrum.terminal_arrow.is_native_error(state.kind, exc):
					self._show_edit_refusal(self._terminal_arrow_refusal(state.kind, exc))
					return
				raise
			self._line_gesture_intent = dataclasses.replace(
				intent, terminal_arrow=state, presentation_gesture=gesture,
			)
			self._show_terminal_arrow_point_guidance(state.kind, 2)
			return
		if len(state.points) == 3:
			updated_intent = dataclasses.replace(intent, terminal_arrow=state)
			self._line_gesture_intent = updated_intent
			self._update_terminal_arrow_gesture(
				updated_intent, event.position().toPoint(),
			)
			current = self._line_gesture_intent
			if current is not None:
				self._complete_terminal_arrow_gesture(current)

	#============================================
	def _append_curved_equilibrium_arrow_point(self, intent: _LineGestureIntent,
			event: PySide6.QtGui.QMouseEvent) -> None:
		"""Capture exactly three points for the dedicated Rust equilibrium lifecycle."""
		if self._line_gesture_intent is not intent or intent.curved_equilibrium_arrow is None:
			return
		point = intent.tab.view.mapToScene(event.position().toPoint())
		coordinate = (float(point.x()), float(point.y()))
		state = intent.curved_equilibrium_arrow.append(coordinate)
		if state is intent.curved_equilibrium_arrow:
			return
		if len(state.points) == 2:
			try:
				gesture = intent.tab.begin_curved_equilibrium_arrow_gesture(
					state.points[0], state.points[1],
				)
			except Exception as exc:
				self._cancel_line_gesture(clear_status=False)
				if ferrum_qt.ferrum.curved_equilibrium_arrow.is_native_error(exc):
					self._show_curved_equilibrium_arrow_refusal(exc)
					return
				raise
			self._line_gesture_intent = dataclasses.replace(
				intent, curved_equilibrium_arrow=state, presentation_gesture=gesture,
			)
			self._show_curved_equilibrium_arrow_point_guidance(2)
			return
		if len(state.points) == 3:
			updated_intent = dataclasses.replace(
				intent, curved_equilibrium_arrow=state,
			)
			self._line_gesture_intent = updated_intent
			self._update_curved_equilibrium_arrow_gesture(
				updated_intent, event.position().toPoint(),
			)
			current = self._line_gesture_intent
			if current is not None:
				self._complete_curved_equilibrium_arrow_gesture(current)

	#============================================
	def _line_gesture_preview_target(
			self, intent: _LineGestureIntent, viewport_point: PySide6.QtCore.QPoint,
			) -> PySide6.QtCore.QPointF:
		"""Return the exact committed target for one mutable gesture preview."""
		raw_scene = intent.tab.view.mapToScene(viewport_point)
		if intent.tool is _NativeLineTool.MOVE_ATOM:
			if intent.start_scene is None or intent.press_scene is None:
				raise RuntimeError("Ferrum Move Atom gesture has no captured start point")
			target = intent.start_scene + raw_scene - intent.press_scene
			return intent.tab.view.snap_authored_scene_point(target)
		return intent.tab.view.snap_authored_scene_point(raw_scene)
