"""Ferrum direct-bond and presentation completion dispatch."""

# Standard Library
import dataclasses

# PIP3 modules
import PySide6.QtCore

# local repo modules
import ferrum_qt.ferrum.direct_bond_gesture_tab
import ferrum_qt.ferrum.direct_bond_overlay
import ferrum_qt.ferrum.line_tool_completion_presentation
import ferrum_qt.ferrum.line_tool_completion_text
import ferrum_qt.ferrum.line_tool_intent

_LineGestureIntent = ferrum_qt.ferrum.line_tool_intent._LineGestureIntent


class FerrumNativeLineToolCompletionMixin(
		ferrum_qt.ferrum.line_tool_completion_presentation.FerrumNativeLineToolPresentationCompletionMixin,
		ferrum_qt.ferrum.line_tool_completion_text.FerrumNativeLineToolTextCompletionMixin,
		):
	"""Own direct-bond completion and presentation dispatch."""
	#============================================
	def _update_direct_bond_gesture(self, intent: _LineGestureIntent,
			viewport_point: PySide6.QtCore.QPoint) -> None:
		"""Replace the preview with one exact Rust-admitted direct-bond candidate."""
		start_probe = intent.direct_bond_start_probe
		gesture = intent.direct_bond_gesture
		if start_probe is None or gesture is None or intent.drawing is None:
			return
		if not self._line_gesture_is_current(intent):
			self._cancel_line_gesture()
			self._show_edit_refusal(self._unavailable_edit_refusal(
				"The document changed during Draw Bond; refresh and start again.",
			))
			return
		import ferrum_qt.ferrum.engine as engine
		try:
			end_probe = intent.tab.direct_bond_pointer_probe_at_viewport_point(viewport_point)
			request = intent.tab.resolve_direct_bond_end(gesture, end_probe)
			prepared = intent.tab.prepare_session_operation_transition_v1(request)
		except engine.DirectBondPointerProbeError as exc:
			self._cancel_line_gesture()
			self._show_direct_bond_refusal(exc)
			return
		except engine.DirectBondAdmissionRefusal as exc:
			self._cancel_line_gesture()
			self._show_direct_bond_refusal(exc)
			return
		except engine.OperationValidationError as exc:
			self._cancel_line_gesture()
			self._show_edit_refusal(self._unavailable_edit_refusal(str(exc)))
			return
		if type(prepared) is not engine.PreparedSessionTransitionV1:
			self._cancel_line_gesture()
			raise RuntimeError("Ferrum direct-bond preparation returned an unknown transition")
		try:
			next_gesture = intent.tab.begin_direct_bond_gesture(
				start_probe,
				intent.drawing.bond_presentation(intent.direct_bond_presentation),
				intent.direct_bond_snap_enabled,
			)
		except Exception as exc:
			self._cancel_line_gesture()
			if self._is_direct_bond_begin_refusal(exc):
				self._show_direct_bond_refusal(exc)
				return
			raise
		try:
			presentation = prepared.presentation_v1()
			overlay_contract = presentation.precommit_overlay
			if overlay_contract is None:
				raise RuntimeError("Ferrum direct-bond transition has no precommit overlay")
			overlay = ferrum_qt.ferrum.direct_bond_overlay.create_overlay(
				intent.tab, overlay_contract,
			)
		except Exception:
			self._cancel_line_gesture()
			raise
		self._dispose_line_preview(intent.preview)
		self._line_gesture_intent = dataclasses.replace(
			intent, preview=overlay, direct_bond_gesture=next_gesture,
			prepared_transition=prepared,
		)

	#============================================
	def _commit_direct_bond_transition(self, tab: object, prepared: object) -> object:
		"""Redeem a generic transition and apply Draw Bond's caller-owned selection."""
		result = tab.commit_session_operation_transition_v1(prepared)
		outcome = result.outcome
		if outcome.kind != "direct_bond_v1" or outcome.direct_bond is None:
			raise RuntimeError("Ferrum direct-bond transition returned an unknown outcome")
		bond_document_object_id = outcome.direct_bond.bond_document_object_id
		if type(bond_document_object_id) is not str or not bond_document_object_id:
			raise RuntimeError("Ferrum direct-bond transition returned an invalid bond document ID")
		tab._install_mutation_result(result, (bond_document_object_id,))
		return result

	#============================================
	def _commit_created_presentation_root_transition(self, tab: object,
			request: object,
			expected_root_kind: "ferrum_qt.ferrum.engine.CreatedPresentationRootKindV1",
			recovery_message: str,
			) -> tuple[object, str] | None:
		"""Redeem one visual request through the generic authority and install Rust truth."""
		import ferrum_qt.ferrum.engine as engine
		if type(expected_root_kind) is not engine.CreatedPresentationRootKindV1:
			raise TypeError("Ferrum visual transitions require a typed expected root kind")
		try:
			prepared = tab.prepare_session_operation_transition_v1(request)
			result = tab.commit_session_operation_transition_v1(prepared)
		except (engine.OperationValidationError, engine.PreparedOperationError):
			self._cancel_line_gesture()
			self._refresh_actions()
			self._show_edit_refusal(self._unavailable_edit_refusal(recovery_message))
			return None
		outcome = result.outcome
		created = outcome.created_presentation_root
		if outcome.kind != "created_presentation_root_v1" or created is None:
			raise RuntimeError("Ferrum visual transition returned an unknown operation outcome")
		if created.kind != expected_root_kind:
			raise RuntimeError("Ferrum visual transition returned an unexpected root kind")
		root_document_object_id = created.document_object_id
		if type(root_document_object_id) is not str or not root_document_object_id:
			raise RuntimeError("Ferrum visual transition returned an invalid root document ID")
		tab._install_mutation_result(result, (root_document_object_id,))
		return result, root_document_object_id

	#============================================
	def _restore_created_presentation_root_selection(self, tab: object,
			root_document_object_id: str) -> bool:
		"""Select one committed root unless Rust reports the fresh interaction is stale."""
		import ferrum_qt.ferrum.engine as engine
		from ferrum_qt.ferrum.document_tab_errors import FerrumNativeDocumentTabMutationPresentationError
		try:
			observation = tab.observe_direct_root_interaction()
			selection = tab.select_direct_roots(
				observation, None, engine.RenderInteractionQueryV1.root(
					root_document_object_id, engine.RenderInteractionModifierV1.replace,
				),
			)
			self._replace_render_interaction_selection(selection, tab)
		except (
			engine.RevisionConflictError,
			engine.RenderInteractionError,
			FerrumNativeDocumentTabMutationPresentationError,
		):
			self._replace_render_interaction_selection(None, tab)
			return False
		return True

	#============================================
	@staticmethod
	def _direct_bond_refusal_message(refusal: object) -> str:
		"""Explain a typed ordinary Rust endpoint refusal without parsing strings."""
		import ferrum_qt.ferrum.engine as engine
		if type(refusal) is engine.DirectBondPointerProbeError:
			if refusal.recovery == engine.DirectBondPointerProbeRecovery.refresh_and_restart:
				return "Refresh the Rust view and start Draw Bond again."
			if refusal.category == engine.DirectBondPointerProbeCategory.ambiguous_atom:
				return "Choose one atom clearly or an empty endpoint, then start Draw Bond again."
			if refusal.recovery == engine.DirectBondPointerProbeRecovery.adjust_endpoint:
				return "Choose a different atom or empty endpoint, then start Draw Bond again."
			return "Choose a finite pointer position and start Draw Bond again."
		if type(refusal) is engine.DirectBondAdmissionRefusal:
			if (
				refusal.category in (
					engine.DirectBondAdmissionCategory.self_loop,
					engine.DirectBondAdmissionCategory.unknown_start_atom,
					engine.DirectBondAdmissionCategory.unknown_end_atom,
					engine.DirectBondAdmissionCategory.invalid_endpoint_input,
					engine.DirectBondAdmissionCategory.collapsed_endpoint,
					engine.DirectBondAdmissionCategory.cross_molecule,
					engine.DirectBondAdmissionCategory.duplicate_bond,
					engine.DirectBondAdmissionCategory.exceeds_chemistry_capacity,
					engine.DirectBondAdmissionCategory.unsupported_chemistry_admission,
				)
				and refusal.recovery == engine.DirectBondAdmissionRecovery.adjust_endpoint
			):
				return "Choose a different atom or empty endpoint, then start Draw Bond again."
			if (
				refusal.category in (
					engine.DirectBondAdmissionCategory.foreign_session,
					engine.DirectBondAdmissionCategory.stale_revision,
					engine.DirectBondAdmissionCategory.stale_digest,
				)
				and refusal.recovery == engine.DirectBondAdmissionRecovery.refresh_and_restart
			):
				return "Refresh the Rust view and start Draw Bond again."
			if (
				refusal.category in (
					engine.DirectBondAdmissionCategory.unsupported_presentation,
					engine.DirectBondAdmissionCategory.unrenderable_candidate,
				)
				and refusal.recovery == engine.DirectBondAdmissionRecovery.change_presentation
			):
				return "Choose a supported bond appearance and start Draw Bond again."
			raise RuntimeError("Ferrum direct-bond admission refusal has an unknown contract pair")

	#============================================
	def _show_direct_bond_refusal(self, refusal: object) -> None:
		"""Publish a typed bond refusal without blocking the canvas event loop."""
		self.statusBar().showMessage(self.tr(
			"Draw Bond refused: {0}"
		).format(self._direct_bond_refusal_message(refusal)), 5000)
