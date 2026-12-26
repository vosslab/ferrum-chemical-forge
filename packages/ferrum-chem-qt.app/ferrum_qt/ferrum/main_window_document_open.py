"""Ferrum main-window Local Open entry points and installation presentation."""

# PIP3 modules
import PySide6.QtCore

# local repo modules
import ferrum_qt.ferrum.document_installation
import ferrum_qt.ferrum.document_tab
import ferrum_qt.ferrum.document_tab_errors as native_document_tab_errors


#============================================
class FerrumNativeMainWindowDocumentOpenMixin:
	"""Own Local Open delegation and visible installation receipts."""

	#============================================
	def _publish_document_installation_v1(self, tab: object,
			installation_kind: str, source_revision: int, source_digest_hex: str,
			expected_revision: int, expected_digest_hex: str,
			installed_record_count: int) -> bool:
		"""Publish one receipt after its exact Rust target reaches the live scene."""
		if PySide6.QtCore.QThread.currentThread() != self.thread():
			return False
		if (
			tab is None
			or self._native_tabs_by_page.get(tab) is not tab
			or tab.is_disposed
		):
			return False
		try:
			snapshot = tab.current_snapshot
		except native_document_tab_errors.FerrumNativeDocumentTabError:
			return False
		if (
			snapshot.revision != expected_revision
			or snapshot.digest != expected_digest_hex
		):
			return False
		summary = (
			ferrum_qt.ferrum.document_installation.
			accessible_summary_for_installation_kind(
				installation_kind, installed_record_count,
			)
		)
		receipt = ferrum_qt.ferrum.document_installation.FerrumDocumentInstallationV1(
			ferrum_qt.ferrum.document_installation.SCHEMA,
			installation_kind,
			source_revision,
			source_digest_hex,
			snapshot.revision,
			snapshot.digest,
			installed_record_count,
			summary,
		)
		self.document_installation_completed.emit(receipt)
		return True

	#============================================
	def open_file_path(self, file_path: str, replace_current: bool = False, *,
			interactive: bool = False, force_new_tab: bool = False,
			recent_request: bool = False) -> bool:
		"""Delegate local document admission to its explicit controller."""
		return self._local_document_open_controller.open_file_path(
			file_path, replace_current, interactive=interactive,
			force_new_tab=force_new_tab, recent_request=recent_request,
		)

	#============================================
	def open_in_current_tab_path(self, file_path: str) -> bool:
		"""Delegate deliberate current-tab replacement to the Open controller."""
		return self._local_document_open_controller.open_in_current_tab_path(file_path)

	#============================================
	def open_recent_native_document_path(self, file_path: str) -> bool:
		"""Delegate a recent-file selection to the Open controller."""
		return self._local_document_open_controller.open_recent_native_document_path(file_path)

	#============================================
	def has_pending_local_document_open(self) -> bool:
		"""Return whether the Open controller still owns admission work."""
		return self._local_document_open_controller.has_pending_local_document_open()

	#============================================
	def _refresh_local_document_open_action(self) -> None:
		"""Refresh controller-owned File/Open actions from the window lifecycle."""
		self._local_document_open_controller._refresh_local_document_open_action()

	#============================================
	def _cancel_local_document_open_for_close(self) -> bool:
		"""Request cancellation before a window close can proceed."""
		return self._local_document_open_controller.request_close_cancellation(None)

	#============================================
	def _cancel_explicit_replacement_for_target_close(self, tab: object) -> bool:
		"""Request cancellation when the exact Open source tab is closing."""
		if type(tab) is not ferrum_qt.ferrum.document_tab.FerrumNativeDocumentTab:
			return False
		return self._local_document_open_controller.request_close_cancellation(tab)
