"""Completed Ferrum GUI documentation scenes and their postconditions."""

# Standard Library
import collections.abc
import pathlib

# PIP3 modules
import PySide6.QtCore
import PySide6.QtGui
import PySide6.QtTest
import PySide6.QtWidgets

# local repo modules
import ferrum_qt.ferrum.engine as engine
import ferrum_qt.themes.theme_manager

from ferrum_qt.documentation_capture_models import (
	CATALOG_QUERY as _CATALOG_QUERY, CARBON_CDML as _CARBON_CDML, CDXML as _CDXML,
	EMPTY_CDML as _EMPTY_CDML, PAIR_CDML as _PAIR_CDML,
	PAIR_CARBON_X, PAIR_OXYGEN_X,
)
from ferrum_qt.documentation_capture_surfaces import CaptureError
import ferrum_qt.gui_capture_support as gui_capture_support


#============================================
def _workspace_scene(application: PySide6.QtWidgets.QApplication,
		theme_manager: ferrum_qt.themes.theme_manager.ThemeManager,
		workspace: pathlib.Path,
		sucrose_source: collections.abc.Callable[[], str],
		) -> PySide6.QtWidgets.QMainWindow:
	"""Show an editable stereochemical sucrose drawing in the Ferrum workspace."""
	window = gui_capture_support._window(
		application, theme_manager, workspace, sucrose_source(),
	)
	if gui_capture_support._atom_count(gui_capture_support._active_tab(window)) != 23:
		raise CaptureError("workspace scene did not render the complete sucrose drawing")
	return window


#============================================
def _pentapeptide_scene(application: PySide6.QtWidgets.QApplication,
		theme_manager: ferrum_qt.themes.theme_manager.ThemeManager,
		workspace: pathlib.Path) -> PySide6.QtWidgets.QMainWindow:
	"""Import Ala-Asn-Lys-Leu-Glu through Ferrum's native peptide worker."""
	window = gui_capture_support._window(application, theme_manager, workspace, _EMPTY_CDML)
	tab = gui_capture_support._active_tab(window)
	canvas = gui_capture_support._canvas(tab)
	canvas.fit_display_bounds(canvas.scene().sceneRect())
	application.processEvents()
	before_atoms = gui_capture_support._atom_count(tab)
	loop = PySide6.QtCore.QEventLoop()
	timeout = PySide6.QtCore.QTimer()
	timeout.setSingleShot(True)
	receipts: list[object] = []

	def finish(receipt: object | None = None) -> None:
		"""Retain the semantic installation receipt and end the bounded wait."""
		if receipt is not None:
			receipts.append(receipt)
		loop.quit()

	window.document_installation_completed.connect(finish)
	timeout.timeout.connect(finish)
	timeout.start(10000)
	if window.start_supported_peptide_import("ANKLE") is not True:
		timeout.stop()
		window.document_installation_completed.disconnect(finish)
		raise CaptureError("Ferrum did not start the supported pentapeptide import")
	loop.exec()
	timeout.stop()
	window.document_installation_completed.disconnect(finish)
	if (
		len(receipts) != 1
		or getattr(receipts[0], "installation_kind", None) != "peptide_sequence_import"
		or gui_capture_support._atom_count(tab) <= before_atoms
		or len(tab.current_document_observation().projection.molecules) != 1
		):
		raise CaptureError(
			f"Ferrum did not install the complete ANKLE pentapeptide: "
			f"receipts={len(receipts)} atoms={gui_capture_support._atom_count(tab)} "
			f"molecules={len(tab.current_document_observation().projection.molecules)}"
		)
	interaction = tab.observe_direct_root_interaction()
	selection = tab.select_direct_roots(
		interaction, None, engine.RenderInteractionQueryV1.root(
			interaction.roots[0].document_object_id,
		),
	)
	move = tab.translate_direct_root_selection_from_origin(
		selection, -1670.0, -1080.0, engine.RenderInteractionSnapV1.free(),
	)
	application.processEvents()
	if move.changed is not True:
		raise CaptureError("Ferrum did not move the imported pentapeptide onto the visible page")
	PySide6.QtTest.QTest.qWait(100)
	return window


#============================================
def _cdxml_open_scene(application: PySide6.QtWidgets.QApplication,
		theme_manager: ferrum_qt.themes.theme_manager.ThemeManager,
		workspace: pathlib.Path) -> PySide6.QtWidgets.QMainWindow:
	"""Open bounded CDXML through Ferrum's Rust-owned local ingress route."""
	window = gui_capture_support._window(application, theme_manager, workspace, _CDXML, "cdxml")
	tab = gui_capture_support._active_tab(window)
	molecules = tab.current_document_observation().projection.molecules
	origin_token = getattr(tab, "local_document_origin_token", None)
	source_description = tab.local_document_source_description
	if (
			getattr(tab, "file_path", None) is not None
			or origin_token is None
			or source_description is None
			or "imported ChemDraw XML document" not in source_description
			or len(molecules) != 1
			or tuple(atom.element for atom in molecules[0].atoms) != ("C", "O", "N", "F")
			or tuple(bond.source_type for bond in molecules[0].bonds) != ("s1", "b1", "d1")
			):
		raise CaptureError("styled CDXML did not become an editable CDXML-origin document")
	return window


#============================================
def _atom_authoring_scene(application: PySide6.QtWidgets.QApplication,
		theme_manager: ferrum_qt.themes.theme_manager.ThemeManager,
		workspace: pathlib.Path,
		sucrose_source: collections.abc.Callable[[], str],
		) -> PySide6.QtWidgets.QMainWindow:
	"""Create an atom beside sucrose through the command and visible canvas."""
	window = gui_capture_support._window(
		application, theme_manager, workspace, sucrose_source(),
	)
	tab = gui_capture_support._active_tab(window)
	before = gui_capture_support._document_revision(tab)
	before_atoms = gui_capture_support._atom_count(tab)
	gui_capture_support._activate_command(window, application, "Add Atom at Point")
	bounds = tab.document_content_bounds()
	canvas = gui_capture_support._canvas(tab)
	point = gui_capture_support._scene_point(tab, bounds.right() + 80.0, bounds.center().y())
	gui_capture_support._click(canvas, point)
	application.processEvents()
	if gui_capture_support._document_revision(tab) <= before or gui_capture_support._atom_count(tab) != before_atoms + 1:
		raise CaptureError("Add Atom at Point did not create a durable atom")
	return window


#============================================
def _direct_bond_scene(application: PySide6.QtWidgets.QApplication,
		theme_manager: ferrum_qt.themes.theme_manager.ThemeManager,
		workspace: pathlib.Path) -> PySide6.QtWidgets.QMainWindow:
	"""Draw one ordinary bond between two authored atoms."""
	without_carbonyl = _PAIR_CDML.replace(
		"  <bond id='carbonyl' start='carbon' end='oxygen' type='n2'/>\n", "",
	)
	window = gui_capture_support._window(application, theme_manager, workspace, without_carbonyl)
	tab = gui_capture_support._active_tab(window)
	before = gui_capture_support._document_revision(tab)
	gui_capture_support._activate_command(window, application, "Draw Bond")
	canvas = gui_capture_support._canvas(tab)
	start = gui_capture_support._scene_point(tab, PAIR_CARBON_X, 360.0)
	end = gui_capture_support._scene_point(tab, PAIR_OXYGEN_X, 360.0)
	gui_capture_support._drag(canvas, start, end)
	application.processEvents()
	if gui_capture_support._document_revision(tab) <= before or "<bond" not in tab.current_snapshot.cdml:
		raise CaptureError("Draw Bond did not create a durable Rust bond")
	return window


#============================================
def _inserted_cyclohexane_scene(application: PySide6.QtWidgets.QApplication,
		theme_manager: ferrum_qt.themes.theme_manager.ThemeManager,
		workspace: pathlib.Path) -> PySide6.QtWidgets.QMainWindow:
	"""Insert a detached cyclohexane ring at a visible empty location."""
	window = gui_capture_support._window(application, theme_manager, workspace)
	tab = gui_capture_support._active_tab(window)
	before = gui_capture_support._atom_count(tab)
	gui_capture_support._activate_command(window, application, "Insert Cyclohexane Ring")
	gui_capture_support._click(gui_capture_support._canvas(tab), gui_capture_support._scene_point(tab, 450.0, 360.0))
	application.processEvents()
	if gui_capture_support._atom_count(tab) != before + 6:
		raise CaptureError("Insert Cyclohexane Ring did not create six visible atoms")
	return window


#============================================
def _attached_cyclohexane_scene(application: PySide6.QtWidgets.QApplication,
		theme_manager: ferrum_qt.themes.theme_manager.ThemeManager,
		workspace: pathlib.Path) -> PySide6.QtWidgets.QMainWindow:
	"""Attach a fully renderable cyclohexane ring away from the neighboring oxygen."""
	window = gui_capture_support._window(
		application, theme_manager, workspace,
		_PAIR_CDML.replace("type='n2'", "type='n1'"),
	)
	tab = gui_capture_support._active_tab(window)
	before = gui_capture_support._atom_count(tab)
	before_revision = gui_capture_support._document_revision(tab)
	before_molecule = tab.current_document_observation().projection.molecules[0]
	host_carbon_id = next(
		atom.document_object_id for atom in before_molecule.atoms if atom.element == "C"
	)
	host_oxygen_id = next(
		atom.document_object_id for atom in before_molecule.atoms if atom.element == "O"
	)
	gui_capture_support._activate_command(window, application, "Attach Cyclohexane Ring")
	anchor = gui_capture_support._scene_point(tab, PAIR_CARBON_X, 360.0)
	refusals: list[str] = []

	def reject_unexpected_refusal() -> None:
		"""Retire an unexpected modal so the capture fails with its visible reason."""
		modal = application.activeModalWidget()
		if isinstance(modal, PySide6.QtWidgets.QMessageBox) and modal.isVisible():
			refusals.append(" ".join(filter(None, (modal.text(), modal.informativeText()))))
			modal.reject()

	PySide6.QtCore.QTimer.singleShot(100, reject_unexpected_refusal)
	# The initial C--O fragment leaves its left side open.  A leftward release is an
	# ordinary valid user choice and gives the attached ring enough space to retain
	# every authored bond, including the original exterior C--O bond.
	gui_capture_support._drag(gui_capture_support._canvas(tab), anchor, anchor - PySide6.QtCore.QPoint(80, 0))
	application.processEvents()
	if refusals:
		raise CaptureError(f"Attach Cyclohexane Ring was refused: {refusals[0]}")
	observation = tab.current_document_observation()
	projection = observation.projection
	render_observation = tab._render_observation
	render_projection = tab._controller.projection
	if render_projection is None:
		raise CaptureError("Attach Cyclohexane Ring did not retain its installed render projection")
	molecule = projection.molecules[0]
	bond_ids = {bond.document_object_id for bond in molecule.bonds}
	bond_graphics = tuple(
		item for item, target in render_projection.item_targets.items()
		if target.document_object_id in bond_ids
	)
	exterior_bond = next(
		bond for bond in molecule.bonds
		if {bond.start.document_object_id, bond.end.document_object_id}
		== {host_carbon_id, host_oxygen_id}
	)
	if exterior_bond.document_object_id not in {
		target.document_object_id for target in render_projection.item_targets.values()
	}:
		raise CaptureError("Attach Cyclohexane Ring dropped the authored exterior C--O bond")
	if (
			gui_capture_support._document_revision(tab) <= before_revision
			or gui_capture_support._atom_count(tab) != before + 5
			or len(projection.molecules) != 1
			or len(molecule.bonds) != 7
			or len(bond_graphics) != 7
			or render_projection.issues
			or any(plan.plan.issues or plan.member_issues for plan in render_observation.molecule_plans)
			or not any(atom.element == "O" for atom in molecule.atoms)
			):
		raise CaptureError("Attach Cyclohexane Ring did not retain a complete rendered molecule")
	return window


#============================================
def _accept_item_dialog(application: PySide6.QtWidgets.QApplication, value: str) -> None:
	"""Choose one visible public Qt list-dialog value during an interaction action."""
	for widget in application.topLevelWidgets():
		if isinstance(widget, PySide6.QtWidgets.QInputDialog) and widget.isVisible():
			widget.setTextValue(value)
			widget.accept()
			return
	raise CaptureError("Ferrum did not show its expected item-choice dialog")


#============================================
def _template_catalog_scene(application: PySide6.QtWidgets.QApplication,
		theme_manager: ferrum_qt.themes.theme_manager.ThemeManager,
		workspace: pathlib.Path) -> PySide6.QtWidgets.QMainWindow:
	"""Show one Rust-owned catalog selection before any template placement."""
	window = gui_capture_support._window(application, theme_manager, workspace, _EMPTY_CDML)
	return window


#============================================
def _selected_atom_edit_scene(application: PySide6.QtWidgets.QApplication,
		theme_manager: ferrum_qt.themes.theme_manager.ThemeManager,
		workspace: pathlib.Path) -> PySide6.QtWidgets.QMainWindow:
	"""Select a carbon and complete the visible Change Element workflow."""
	window = gui_capture_support._window(application, theme_manager, workspace, _CARBON_CDML)
	tab = gui_capture_support._active_tab(window)
	gui_capture_support._activate_command(window, application, "Select Structure")
	point = gui_capture_support._scene_point(tab, 300.0, 360.0)
	gui_capture_support._click(gui_capture_support._canvas(tab), point)
	application.processEvents()
	if not gui_capture_support._find_action(window, "Change Element").isEnabled():
		raise CaptureError(f"Select Structure did not enable the selected-atom command: {point}")
	PySide6.QtCore.QTimer.singleShot(0, lambda: _accept_item_dialog(application, "N"))
	gui_capture_support._activate_command(window, application, "Change Element")
	application.processEvents()
	selected = tab.selected_atom_projection()
	if selected.element != "N":
		raise CaptureError("Change Element did not complete the selected-atom edit")
	return window


#============================================
def _dspc_scene(application: PySide6.QtWidgets.QApplication,
		theme_manager: ferrum_qt.themes.theme_manager.ThemeManager,
		workspace: pathlib.Path,
		dspc_source: collections.abc.Callable[[], str],
		assert_dspc_geometry: collections.abc.Callable[[object], None],
		) -> PySide6.QtWidgets.QMainWindow:
	"""Open user-specified DSPC prepared through direct SMILES insertion."""
	window = gui_capture_support._window(
		application, theme_manager, workspace,
		dspc_source(),
	)
	tab = gui_capture_support._active_tab(window)
	if gui_capture_support._atom_count(tab) != 54:
		raise CaptureError("SMILES ingress did not retain the complete DSPC graph")
	molecules = tab.current_document_observation().projection.molecules
	if len(molecules) != 1:
		raise CaptureError("SMILES ingress did not retain one DSPC molecule")
	assert_dspc_geometry(molecules[0])
	return window


#============================================
def _smarts_result_scene(application: PySide6.QtWidgets.QApplication,
		theme_manager: ferrum_qt.themes.theme_manager.ThemeManager,
		workspace: pathlib.Path,
		dspc_source: collections.abc.Callable[[], str],
		assert_dspc_geometry: collections.abc.Callable[[object], None],
		) -> PySide6.QtWidgets.QMainWindow:
	"""Find all eight oxygen atoms in imported distearoylphosphatidylcholine."""
	window = _dspc_scene(application, theme_manager, workspace, dspc_source, assert_dspc_geometry)
	gui_capture_support._activate_command(window, application, "SMARTS Query...")
	dock = window.findChild(PySide6.QtWidgets.QDockWidget, "smarts-query-dock")
	if dock is None or not dock.isVisible():
		raise CaptureError("SMARTS Query did not show its dock")
	query = dock.findChild(PySide6.QtWidgets.QLineEdit, "smarts-query-input")
	find = dock.findChild(PySide6.QtWidgets.QPushButton, "smarts-query-find")
	status = dock.findChild(PySide6.QtWidgets.QLabel, "smarts-query-status")
	if query is None or find is None or status is None:
		raise CaptureError("SMARTS Query dock lacks its visible controls")
	query.setText("[O]")
	PySide6.QtTest.QTest.mouseClick(find, PySide6.QtCore.Qt.MouseButton.LeftButton)
	application.processEvents()
	application.processEvents()
	if "Found 8 matches" not in status.text():
		raise CaptureError("SMARTS Query did not produce its completed match status")
	return window


#============================================
def _reaction_arrow_scene(application: PySide6.QtWidgets.QApplication,
		theme_manager: ferrum_qt.themes.theme_manager.ThemeManager,
		workspace: pathlib.Path,
		sucrose_source: collections.abc.Callable[[], str],
		) -> PySide6.QtWidgets.QMainWindow:
	"""Draw and commit a completed reaction arrow below sucrose."""
	window = gui_capture_support._window(
		application, theme_manager, workspace, sucrose_source(),
	)
	tab = gui_capture_support._active_tab(window)
	gui_capture_support._activate_command(window, application, "Draw Arrow")
	bounds = tab.document_content_bounds()
	start_x = bounds.center().x() - 60.0
	arrow_y = bounds.bottom() + 80.0
	canvas = gui_capture_support._canvas(tab)
	start = gui_capture_support._scene_point(tab, start_x, arrow_y)
	end = gui_capture_support._scene_point(tab, start_x + 120.0, arrow_y)
	gui_capture_support._drag(canvas, start, end)
	application.processEvents()
	if "<arrow" not in tab.current_snapshot.cdml:
		raise CaptureError("Draw Arrow did not create a durable reaction arrow")
	return window


#============================================
def _dna_base_pair_scene(application: PySide6.QtWidgets.QApplication,
		theme_manager: ferrum_qt.themes.theme_manager.ThemeManager,
		workspace: pathlib.Path,
		dna_base_pair_source: collections.abc.Callable[[], str],
		) -> PySide6.QtWidgets.QMainWindow:
	"""Show an A-T pair with two noncovalent presentation-line hydrogen bonds."""
	window = gui_capture_support._window(
		application, theme_manager, workspace, dna_base_pair_source(),
	)
	tab = gui_capture_support._active_tab(window)
	molecules = tab.current_document_observation().projection.molecules
	if (
		len(molecules) != 2 or tab.current_snapshot.cdml.count("<polyline") != 8
		):
		raise CaptureError("A-T base pair lacks its molecules or hydrogen-bond guides")
	return window


#============================================
def _capture_template_catalog_with_qt(window: PySide6.QtWidgets.QMainWindow,
		output: pathlib.Path) -> None:
	"""Capture the current Rust catalog selection and provenance before placement."""
	captured = []

	def capture_catalog() -> None:
		"""Validate and capture the visible Rust-owned catalog selection."""
		application = PySide6.QtWidgets.QApplication.instance()
		if application is None:
			raise CaptureError("Ferrum Qt application is unavailable for catalog capture")
		widget = next((candidate for candidate in application.topLevelWidgets() if (
			isinstance(candidate, PySide6.QtWidgets.QDialog)
			and candidate.isVisible() and candidate.accessibleName() == "Template Catalog"
		)), None)
		if widget is None:
			raise CaptureError("Ferrum did not show its expected Template Catalog")
		search = next(
			control for control in widget.findChildren(PySide6.QtWidgets.QLineEdit)
			if control.accessibleName() == "Search templates"
		)
		results = next(
			control for control in widget.findChildren(PySide6.QtWidgets.QListWidget)
			if control.accessibleName() == "Template catalog results"
		)
		family = next(
			control for control in widget.findChildren(PySide6.QtWidgets.QComboBox)
			if control.accessibleName() == "Built-in template family"
		)
		category = next(
			control for control in widget.findChildren(PySide6.QtWidgets.QComboBox)
			if control.accessibleName() == "Built-in template category"
		)
		search.setText(_CATALOG_QUERY)
		if results.currentItem() is None or not results.currentItem().data(
				PySide6.QtCore.Qt.ItemDataRole.UserRole
				):
			raise CaptureError("Ferrum catalog search did not select a real Rust entry")
		if _CATALOG_QUERY not in results.currentItem().text().casefold():
			raise CaptureError("Ferrum catalog did not retain the placed template selection")
		details = next(
			label for label in widget.findChildren(PySide6.QtWidgets.QLabel)
			if label.accessibleName() == "Selected template details"
		)
		if family.currentText() == "" or category.currentText() == "" or not details.text():
			raise CaptureError("Ferrum catalog did not expose family, category, and provenance")
		gui_capture_support._save_dialog_overlay(window, widget, output)
		captured.append(True)
		widget.reject()

	PySide6.QtCore.QTimer.singleShot(0, capture_catalog)
	gui_capture_support._find_action(window, "Template Catalog...").trigger()
	PySide6.QtWidgets.QApplication.processEvents()
	if captured != [True]:
		raise CaptureError("Ferrum did not capture the selected template catalog")


#============================================
def _rearm_atom_authoring(window: PySide6.QtWidgets.QMainWindow,
		application: PySide6.QtWidgets.QApplication) -> None:
	"""Restore the visible Add Atom command after its completed authored result is framed."""
	gui_capture_support._activate_command(window, application, "Add Atom at Point")
	if not gui_capture_support._find_action(window, "Add Atom at Point").isChecked():
		raise CaptureError("Add Atom at Point did not visibly rearm after authoring")


#============================================
def _retire_presentation_selection(window: PySide6.QtWidgets.QMainWindow,
		application: PySide6.QtWidgets.QApplication) -> None:
	"""Use normal blank-canvas selection to retire direct-root presentation feedback."""
	tab = gui_capture_support._active_tab(window)
	gui_capture_support._activate_command(window, application, "Select Structure")
	canvas = gui_capture_support._canvas(tab)
	blank = gui_capture_support._scene_point(tab, 50.0, 50.0)
	PySide6.QtTest.QTest.mouseMove(canvas.viewport(), blank)
	gui_capture_support._click(canvas, blank)
	application.processEvents()
	if (
		tab.has_one_selected_arrow()
		or tab.has_one_selected_plus()
		or canvas.scene().selectedItems()
		):
		raise CaptureError("Ferrum retained a visible presentation selection after blank-canvas selection")


#============================================
def _verify_cdxml_after_prepare(window: PySide6.QtWidgets.QMainWindow,
		application: PySide6.QtWidgets.QApplication) -> None:
	"""Require the imported ChemDraw document to remain current and visibly framed."""
	application.processEvents()
	tab = gui_capture_support._active_tab(window)
	molecules = tab.current_document_observation().projection.molecules
	if (
		len(molecules) != 1
		or tuple(atom.element for atom in molecules[0].atoms) != ("C", "O", "N", "F")
		or tuple(bond.source_type for bond in molecules[0].bonds) != ("s1", "b1", "d1")
		):
		raise CaptureError("styled CDXML lost its imported structure before capture")
	render = tab._render_observation
	if (
			render is None
			or len(render.molecule_plans) != 1
			or render.molecule_plans[0].plan.issues
			or render.molecule_plans[0].member_issues
			):
		raise CaptureError("styled CDXML lacks one complete issue-free render plan")
	if "Opening drawing" in window.statusBar().currentMessage():
		raise CaptureError("bounded CDXML still reports an in-progress Open before capture")
	# CDXML ingress can schedule its first page frame after the generic scene
	# preparation pass. Use the public view command once import is definitively
	# complete so the screenshot proves the editable projection, not an empty page.
	canvas = gui_capture_support._canvas(tab)
	bounds = tab.document_content_bounds()
	if bounds is None:
		raise CaptureError("bounded CDXML has no drawable content bounds after import")
	gui_capture_support._documentation_frame(tab)
	application.processEvents()
	center = canvas.mapFromScene(bounds.center())
	mapped_bounds = canvas.mapFromScene(bounds).boundingRect()
	visible = canvas.viewport().rect().adjusted(40, 40, -40, -40)
	if not visible.contains(center) or mapped_bounds.width() < 100:
		raise CaptureError(
			f"bounded CDXML content is not visibly framed after import: "
			f"center={center.x()},{center.y()} visible={visible} bounds={bounds}"
		)


#============================================
def _find_visible_widget(
		window: PySide6.QtWidgets.QMainWindow, widget_type: type[PySide6.QtWidgets.QWidget],
		accessible_name: str,
		) -> PySide6.QtWidgets.QWidget:
	"""Return one visible public Ferrum widget by its accessible name."""
	for widget in window.findChildren(widget_type):
		if widget.isVisible() and widget.accessibleName() == accessible_name:
			return widget
	raise CaptureError(f"Ferrum control is unavailable: {accessible_name}")


#============================================
def _view_controls_after_prepare(window: PySide6.QtWidgets.QMainWindow,
		application: PySide6.QtWidgets.QApplication) -> None:
	"""Use the visible status-bar client to fit a completed document to its content."""
	reset = _find_visible_widget(window, PySide6.QtWidgets.QToolButton, "Reset zoom to 100%")
	content = _find_visible_widget(window, PySide6.QtWidgets.QToolButton, "Zoom to Content")
	slider = _find_visible_widget(window, PySide6.QtWidgets.QSlider, "Zoom percentage slider")
	if not isinstance(reset, PySide6.QtWidgets.QToolButton):
		raise CaptureError("Ferrum reset zoom control has the wrong widget type")
	if not isinstance(content, PySide6.QtWidgets.QToolButton):
		raise CaptureError("Ferrum content zoom control has the wrong widget type")
	if not isinstance(slider, PySide6.QtWidgets.QSlider):
		raise CaptureError("Ferrum zoom percentage control has the wrong widget type")
	PySide6.QtTest.QTest.mouseClick(reset, PySide6.QtCore.Qt.MouseButton.LeftButton)
	application.processEvents()
	if not slider.isEnabled() or slider.value() != 100:
		raise CaptureError("Reset zoom did not expose a 100% status-bar value")
	tab = gui_capture_support._active_tab(window)
	canvas = gui_capture_support._canvas(tab)
	bounds = tab.document_content_bounds()
	before_transform = canvas.transform()
	PySide6.QtTest.QTest.mouseClick(content, PySide6.QtCore.Qt.MouseButton.LeftButton)
	application.processEvents()
	after_transform = canvas.transform()
	actual_percent = round(after_transform.m11() * 100)
	if not slider.isEnabled() or slider.value() != actual_percent:
		raise CaptureError("Zoom to Content did not expose its actual status-bar zoom value")
	if after_transform == before_transform:
		raise CaptureError("Zoom to Content did not update the graphics-view transform")
	mapped_bounds = canvas.mapFromScene(bounds).boundingRect()
	if not canvas.viewport().rect().contains(mapped_bounds):
		raise CaptureError("Zoom to Content did not fit the document content in the viewport")


#============================================
def _command_palette_after_prepare(window: PySide6.QtWidgets.QMainWindow,
		application: PySide6.QtWidgets.QApplication) -> None:
	"""Open the current live registry palette over an explicitly unselected workspace."""
	_retire_presentation_selection(window, application)
	gui_capture_support._remember_settled_surface(window)
	gui_capture_support._activate_command(window, application, "Command Palette...")
	dialog = window.findChild(PySide6.QtWidgets.QDialog, "command-palette-dialog")
	if dialog is None or not dialog.isVisible():
		raise CaptureError("Command Palette did not open its visible search dialog")
	search = dialog.findChild(PySide6.QtWidgets.QLineEdit, "command-palette-search")
	results = dialog.findChild(PySide6.QtWidgets.QListWidget, "command-palette-results")
	if search is None or results is None:
		raise CaptureError("Command Palette lacks its visible query and result controls")
	search.setText("reaction")
	application.processEvents()
	labels = tuple(results.item(index).text() for index in range(results.count()))
	if not any(label.startswith("Create Reaction...") for label in labels):
		raise CaptureError("Command Palette did not discover the live Create Reaction command")
	if not any(label.startswith("Reaction Inspector") for label in labels):
		raise CaptureError("Command Palette did not discover the live Reaction Inspector command")


#============================================
def _capture_command_palette_with_qt(window: PySide6.QtWidgets.QMainWindow,
		output: pathlib.Path) -> None:
	"""Capture the real visible palette overlay above the completed reaction state."""
	dialog = window.findChild(PySide6.QtWidgets.QDialog, "command-palette-dialog")
	if dialog is None or not dialog.isVisible():
		raise CaptureError("Ferrum Command Palette overlay is unavailable for capture")
	gui_capture_support._save_dialog_overlay(
		window, dialog, output, require_settled_surface=True,
	)

