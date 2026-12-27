"""Shared Qt mechanics for the documentation screenshot capture command."""

# Standard Library
import collections.abc
import pathlib
import shutil
import weakref

# PIP3 modules
import PySide6.QtCore
import PySide6.QtGui
import PySide6.QtTest
import PySide6.QtWidgets

# local repo modules
import ferrum_qt.main_window
import ferrum_qt.ferrum.close_decision
import ferrum_qt.themes.theme_manager

from ferrum_qt.documentation_capture_models import (
	CARBON_CDML as _CARBON_CDML,
	DOCUMENTATION_PROPERTY_DOCK_WIDTH as _DOCUMENTATION_PROPERTY_DOCK_WIDTH,
)
import ferrum_qt.documentation_capture_surfaces

from ferrum_qt.documentation_capture_surfaces import (
	CaptureError, capture_with_easy_screenshot as _capture_with_easy_screenshot,
	capture_with_qt as _capture_with_qt,
	verify_full_window_capture_surface as _verify_full_window_capture_surface,
)


WINDOW_SIZE = PySide6.QtCore.QSize(1440, 900)
_SETTLED_OVERLAY_SURFACES: weakref.WeakKeyDictionary[
	PySide6.QtWidgets.QMainWindow, PySide6.QtGui.QPixmap,
] = weakref.WeakKeyDictionary()


#============================================
def _normalized_action_text(action: PySide6.QtGui.QAction) -> str:
	"""Return the visible command label independent of mnemonic ampersands."""
	return action.text().replace("&", "")


#============================================
def _find_action(window: PySide6.QtWidgets.QMainWindow, label: str) -> PySide6.QtGui.QAction:
	"""Return one actual Ferrum command action by its visible label."""
	for action in window.findChildren(PySide6.QtGui.QAction):
		if _normalized_action_text(action) == label:
			return action
	raise CaptureError(f"Ferrum command is unavailable: {label}")


#============================================
def _activate_command(
		window: PySide6.QtWidgets.QMainWindow,
		application: PySide6.QtWidgets.QApplication,
		label: str,
		) -> None:
	"""Activate one visible Ferrum command through its public QAction."""
	action = _find_action(window, label)
	action.trigger()
	application.processEvents()


#============================================
def _active_tab(window: PySide6.QtWidgets.QMainWindow) -> object:
	"""Return the visible active document tab through the public central widget."""
	tabs = window.centralWidget()
	if not isinstance(tabs, PySide6.QtWidgets.QTabWidget):
		raise CaptureError("Ferrum did not expose a tabbed document workspace")
	tab = tabs.currentWidget()
	if tab is None or not getattr(tab, "isVisible")():
		raise CaptureError("Ferrum has no visible active document")
	return tab


#============================================
def _canvas(tab: object) -> PySide6.QtWidgets.QGraphicsView:
	"""Return Ferrum's visible canvas without synthesizing drawing state."""
	canvas = getattr(tab, "view", None)
	if not isinstance(canvas, PySide6.QtWidgets.QGraphicsView) or not canvas.isVisible():
		raise CaptureError("Ferrum drawing canvas is unavailable")
	return canvas


#============================================
def _documentation_frame(tab: object) -> None:
	"""Frame document roots closely enough that completed chemistry stays legible."""
	content_bounds = getattr(tab, "document_content_bounds", None)
	if not callable(content_bounds):
		raise CaptureError("Ferrum tab does not expose document content bounds")
	content = content_bounds()
	canvas = _canvas(tab)
	if not isinstance(content, PySide6.QtCore.QRectF) or content.isNull() or content.isEmpty():
		# The template browser deliberately opens on a blank document. Its public
		# scene rectangle is the only meaningful background to frame in that case.
		canvas.resetTransform()
		if canvas.fit_display_bounds(canvas.scene().sceneRect()) is not True:
			raise CaptureError("Ferrum drawing canvas could not frame the empty document")
		return
	# The public Content control uses these exact document-root bounds.  Add only a
	# modest presentation margin, which keeps ordinary bonds and rings readable in
	# the complete window instead of accidentally framing the paper or renderer aids.
	width = max(content.width() * 1.35, 70.0)
	height = max(content.height() * 1.35, 54.0, width / 2.0)
	frame = PySide6.QtCore.QRectF(
		content.center().x() - width / 2.0,
		content.center().y() - height / 2.0,
		width,
		height,
	)
	canvas.setBackgroundBrush(PySide6.QtGui.QColor("#f6f2e9"))
	fit = getattr(canvas, "fit_display_bounds", None)
	canvas.resetTransform()
	if not callable(fit) or fit(frame) is not True:
		raise CaptureError("Ferrum drawing canvas could not frame completed content")


#============================================
def _prepare_documentation_capture(window: PySide6.QtWidgets.QMainWindow,
		application: PySide6.QtWidgets.QApplication) -> None:
	"""Retire transient editor state and frame the durable result before capture."""
	_activate_command(window, application, "Select Structure")
	tab = _active_tab(window)
	canvas = _canvas(tab)
	_click(canvas, PySide6.QtCore.QPoint(20, 20))
	application.processEvents()
	hide_keyboard_cursor = getattr(canvas, "hide_keyboard_cursor", None)
	if not callable(hide_keyboard_cursor):
		raise CaptureError("Ferrum drawing canvas cannot retire its keyboard cursor")
	hide_keyboard_cursor()
	_documentation_frame(tab)
	application.processEvents()


#============================================
def _arrange_documentation_docks(window: PySide6.QtWidgets.QMainWindow,
		application: PySide6.QtWidgets.QApplication) -> None:
	"""Give the temporary capture-only Properties dock a readable title bar."""
	dock = getattr(window, "_native_property_dock", None)
	if not isinstance(dock, PySide6.QtWidgets.QDockWidget):
		raise CaptureError("Ferrum documentation capture requires the Properties dock")
	# The ordinary user's saved layout is never changed: every scene owns a fresh
	# disposable window.  A fixed 190 px dock leaves the full title visible while
	# still preserving a broad editable document surface at 1440 x 900.
	dock.show()
	dock.setMinimumWidth(_DOCUMENTATION_PROPERTY_DOCK_WIDTH)
	window.resizeDocks(
		[dock], [_DOCUMENTATION_PROPERTY_DOCK_WIDTH],
		PySide6.QtCore.Qt.Orientation.Horizontal,
	)
	application.processEvents()
	option = PySide6.QtWidgets.QStyleOptionDockWidget()
	dock.initStyleOption(option)
	title_rect = dock.style().subElementRect(
		PySide6.QtWidgets.QStyle.SubElement.SE_DockWidgetTitleBarText, option, dock,
	)
	title_width = dock.fontMetrics().horizontalAdvance(dock.windowTitle())
	if title_rect.width() < title_width:
		raise CaptureError(
			"Ferrum documentation Properties title is clipped in the fixed capture layout",
		)


#============================================
def _scene_point(tab: object, x: float, y: float) -> PySide6.QtCore.QPoint:
	"""Map an ordinary authored scene point onto the visible drawing viewport."""
	return _canvas(tab).mapFromScene(PySide6.QtCore.QPointF(x, y))


#============================================
def _write_source(workspace: pathlib.Path, name: str, suffix: str, source: str) -> pathlib.Path:
	"""Write one bounded local interchange source inside the scene workspace."""
	# ASVS 5.3.2: names and suffixes come only from the closed scene registry;
	# no user-controlled filename participates in capture path construction.
	path = workspace / f"{name}.{suffix}"
	path.write_text(source, encoding="utf-8")
	return path


#============================================
def _wait_for_open(
		window: PySide6.QtWidgets.QMainWindow, path: pathlib.Path,
		) -> None:
	"""Open one ordinary document and await Ferrum's declared completion signal once."""
	loop = PySide6.QtCore.QEventLoop()
	timeout = PySide6.QtCore.QTimer()
	timeout.setSingleShot(True)
	outcome: list[bool] = []

	def finish(success: bool) -> None:
		"""Record the one semantic Open outcome and end the bounded local wait."""
		if not outcome:
			outcome.append(success)
			loop.quit()

	window.local_document_open_queue_drained.connect(finish)
	timeout.timeout.connect(lambda: finish(False))
	timeout.start(10000)
	PySide6.QtCore.QTimer.singleShot(0, lambda: window.open_file_path(str(path)))
	loop.exec()
	timeout.stop()
	window.local_document_open_queue_drained.disconnect(finish)
	if outcome != [True]:
		raise CaptureError(f"Ferrum did not open the authored document: {path.name}")


#============================================
def _window(
		application: PySide6.QtWidgets.QApplication,
		theme_manager: ferrum_qt.themes.theme_manager.ThemeManager,
		workspace: pathlib.Path,
		source: str = _CARBON_CDML, source_suffix: str = "cdml", use_templates: bool = False,
		) -> PySide6.QtWidgets.QMainWindow:
	"""Create one visible fixed-size Ferrum workspace and open its bounded source."""
	if use_templates:
		window = ferrum_qt.main_window.MainWindow(
			theme_manager, user_template_directory=workspace / "templates",
		)
	else:
		window = ferrum_qt.main_window.MainWindow(theme_manager)
	window.resize(WINDOW_SIZE)
	window.show()
	application.processEvents()
	path = _write_source(workspace, "scene", source_suffix, source)
	_wait_for_open(window, path)
	application.processEvents()
	if not window.isVisible() or not _canvas(_active_tab(window)).isVisible():
		raise CaptureError("Ferrum window did not become visibly ready")
	return window


#============================================
def _document_revision(tab: object) -> int:
	"""Return the current public document revision for a completed-state check."""
	return int(tab.current_snapshot.revision)


#============================================
def _atom_count(tab: object) -> int:
	"""Count the current public projected atoms after an authored operation."""
	return sum(len(molecule.atoms) for molecule in tab.current_document_observation().projection.molecules)


#============================================
def _drag(canvas: PySide6.QtWidgets.QGraphicsView, start: PySide6.QtCore.QPoint,
		end: PySide6.QtCore.QPoint) -> None:
	"""Commit one real visible press-drag-release canvas gesture."""
	PySide6.QtTest.QTest.mousePress(
		canvas.viewport(), PySide6.QtCore.Qt.MouseButton.LeftButton,
		PySide6.QtCore.Qt.KeyboardModifier.NoModifier, start,
	)
	PySide6.QtTest.QTest.mouseMove(canvas.viewport(), end)
	PySide6.QtTest.QTest.mouseRelease(
		canvas.viewport(), PySide6.QtCore.Qt.MouseButton.LeftButton,
		PySide6.QtCore.Qt.KeyboardModifier.NoModifier, end,
	)


#============================================
def _click(canvas: PySide6.QtWidgets.QGraphicsView, point: PySide6.QtCore.QPoint) -> None:
	"""Send one ordinary visible canvas click."""
	PySide6.QtTest.QTest.mouseClick(
		canvas.viewport(), PySide6.QtCore.Qt.MouseButton.LeftButton,
		PySide6.QtCore.Qt.KeyboardModifier.NoModifier, point,
	)


#============================================
def _expose_ribbon_tab(window: PySide6.QtWidgets.QMainWindow, ribbon_tab_id: str) -> None:
	"""Expose and verify one scene-owned task tab after queued Qt state changes."""
	window._authoring_ribbon.select_tab(ribbon_tab_id)
	PySide6.QtWidgets.QApplication.processEvents()
	window.repaint()
	PySide6.QtTest.QTest.qWait(25)
	PySide6.QtWidgets.QApplication.processEvents()
	if window._authoring_ribbon.current_tab_id() != ribbon_tab_id:
		raise CaptureError(f"Ferrum did not retain ribbon tab: {ribbon_tab_id}")


#============================================
def _remember_settled_surface(window: PySide6.QtWidgets.QMainWindow) -> None:
	"""Remember this window's completed surface before a dialog obscures it."""
	PySide6.QtWidgets.QApplication.processEvents()
	surface = window.grab()
	if surface.isNull():
		raise CaptureError("Ferrum could not preserve the settled full-window surface")
	_SETTLED_OVERLAY_SURFACES[window] = surface


#============================================
def _save_dialog_overlay(
		window: PySide6.QtWidgets.QMainWindow,
		dialog: PySide6.QtWidgets.QDialog,
		output: pathlib.Path,
		*,
		require_settled_surface: bool = False,
		) -> None:
	"""Save a visible dialog over its window, optionally using a prior settled surface."""
	settled_surface = None
	if require_settled_surface:
		settled_surface = _SETTLED_OVERLAY_SURFACES.pop(window, None)
		if settled_surface is None:
			raise CaptureError("Ferrum dialog overlay lacks its settled full-window surface")
	ferrum_qt.documentation_capture_surfaces.save_dialog_over_window(
		window, dialog, output, settled_surface,
	)


#============================================
def _capture(window: PySide6.QtWidgets.QMainWindow, output: pathlib.Path,
		backend: str, ribbon_tab_id: str,
		overlay_capture: collections.abc.Callable[
			[PySide6.QtWidgets.QMainWindow, pathlib.Path], None
		] | None = None,
		) -> str:
	"""Capture one completed full-window scene and verify its documented surface."""
	if overlay_capture is None:
		PySide6.QtWidgets.QApplication.processEvents()
		tab = _active_tab(window)
		_documentation_frame(tab)
		_canvas(tab).centerOn(tab.document_content_bounds().center())
		PySide6.QtWidgets.QApplication.processEvents()
		_expose_ribbon_tab(window, ribbon_tab_id)
	if overlay_capture is not None:
		overlay_capture(window, output)
		used = "qt"
	elif backend == "easy-screenshot":
		if not _capture_with_easy_screenshot(window, output):
			raise CaptureError("easy-screenshot could not capture the titled Ferrum window")
		used = backend
	elif backend == "qt":
		_capture_with_qt(window, output)
		used = backend
	elif _capture_with_easy_screenshot(window, output):
		used = "easy-screenshot"
	else:
		_capture_with_qt(window, output)
		used = "qt"
	_verify_full_window_capture_surface(window, output, WINDOW_SIZE)
	return used


#============================================
def _close_window(window: PySide6.QtWidgets.QMainWindow,
		application: PySide6.QtWidgets.QApplication) -> None:
	"""Discard disposable authored documents before retiring one scene window."""
	tabs = window.centralWidget()
	while tabs.count() > 0:
		if window._close_tab_at_with_decision(
			0, ferrum_qt.ferrum.close_decision.CloseDecision.DISCARD,
		) is not ferrum_qt.ferrum.close_decision.CloseResult.CLOSED:
			raise CaptureError("Ferrum capture could not discard its disposable document")
	window.close()
	window.deleteLater()
	application.processEvents()


#============================================
def _publish(
		staged_directory: pathlib.Path, scene_names: tuple[str, ...], output_directory: pathlib.Path,
		) -> None:
	"""Verify all quality-90 WebP captures before replacing any tour image."""
	for name in scene_names:
		image = PySide6.QtGui.QImage(str(staged_directory / f"{name}.png"))
		encoded = staged_directory / f"{name}.webp"
		if image.isNull() or not image.save(str(encoded), "WEBP", 90):
			raise CaptureError(f"Ferrum GUI WebP encoding failed: {name}")
		if PySide6.QtGui.QImage(str(encoded)).size() != image.size():
			raise CaptureError(f"Ferrum GUI WebP verification failed: {name}")
	output_directory.mkdir(parents=True, exist_ok=True)
	for name in scene_names:
		encoded = staged_directory / f"{name}.webp"
		shutil.copyfile(encoded, output_directory / encoded.name)
