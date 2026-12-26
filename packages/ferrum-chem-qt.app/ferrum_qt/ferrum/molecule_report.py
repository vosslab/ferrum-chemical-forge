"""Public-protocol Molecule Report client for one frozen Ferrum snapshot."""

# Standard Library
import dataclasses
import json

# PIP3 modules
import PySide6.QtCore
import PySide6.QtGui
import PySide6.QtWidgets
from ferrum_qt.ferrum.background_job import FerrumDetachedJobThread

# local repo modules
import ferrum_qt.ferrum.engine as engine
import ferrum_qt.ferrum.molecule_inspection
import ferrum_qt.ferrum.molecule_report_contract
import ferrum_qt.ferrum.molecule_report_dialog


#============================================
@dataclasses.dataclass(frozen=True, slots=True)
class _MoleculeReportIntent:
	"""One immutable public request and its Qt delivery fence."""

	tab: object
	revision: int
	digest: str
	addresses: tuple[object, ...]
	worker: object


FerrumNativeMoleculeReportFailure = (
	ferrum_qt.ferrum.molecule_report_contract.FerrumNativeMoleculeReportFailure
)
decode_molecule_report_refusal = (
	ferrum_qt.ferrum.molecule_report_contract.decode_molecule_report_refusal
)


#============================================
def _report_request(snapshot: object, addresses: tuple[object, ...]) -> str:
	"""Build the closed JSON request without inspecting CDML or chemistry facts."""
	request = {
		"schema": "ferrum-operation-request-v1",
		"request_id": "qt-molecule-report",
		"operation": {
			"kind": "document.molecule.report.v1",
			"snapshot": {
				"cdml": snapshot.cdml,
				"revision": snapshot.revision,
				"digest_hex": snapshot.digest,
			},
			"molecule_ids": [address.molecule_id for address in addresses],
		},
	}
	request_json = json.dumps(request, separators=(",", ":"), ensure_ascii=True)
	return request_json


#============================================
def _execute_report_request(execute_operation: object, request_json: str) -> dict:
	"""Run exactly the public JSON operation and decode its response envelope."""
	if not callable(execute_operation):
		raise TypeError("Ferrum molecule report requires a public operation callable")
	response_json = execute_operation(request_json)
	response = json.loads(response_json)
	if type(response) is not dict:
		raise TypeError("Ferrum molecule report returned a non-object protocol envelope")
	return response


#============================================
class FerrumNativeMoleculeReportWorker(FerrumDetachedJobThread):
	"""Run one public JSON request outside the Qt event thread."""

	reported = PySide6.QtCore.Signal(object)

	#============================================
	def __init__(self, execute_operation: object, request_json: str) -> None:
		"""Retain a public callable and immutable protocol text, never a live session."""
		if type(request_json) is not str:
			raise TypeError("Ferrum molecule report requires a JSON request string")
		super().__init__(
			lambda: _execute_report_request(execute_operation, request_json),
			lambda error: FerrumNativeMoleculeReportFailure(str(error)),
		)

	#============================================
	def _emit_success(self, result: object) -> None:
		"""Publish the JSON envelope through the feature-specific signal."""
		self.reported.emit(result)


#============================================
class _MoleculeReportDeliveryRelay(PySide6.QtCore.QObject):
	"""Return exact worker identity with every queued terminal event."""

	#============================================
	def __init__(self, owner: object) -> None:
		"""Keep the owning window alive through its queued worker callbacks."""
		super().__init__(owner)
		self._owner = owner

	#============================================
	@PySide6.QtCore.Slot(object)
	def on_reported(self, result: object) -> None:
		"""Forward a public JSON envelope to the owning window."""
		self._owner._on_document_molecule_reported(self.sender(), result)

	#============================================
	@PySide6.QtCore.Slot(object)
	def on_failed(self, failure: object) -> None:
		"""Forward one terminal public-protocol failure."""
		self._owner._on_document_molecule_report_failed(self.sender(), failure)

	#============================================
	@PySide6.QtCore.Slot()
	def on_finished(self) -> None:
		"""Release only the stopped worker that owns this signal."""
		self._owner._on_document_molecule_report_finished(self.sender())


FerrumNativeMoleculeReportDialog = (
	ferrum_qt.ferrum.molecule_report_dialog.FerrumNativeMoleculeReportDialog
)


#============================================
class FerrumNativeMoleculeReportMixin:
	"""Own one cancellable public report operation and modeless receipt dialog."""

	#============================================
	def _initialize_molecule_inspection(self) -> None:
		"""Retain existing window initialization seam under its replacement controller."""
		self._molecule_report_intent: _MoleculeReportIntent | None = None
		self._molecule_report_dialog: FerrumNativeMoleculeReportDialog | None = None
		self._molecule_report_relay = _MoleculeReportDeliveryRelay(self)

	#============================================
	def _build_molecule_inspection_actions(self) -> None:
		"""Create and register task-oriented molecule inspection actions."""
		self._molecule_report_action = PySide6.QtGui.QAction(self.tr("Molecule Report..."), self)
		self._molecule_report_action.setObjectName("molecule-report-action")
		self._molecule_report_action.setStatusTip(self.tr(
			"Show Ferrum Rust facts and supported diagnostics for the selected molecules. "
			"Does not change the document.",
		))
		self._molecule_report_action.setToolTip(self.tr(
			"Select an atom or bond belonging to a complete molecule.",
		))
		self._molecule_report_action.setWhatsThis(self.tr(
			"Select an atom or bond belonging to a complete molecule.",
		))
		self._molecule_report_action.triggered.connect(self._start_molecule_report)
		self._cancel_molecule_report_action = PySide6.QtGui.QAction(
			self.tr("Cancel Molecule Report"), self,
		)
		self._cancel_molecule_report_action.setObjectName("cancel-molecule-report-action")
		self._cancel_molecule_report_action.triggered.connect(self._cancel_molecule_report)
		self._action_registry.register_existing(
			"chemistry.report.molecule", self._molecule_report_action,
			shortcut_exemption_reason="Available by its labelled Chemistry menu client.",
		)
		self._cancel_molecule_report_action.setStatusTip(self._cancel_molecule_report_action.text())
		self._action_registry.register_existing(
			"chemistry.report.cancel", self._cancel_molecule_report_action,
			lifecycle="stateful-cancel",
			shortcut_exemption_reason="Available by its labelled Chemistry menu client.",
		)

	#============================================
	def _molecule_inspection_busy(self) -> bool:
		"""Provide the existing window-wide busy seam for the replacement report."""
		return self._molecule_report_intent is not None

	#============================================
	def _selected_molecule_information_addresses(self) -> tuple[object, ...] | None:
		"""Reuse only the complete selected direct-root address resolver."""
		tab = self._active_native_tab()
		addresses = None if tab is None else (
			ferrum_qt.ferrum.molecule_inspection.selected_durable_molecule_addresses(tab)
		)
		return addresses

	#============================================
	def _start_molecule_report(self) -> bool:
		"""Start one report from the ordinary active-document action route."""
		tab = self._active_native_tab()
		return self._start_molecule_report_for_tab(tab)

	#============================================
	def _start_molecule_report_for_tab(self, tab: object | None) -> bool:
		"""Freeze one source-bound public request without reading XML or mutating state."""
		if (
			self._molecule_inspection_busy()
			or self._molecule_import_busy()
			or self._molecule_export_busy()
			or self._coordinate_generation_intent is not None
		):
			return False
		if tab is None or self._native_tabs_by_page.get(tab) is not tab or tab.is_disposed:
			return False
		addresses = ferrum_qt.ferrum.molecule_inspection.selected_durable_molecule_addresses(tab)
		if addresses is None:
			return False
		try:
			snapshot = tab.current_snapshot
			request_json = _report_request(snapshot, addresses)
			execute_operation = engine.extension_module().execute_operation_v1
			worker = FerrumNativeMoleculeReportWorker(execute_operation, request_json)
		except Exception as exc:
			self._show_edit_refusal(self._unavailable_edit_refusal(str(exc)))
			return False
		self._molecule_report_intent = _MoleculeReportIntent(
			tab, snapshot.revision, snapshot.digest, addresses, worker,
		)
		connection = PySide6.QtCore.Qt.ConnectionType.QueuedConnection
		worker.reported.connect(self._molecule_report_relay.on_reported, connection)
		worker.failed.connect(self._molecule_report_relay.on_failed, connection)
		worker.finished.connect(self._molecule_report_relay.on_finished, connection)
		self.statusBar().showMessage(self.tr("Preparing Molecule Report with Ferrum Rust..."), 0)
		self._refresh_actions()
		worker.start()
		return True

	#============================================
	def _current_molecule_report_intent(self, worker: object) -> _MoleculeReportIntent | None:
		"""Return only the exact live worker whose captured source remains current."""
		intent = self._molecule_report_intent
		if intent is None or worker is not intent.worker or worker.delivery_cancelled:
			return None
		if intent.tab not in self._native_tabs_by_page or intent.tab.requires_refresh:
			return None
		snapshot = intent.tab.current_snapshot
		if snapshot.revision != intent.revision or snapshot.digest != intent.digest:
			return None
		return intent

	#============================================
	def _report_from_current_intent(self, intent: _MoleculeReportIntent, response: object) -> dict | None:
		"""Authenticate the public envelope to every captured direct-root address."""
		return ferrum_qt.ferrum.molecule_report_contract.report_from_intent(intent, response)

	#============================================
	def _on_document_molecule_reported(self, worker: object, response: object) -> None:
		"""Open a modeless dialog only for a current authenticated report receipt."""
		intent = self._current_molecule_report_intent(worker)
		if intent is None:
			return
		refusal = decode_molecule_report_refusal(response)
		if refusal is not None:
			self._show_edit_refusal(self._unavailable_edit_refusal(refusal.message))
			return
		report = self._report_from_current_intent(intent, response)
		if report is None:
			self._show_edit_refusal(self._unavailable_edit_refusal(
				"Ferrum returned an invalid Molecule Report receipt. Run it again from the current document.",
			))
			return
		self._show_molecule_report_dialog(report, intent.tab)

	#============================================
	def _show_molecule_report_dialog(self, report: dict, tab: object) -> None:
		"""Replace the previous report with one parent-owned snapshot dialog."""
		if self._molecule_report_dialog is not None:
			self._molecule_report_dialog.close()
		dialog = FerrumNativeMoleculeReportDialog(report, tab, self)
		dialog.rerun_requested.connect(self._rerun_molecule_report_from_dialog)
		dialog.finished.connect(self._on_molecule_report_dialog_finished)
		self._molecule_report_dialog = dialog
		dialog.show()
		dialog._tree.setFocus()

	#============================================
	def _rerun_molecule_report_from_dialog(self, dialog: object) -> bool:
		"""Recapture only the report dialog's active live source, never another tab."""
		if dialog is not self._molecule_report_dialog:
			return False
		tab = dialog._tab
		if not self._molecule_report_dialog_source_is_active(dialog):
			dialog.set_rerun_availability(False, self.tr(
				"Select this report's source document before running it again.",
			))
			return False
		return self._start_molecule_report_for_tab(tab)

	#============================================
	def _on_molecule_report_dialog_finished(self, *unused: object) -> None:
		"""Release only the report dialog after its ordinary close lifecycle."""
		del unused
		dialog = self.sender()
		if dialog is self._molecule_report_dialog:
			self._molecule_report_dialog = None

	#============================================
	def _on_document_molecule_report_failed(self, worker: object, failure: object) -> None:
		"""Show a terminal protocol failure without fabricating a report fallback."""
		if self._current_molecule_report_intent(worker) is not None:
			self._show_edit_refusal(self._unavailable_edit_refusal(failure.message))

	#============================================
	def _on_document_molecule_report_finished(self, worker: object) -> None:
		"""Release a disposed report worker and restore ordinary action reachability."""
		intent = self._molecule_report_intent
		if intent is None or worker is not intent.worker:
			return
		self._molecule_report_intent = None
		worker.deleteLater()
		self._refresh_actions()

	#============================================
	def _cancel_molecule_report(self) -> None:
		"""Suppress late delivery while a detached Rust call stops normally."""
		intent = self._molecule_report_intent
		if intent is None or intent.worker.delivery_cancelled:
			return
		intent.worker.cancel_delivery()
		self.statusBar().showMessage(self.tr("Cancelling Molecule Report delivery..."), 0)
		self._refresh_actions()

	#============================================
	def _refresh_molecule_inspection_actions(
			self, active: bool, pending: bool, busy_elsewhere: bool) -> None:
		"""Expose report prerequisites and mark an open dialog stale when required."""
		addresses = self._selected_molecule_information_addresses()
		self._molecule_report_action.setEnabled(
			active and not pending and not busy_elsewhere and not self._molecule_inspection_busy()
			and addresses is not None,
		)
		self._cancel_molecule_report_action.setEnabled(
			self._molecule_report_intent is not None
			and not self._molecule_report_intent.worker.delivery_cancelled,
		)
		dialog = self._molecule_report_dialog
		if dialog is not None:
			if dialog._tab not in self._native_tabs_by_page:
				dialog.close_for_closed_source()
				return
			snapshot = dialog._tab.current_snapshot
			if (
				snapshot.revision != dialog._report["source_revision"]
				or snapshot.digest != dialog._report["source_digest_hex"]
			):
				dialog.mark_stale()
			if self._molecule_report_dialog_source_is_active(dialog):
				addresses = ferrum_qt.ferrum.molecule_inspection.selected_durable_molecule_addresses(
					dialog._tab,
				)
				if addresses is not None:
					dialog.set_rerun_availability(True, self.tr(
						"Run Molecule Report again for this document's current selection.",
					))
				else:
					dialog.set_rerun_availability(False, self.tr(
						"Select a complete molecule in this document before running again.",
					))
			else:
				dialog.set_rerun_availability(False, self.tr(
					"Select this report's source document before running it again.",
				))

	#============================================
	def _molecule_report_dialog_source_is_active(
			self, dialog: FerrumNativeMoleculeReportDialog) -> bool:
		"""Return whether a report dialog retains its exact active, non-disposed source."""
		tab = dialog._tab
		return (
			self._native_tabs_by_page.get(tab) is tab
			and not tab.is_disposed
			and self._active_native_tab() is tab
		)

	#============================================
	def _close_molecule_report_dialog_for_tab(self, tab: object) -> None:
		"""Remove a modeless report before its source tab loses its live identity."""
		dialog = self._molecule_report_dialog
		if dialog is not None and dialog._tab is tab:
			dialog.close_for_closed_source()

	#============================================
	def _molecule_inspection_blocks_tab_close(self, tab: object) -> bool:
		"""Withdraw delivery before a detached report source tab is disposed."""
		intent = self._molecule_report_intent
		if intent is None or intent.tab is not tab:
			return False
		intent.worker.cancel_delivery()
		return False

	#============================================
	def _cancel_molecule_inspection_for_close(self) -> bool:
		"""Cancel delivery before a later user-authorized close attempt."""
		if self._molecule_report_intent is None:
			return False
		self._cancel_molecule_report()
		self._show_edit_refusal(self._unavailable_edit_refusal(
			"Ferrum cancelled delivery; close again after the current operation finishes.",
		))
		return True
