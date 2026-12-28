"""Offscreen accessibility contracts shared by constructible Ferrum dialogs."""

# Standard Library
import collections.abc

# PIP3 modules
import pytest
import PySide6.QtCore
import PySide6.QtTest
import PySide6.QtWidgets

# local repo modules
import ferrum_qt.dialogs.accessibility
import ferrum_qt.dialogs.about_dialog
import ferrum_qt.dialogs.arrow_dialog
import ferrum_qt.dialogs.geometric_properties_dialog
import ferrum_qt.dialogs.plus_dialog
import ferrum_qt.dialogs.preferences_dialog
import ferrum_qt.dialogs.scale_dialog
import ferrum_qt.dialogs.theme_chooser_dialog
import ferrum_qt.dialogs.wavy_dialog
import ferrum_qt.ferrum.atom_number
import ferrum_qt.ferrum.drawing_standard
import ferrum_qt.themes.theme_loader


#============================================
DialogFactory = collections.abc.Callable[[], PySide6.QtWidgets.QDialog]


# These are standalone dialogs whose inputs are plain UI values.  Dialogs that
# require a live Rust receipt have feature-specific tests with that smallest
# authoritative fixture; this test intentionally never invents a receipt.
DIALOG_FACTORY_METADATA: dict[str, DialogFactory] = {
	"AboutDialog": ferrum_qt.dialogs.about_dialog.AboutDialog,
	"ArrowDialog": ferrum_qt.dialogs.arrow_dialog.ArrowDialog,
	"GeometricPropertiesDialog": lambda: (
		ferrum_qt.dialogs.geometric_properties_dialog.GeometricPropertiesDialog(
			"Line", 1.0, "#000000", None, False,
		)
	),
	"PlusDialog": lambda: ferrum_qt.dialogs.plus_dialog.PlusDialog(12, "#000000"),
	"PreferencesDialog": lambda: ferrum_qt.dialogs.preferences_dialog.PreferencesDialog(
		ferrum_qt.dialogs.preferences_dialog.PreferencesDialogResult(
			ferrum_qt.themes.theme_loader.get_theme_names()[0], False, True, False,
		),
	),
	"ScaleDialog": ferrum_qt.dialogs.scale_dialog.ScaleDialog,
	"ThemeChooserDialog": lambda: (
		ferrum_qt.dialogs.theme_chooser_dialog.ThemeChooserDialog(
			ferrum_qt.themes.theme_loader.get_theme_names()[0],
		)
	),
	"WavyDialog": lambda: ferrum_qt.dialogs.wavy_dialog.WavyDialog(1.0, "#000000"),
	"FerrumNativeAtomNumberDialog": lambda: (
		ferrum_qt.ferrum.atom_number.FerrumNativeAtomNumberDialog(7, True)
	),
	"FerrumNativeDrawingStandardDialog": lambda: (
		ferrum_qt.ferrum.drawing_standard.FerrumNativeDrawingStandardDialog(
			ferrum_qt.ferrum.drawing_standard.model_from_projection(None),
		)
	),
}

#============================================
@pytest.mark.parametrize("dialog_name", tuple(DIALOG_FACTORY_METADATA))
def test_live_dialogs_publish_focus_and_semantic_metadata(
		dialog_name: str, qapp: PySide6.QtWidgets.QApplication,
		) -> None:
	"""Every plain-value dialog has an ordered live keyboard contract."""
	dialog = DIALOG_FACTORY_METADATA[dialog_name]()
	dialog.show()
	qapp.processEvents()
	try:
		metadata = ferrum_qt.dialogs.accessibility.DIALOG_ACCESSIBILITY_METADATA[
			dialog_name
		]
		assert dialog.accessibleName()
		assert metadata.initial_focus and metadata.tab_order
		assert dialog.focusWidget() is not None
		for control in dialog.findChildren(PySide6.QtWidgets.QWidget):
			if (
				control.focusPolicy() != PySide6.QtCore.Qt.FocusPolicy.NoFocus
				and control.window() is dialog
			):
				assert control.accessibleName()
		PySide6.QtTest.QTest.keyClick(dialog, PySide6.QtCore.Qt.Key.Key_Escape)
		assert dialog.result() == PySide6.QtWidgets.QDialog.DialogCode.Rejected
	finally:
		dialog.deleteLater()
