"""Molecule Report modeless receipt dialog."""

# PIP3 modules
import PySide6.QtCore
import PySide6.QtGui
import PySide6.QtWidgets
from ferrum_qt.dialogs.accessibility import FerrumAccessibleDialog

# local repo modules
import ferrum_qt.ferrum.fixed_width_font
import ferrum_qt.ferrum.molecule_report_receipt_presentation


class FerrumNativeMoleculeReportDialog(FerrumAccessibleDialog):
	"""Modeless structured presentation of one immutable JSON report envelope."""

	rerun_requested = PySide6.QtCore.Signal(object)

	#============================================
	def __init__(self, report: dict, tab: object, parent: PySide6.QtWidgets.QWidget) -> None:
		"""Build the resizable report view entirely from public receipt fields."""
		super().__init__(parent)
		self._report = report
		self._tab = tab
		self._stale = False
		self._source_closed = False
		self.setWindowTitle(self.tr("Molecule Report"))
		self.setObjectName("molecule-report-dialog")
		self.setAccessibleName(self.tr("Molecule Report"))
		self.setAccessibleDescription(self.tr(
			"Read-only Ferrum Rust facts and supported diagnostics for selected molecules.",
		))
		self.setWindowFlag(PySide6.QtCore.Qt.WindowType.Tool, True)
		self.setModal(False)
		self.setMinimumSize(680, 480)
		self.resize(860, 560)
		layout = PySide6.QtWidgets.QVBoxLayout(self)
		self._heading = PySide6.QtWidgets.QLabel(self.tr(
			"Molecule Report - {0} selected molecules".format(len(report["records"])),
		), self)
		self._heading.setObjectName("molecule-report-heading")
		self._heading.setAccessibleName(self.tr("Molecule Report summary"))
		self._heading.setStyleSheet("font-weight: bold;")
		layout.addWidget(self._heading)
		self._stamp = PySide6.QtWidgets.QLabel(self.tr(
			"Current document revision {0}".format(report["source_revision"]),
		), self)
		self._stamp.setObjectName("molecule-report-snapshot")
		self._stamp.setAccessibleName(self.tr("Report snapshot"))
		layout.addWidget(self._stamp)
		self._warning = PySide6.QtWidgets.QLabel(self.tr(
			"This report is from an earlier document revision. Run again for current facts.",
		), self)
		self._warning.setObjectName("molecule-report-stale-warning")
		self._warning.setAccessibleName(self.tr("Stale report warning"))
		self._warning.setWordWrap(True)
		self._warning.hide()
		layout.addWidget(self._warning)
		splitter = PySide6.QtWidgets.QSplitter(PySide6.QtCore.Qt.Orientation.Horizontal, self)
		self._tree = PySide6.QtWidgets.QTreeView(splitter)
		self._tree.setObjectName("molecule-report-tree")
		self._tree.setAccessibleName(self.tr("Molecule report facts and findings"))
		self._tree.setAccessibleDescription(self.tr(
			"Ordered Rust-issued molecule facts and diagnostic findings.",
		))
		self._model = PySide6.QtGui.QStandardItemModel(self)
		self._model.setHorizontalHeaderLabels((self.tr("Report facts"),))
		self._tree.setModel(self._model)
		self._details = PySide6.QtWidgets.QPlainTextEdit(splitter)
		self._details.setObjectName("molecule-report-details")
		self._details.setReadOnly(True)
		self._details.setFont(ferrum_qt.ferrum.fixed_width_font.fixed_width_font())
		self._details.setAccessibleName(self.tr("Selected molecule report details"))
		self._details.setAccessibleDescription(self.tr(
			"Selectable report details. Ferrum evaluates only supported neutral bond capacity; "
			"this is not a general validity or oxidation-state check.",
		))
		splitter.setStretchFactor(0, 2)
		splitter.setStretchFactor(1, 3)
		layout.addWidget(splitter, 1)
		self._reveal = PySide6.QtWidgets.QPushButton(self.tr("Show on canvas"), self)
		self._reveal.setObjectName("molecule-report-show-canvas")
		self._reveal.setAccessibleName(self.tr("Show affected atom on canvas"))
		self._reveal.setAccessibleDescription(self.tr(
			"Unavailable: the current public molecule-report receipt has no atom address or bounds.",
		))
		self._reveal.setEnabled(False)
		self._copy = PySide6.QtWidgets.QPushButton(self.tr("Copy report"), self)
		self._copy.setObjectName("molecule-report-copy")
		self._copy.setAccessibleName(self.tr("Copy report"))
		self._rerun = PySide6.QtWidgets.QPushButton(self.tr("Run again"), self)
		self._rerun.setObjectName("molecule-report-run-again")
		self._rerun.setAccessibleName(self.tr("Run Molecule Report again"))
		self._close = PySide6.QtWidgets.QPushButton(self.tr("Close"), self)
		self._close.setObjectName("molecule-report-close")
		self._close.setAccessibleName(self.tr("Close Molecule Report"))
		buttons = PySide6.QtWidgets.QHBoxLayout()
		buttons.addWidget(self._reveal)
		buttons.addStretch(1)
		buttons.addWidget(self._copy)
		buttons.addWidget(self._rerun)
		buttons.addWidget(self._close)
		layout.addLayout(buttons)
		self._copy.clicked.connect(self._copy_report)
		self._rerun.clicked.connect(self._request_rerun)
		self._close.clicked.connect(self.close)
		self._tree.selectionModel().currentChanged.connect(self._show_current_details)
		self._populate(report)
		PySide6.QtWidgets.QWidget.setTabOrder(self._tree, self._details)
		PySide6.QtWidgets.QWidget.setTabOrder(self._details, self._reveal)
		PySide6.QtWidgets.QWidget.setTabOrder(self._reveal, self._copy)
		PySide6.QtWidgets.QWidget.setTabOrder(self._copy, self._rerun)
		PySide6.QtWidgets.QWidget.setTabOrder(self._rerun, self._close)

	#============================================
	def _populate(self, report: dict) -> None:
		"""Build the tree in preserved Rust direct-root order."""
		for record in report["records"]:
			name = record["authored_name"]
			label = "Molecule {0}".format(record["document_paint_order"] + 1) if name is None else name
			root = PySide6.QtGui.QStandardItem(self.tr("Molecule: {0}".format(label)))
			root.setData(
				ferrum_qt.ferrum.molecule_report_receipt_presentation.record_text(record),
				PySide6.QtCore.Qt.ItemDataRole.UserRole,
			)
			self._model.appendRow(root)
			facts = PySide6.QtGui.QStandardItem(self.tr("Facts"))
			facts.setData(
				ferrum_qt.ferrum.molecule_report_receipt_presentation.record_text(record),
				PySide6.QtCore.Qt.ItemDataRole.UserRole,
			)
			root.appendRow(facts)
			diagnostics = PySide6.QtGui.QStandardItem(self.tr("Diagnostics"))
			root.appendRow(diagnostics)
			# Validated findings retain the canonical Rust report order.
			for finding_summary in record["findings"]:
				finding_text = ferrum_qt.ferrum.molecule_report_receipt_presentation.finding_text(
					finding_summary,
				)
				finding = PySide6.QtGui.QStandardItem(finding_text)
				finding.setData(finding_text, PySide6.QtCore.Qt.ItemDataRole.UserRole)
				diagnostics.appendRow(finding)
			if diagnostics.rowCount() == 0:
				clear = PySide6.QtGui.QStandardItem(self.tr("OK - no supported diagnostics"))
				clear.setData(clear.text(), PySide6.QtCore.Qt.ItemDataRole.UserRole)
				diagnostics.appendRow(clear)
			self._tree.expand(root.index())
		aggregate = PySide6.QtGui.QStandardItem(self.tr("Aggregate composition"))
		aggregate.setData(
			ferrum_qt.ferrum.molecule_report_receipt_presentation.aggregate_text(report["aggregate"]),
			PySide6.QtCore.Qt.ItemDataRole.UserRole,
		)
		self._model.appendRow(aggregate)
		if self._model.rowCount() > 0:
			first = self._model.index(0, 0)
			self._tree.setCurrentIndex(first)
			self._show_current_details(first)

	#============================================
	def _show_current_details(self, index: PySide6.QtCore.QModelIndex, *unused: object) -> None:
		"""Show only the selected row's receipt-provided complete display text."""
		del unused
		text = index.data(PySide6.QtCore.Qt.ItemDataRole.UserRole)
		if type(text) is str:
			self._details.setPlainText(text)

	#============================================
	def _copy_report(self) -> None:
		"""Copy explicitly rendered report text without changing document state."""
		lines = []
		for row in range(self._model.rowCount()):
			root = self._model.item(row)
			lines.append(root.text())
			lines.append(root.data(PySide6.QtCore.Qt.ItemDataRole.UserRole))
			for child in range(root.rowCount()):
				item = root.child(child)
				if item.text() == "Diagnostics":
					for finding_index in range(item.rowCount()):
						lines.append("Diagnostic: {0}".format(item.child(finding_index).text()))
		clipboard = PySide6.QtWidgets.QApplication.clipboard()
		clipboard.setText("\n".join(lines))

	#============================================
	def mark_stale(self) -> None:
		"""Retain history as display while preventing current-snapshot interpretation."""
		if self._stale:
			return
		self._stale = True
		self._warning.show()
		self._reveal.setEnabled(False)

	#============================================
	def set_rerun_availability(self, available: bool, explanation: str) -> None:
		"""Expose whether the captured source remains the active live rerun target."""
		self._rerun.setEnabled(available and not self._source_closed)
		self._rerun.setToolTip(explanation)
		self._rerun.setAccessibleDescription(explanation)

	#============================================
	def close_for_closed_source(self) -> None:
		"""Close a receipt before its captured source tab is disposed."""
		if self._source_closed:
			return
		self._source_closed = True
		self.set_rerun_availability(False, self.tr(
			"Unavailable: this report's source document was closed.",
		))
		self.close()

	#============================================
	def _request_rerun(self) -> None:
		"""Emit only this dialog as the explicit source-bound recapture request."""
		if not self._source_closed:
			self.rerun_requested.emit(self)

	#============================================
	@property
	def rerun_button(self) -> PySide6.QtWidgets.QPushButton:
		"""Expose the explicit recapture action to its owning report controller."""
		return self._rerun
