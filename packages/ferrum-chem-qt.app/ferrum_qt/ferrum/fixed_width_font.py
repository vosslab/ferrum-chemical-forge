"""Qt widget font backed by Ferrum's verified fixed-width resource."""

# Standard Library
import logging

# PIP3 modules
import PySide6.QtGui
import PySide6.QtWidgets

# local repo modules
import ferrum_qt.ferrum.engine


_FONT_PROPERTY = "ferrum_verified_fixed_width_font"


#============================================
def fixed_width_font() -> PySide6.QtGui.QFont:
	"""Return the verified Atkinson Hyperlegible Mono Regular widget font."""
	app = PySide6.QtWidgets.QApplication.instance()
	font = app.property(_FONT_PROPERTY)
	if font is not None:
		return font

	default_font = PySide6.QtGui.QFontDatabase.systemFont(
		PySide6.QtGui.QFontDatabase.SystemFont.FixedFont,
	)
	extension = ferrum_qt.ferrum.engine.extension_module()
	try:
		font = _register_font(extension.fixed_width_font(), default_font)
	except (extension.RenderDepictionError, ValueError) as error:
		logging.getLogger(__name__).warning("Ferrum fixed-width font is unavailable: %s", error)
		return default_font

	app.setProperty(_FONT_PROPERTY, font)
	return font


#============================================
def _register_font(resource: object, default_font: PySide6.QtGui.QFont) -> PySide6.QtGui.QFont:
	"""Register verified bytes and confirm Qt resolves that fixed-pitch face."""
	data = resource.data
	source = PySide6.QtGui.QRawFont()
	source.loadFromData(data, 12.0, PySide6.QtGui.QFont.HintingPreference.PreferNoHinting)
	if not source.isValid() or source.familyName() != resource.family:
		raise ValueError("Qt could not decode the verified fixed-width face")

	header = source.fontTable("head")
	database = PySide6.QtGui.QFontDatabase
	font_id = database.addApplicationFontFromData(data)
	if font_id < 0:
		raise ValueError("Qt could not register the verified fixed-width face")
	font = PySide6.QtGui.QFont(default_font)
	font.setFamily(resource.family)
	font.setStyleName(source.styleName())
	resolved = PySide6.QtGui.QRawFont.fromFont(font)
	if (
		header
		and resource.family in database.applicationFontFamilies(font_id)
		and PySide6.QtGui.QFontInfo(font).fixedPitch()
		and resolved.isValid()
		and resolved.familyName() == resource.family
		and resolved.fontTable("head") == header
		and resolved.fontTable("hmtx") == source.fontTable("hmtx")
	):
		return font
	database.removeApplicationFont(font_id)
	raise ValueError("Qt resolved a different face for the verified fixed-width font")
