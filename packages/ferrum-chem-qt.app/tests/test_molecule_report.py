"""Receipt authentication and fixed-width detail rendering in Ferrum Qt."""

import pytest
import PySide6.QtGui
import PySide6.QtWidgets

# local repo modules
import ferrum_qt.ferrum.atom_oxidation
import ferrum_qt.ferrum.engine
import ferrum_qt.ferrum.molecule_inspection
import ferrum_qt.ferrum.molecule_report


#============================================
def _durable_molecule_ids() -> tuple[str, str]:
	"""Observe two Rust-issued durable IDs from one minimal local document."""
	session = ferrum_qt.ferrum.engine.extension_module().DocumentSession.load(
		"<cdml xmlns='urn:ferrum:cdml'><molecule id='first'>"
		"<atom id='first-atom' name='C'><point x='0' y='0'/></atom>"
		"</molecule><molecule id='second'>"
		"<atom id='second-atom' name='O'><point x='10' y='0'/></atom>"
		"</molecule></cdml>",
	)
	molecules = session.observe(0).projection.molecules
	return tuple(molecule.document_object_id for molecule in molecules)


#============================================
def _intent(*molecule_ids: str) -> object:
	"""Build one frozen report intent with only durable molecule identities."""
	addresses = tuple(
		ferrum_qt.ferrum.molecule_inspection.FerrumNativeMoleculeInspectionAddress(molecule_id)
		for molecule_id in molecule_ids
	)
	return ferrum_qt.ferrum.molecule_report._MoleculeReportIntent(
		object(), 7, "digest", addresses, object(),
	)


#============================================
def _record(molecule_id: str, document_paint_order: int) -> dict:
	"""Build the smallest valid public record with Rust-owned report facts."""
	return {
		"molecule_id": molecule_id,
		"document_paint_order": document_paint_order,
		"authored_name": None,
		"atom_count": 1,
		"bond_count": 0,
		"authored_charge": None,
		"authored_elements": [{"symbol": "C", "atom_count": 1}],
		"composition": None,
		"identifiers": {
			"kind": "available",
			"canonical_smiles": "C",
			"standard_inchi": "InChI=1S/CH4/h1H4",
			"standard_inchi_key": "VNWKTOKETHGBQD-UHFFFAOYSA-N",
		},
		"neutral_bond_capacity": "within_capacity",
		"stereo_semantics": None,
		"stereo_depiction": None,
		"findings": [],
	}


#============================================
def _response(records: list[dict]) -> dict:
	"""Build one valid public Molecule Report response envelope."""
	return {
		"schema": "ferrum-operation-response-v1",
		"request_id": "qt-molecule-report",
		"outcome": {
			"kind": "document.molecule.report.v1",
			"report": {
				"schema": "ferrum-document-molecule-report-v1",
				"source_revision": 7,
				"source_digest_hex": "digest",
				"records": records,
				"aggregate": {
					"kind": "omitted",
					"reason": "fewer_than_two_selected",
					"recovery": "none",
				},
			},
		},
	}


#============================================
def _authenticated_report(intent: object, response: object) -> dict | None:
	"""Use the callback authentication seam without constructing a Qt window."""
	return ferrum_qt.ferrum.molecule_report.FerrumNativeMoleculeReportMixin._report_from_current_intent(
		object(), intent, response,
	)


#============================================
def test_report_and_oxidation_details_render_with_bundled_mono(
		qapp: PySide6.QtWidgets.QApplication) -> None:
	"""Both detail documents render with the verified fixed-width face."""
	parent = PySide6.QtWidgets.QWidget()
	molecule_id, _ = _durable_molecule_ids()
	receipt = _authenticated_report(_intent(molecule_id), _response([_record(molecule_id, 0)]))
	assert receipt is not None
	report = ferrum_qt.ferrum.molecule_report.FerrumNativeMoleculeReportDialog(
		receipt, object(), parent,
	)
	oxidation = ferrum_qt.ferrum.atom_oxidation.FerrumNativeAtomOxidationDialog(
		object(), "atom", 7, "digest", "Oxidation state: -2", "Current", parent,
	)

	extension = ferrum_qt.ferrum.engine.extension_module()
	bundled = PySide6.QtGui.QRawFont()
	bundled.loadFromData(
		extension.fixed_width_font().data, 12.0,
		PySide6.QtGui.QFont.HintingPreference.PreferNoHinting,
	)
	assert bundled.isValid()
	for dialog, name in ((report, "molecule-report-details"), (oxidation, "atom-oxidation-details")):
		details = dialog.findChild(PySide6.QtWidgets.QPlainTextEdit, name)
		font = details.document().defaultFont()
		font_info = PySide6.QtGui.QFontInfo(font)
		assert font_info.family() == "Atkinson Hyperlegible Mono"
		assert font_info.fixedPitch()
		resolved = PySide6.QtGui.QRawFont.fromFont(font)
		assert resolved.fontTable("head") == bundled.fontTable("head")
		metrics = PySide6.QtGui.QFontMetricsF(font)
		assert len({metrics.horizontalAdvance(sample) for sample in ("IIII", "WWWW", "0123")}) == 1


#============================================
def test_molecule_report_accepts_a_single_durable_molecule_id() -> None:
	"""A one-root callback accepts source facts not retained in the Qt address."""
	molecule_id, _unused_molecule_id = _durable_molecule_ids()
	report = _authenticated_report(
		_intent(molecule_id),
		_response([_record(molecule_id, 0)]),
	)
	assert report is not None
	assert report["records"][0]["molecule_id"] == molecule_id


#============================================
def test_molecule_report_matches_durable_ids_without_changing_rust_order() -> None:
	"""Response records authenticate by durable ID while preserving Rust report order."""
	first_molecule_id, second_molecule_id = _durable_molecule_ids()
	report = _authenticated_report(
		_intent(first_molecule_id, second_molecule_id),
		_response([
			_record(second_molecule_id, 0),
			_record(first_molecule_id, 1),
		]),
	)
	assert report is not None
	assert [record["molecule_id"] for record in report["records"]] == [
		second_molecule_id, first_molecule_id,
	]


#============================================
@pytest.mark.parametrize("identifiers", [
	{"kind": "available", "canonical_smiles": "C"},
	{"kind": "unavailable", "reason": "unrecognized"},
	{
		"kind": "available",
		"canonical_smiles": "C",
		"standard_inchi": "I",
		"standard_inchi_key": "K",
		"native_detail": "private",
	},
])
def test_molecule_report_rejects_noncanonical_identifier_receipts(identifiers: dict) -> None:
	"""A report callback admits only the closed Rust identifier outcome."""
	molecule_id, _unused_molecule_id = _durable_molecule_ids()
	record = _record(molecule_id, 0)
	record["identifiers"] = identifiers

	assert _authenticated_report(_intent(molecule_id), _response([record])) is None


#============================================
class _ReportWorker:
	"""Provide the delivery fence observed by the real report callback."""

	#============================================
	def __init__(self) -> None:
		self.delivery_cancelled = False


#============================================
class _ReportSnapshot:
	"""Provide the current revision and digest for one live tab."""

	#============================================
	def __init__(self, revision: int, digest: str) -> None:
		self.revision = revision
		self.digest = digest


#============================================
class _ReportTab:
	"""Provide the live tab fields used by the report delivery fence."""

	#============================================
	def __init__(self, snapshot: _ReportSnapshot) -> None:
		self.current_snapshot = snapshot
		self.requires_refresh = False


#============================================
class _ReportDeliveryController(ferrum_qt.ferrum.molecule_report.FerrumNativeMoleculeReportMixin):
	"""Record dialog delivery while retaining the production callback and authentication."""

	#============================================
	def __init__(self, tab: _ReportTab, worker: _ReportWorker, addresses: tuple[object, ...]) -> None:
		self._molecule_report_intent = ferrum_qt.ferrum.molecule_report._MoleculeReportIntent(
			tab, 7, "digest", addresses, worker,
		)
		self._native_tabs_by_page = {tab: tab}
		self.report_dialog_calls: list[tuple[dict, object]] = []

	#============================================
	def _show_molecule_report_dialog(self, report: dict, tab: object) -> None:
		"""Record the delivery without constructing a Qt dialog."""
		self.report_dialog_calls.append((report, tab))


#============================================
def test_closed_source_rejects_a_stale_worker_before_it_can_open_a_report() -> None:
	"""A valid queued receipt cannot reopen after its captured source tab leaves the window."""
	molecule_id, _unused_molecule_id = _durable_molecule_ids()
	intent = _intent(molecule_id)
	worker = _ReportWorker()
	tab = _ReportTab(_ReportSnapshot(7, "digest"))
	controller = _ReportDeliveryController(tab, worker, intent.addresses)
	response = _response([_record(molecule_id, 0)])

	controller._on_document_molecule_reported(worker, response)

	assert len(controller.report_dialog_calls) == 1
	assert controller.report_dialog_calls[0][1] is tab

	controller._native_tabs_by_page.pop(tab)
	controller._on_document_molecule_reported(worker, response)

	assert len(controller.report_dialog_calls) == 1
