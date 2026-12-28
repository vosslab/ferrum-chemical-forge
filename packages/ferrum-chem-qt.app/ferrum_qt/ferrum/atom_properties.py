"""Typed AtomDialog adaptation for the Ferrum editor."""

# Standard Library
import dataclasses
import math

# local repo modules
import ferrum_qt.ferrum.drawing_standard


#============================================
@dataclasses.dataclass(frozen=True, slots=True)
class FerrumNativeAtomDialogModel:
	"""AtomDialog inputs resolved from the atom and drawing standard projections."""

	symbol: str
	charge: int
	valency: int
	isotope: int | None
	multiplicity: int
	show: bool
	show_hydrogens: bool
	font_size: float
	line_color: str


#============================================
def dialog_model_from_projection(
		atom: object, standard: object | None,
		) -> FerrumNativeAtomDialogModel:
	"""Resolve atom properties into values representable by AtomDialog.

	The dialog compares edits against the effective initial values, so untouched
	inherited properties keep following the drawing standard.
	"""
	import ferrum_qt.ferrum.engine as engine
	if type(atom) is not engine.AtomProjectionV1:
		raise TypeError("Ferrum atom properties require an exact Ferrum atom projection")
	if type(atom.element) is not str or not atom.element:
		raise ValueError("selected Rust atom has no editable element spelling")
	charge = 0 if atom.formal_charge is None else atom.formal_charge
	valency = 0 if atom.valence is None else atom.valence
	multiplicity = 1 if atom.multiplicity is None else atom.multiplicity
	show = True if atom.show is None else atom.show
	show_hydrogens = False if atom.show_hydrogens is None else atom.show_hydrogens
	font_size, line_color = _dialog_font_values(atom.label_font, standard, engine)
	_require_int_in_range(charge, -9, 9, "formal charge")
	_require_int_in_range(valency, 0, 10, "valence")
	if atom.isotope is not None:
		_require_int_in_range(atom.isotope, 1, 300, "isotope")
	if multiplicity not in (1, 2, 3):
		raise ValueError("selected Rust atom multiplicity is not representable by AtomDialog")
	if type(show) is not bool or type(show_hydrogens) is not bool:
		raise TypeError("selected Rust atom visibility facts must be booleans")
	return FerrumNativeAtomDialogModel(
		atom.element, charge, valency, atom.isotope, multiplicity, show,
		show_hydrogens, font_size, line_color,
	)


#============================================
def property_changes_from_dialog(changes: tuple[tuple[str, object], ...]) -> tuple[object, ...]:
	"""Map AtomDialog's changed fields to closed frozen Rust change values."""
	import ferrum_qt.ferrum.engine as engine
	if type(changes) is not tuple:
		raise TypeError("Ferrum atom property changes must be an exact tuple")
	converted = []
	for change in changes:
		if type(change) is not tuple or len(change) != 2:
			raise TypeError("Ferrum atom property changes must be exact field/value pairs")
		field, value = change
		converted.append(_property_change(field, value, engine))
	return tuple(converted)


#============================================
def _dialog_font_values(
		font: object | None, standard: object | None, extension: object,
		) -> tuple[float, str]:
	"""Resolve each label font value from its local or inherited source."""
	if font is not None and type(font) is not extension.FontFactsV1:
		raise TypeError("selected Rust atom label font must be exact Ferrum font facts")
	defaults = ferrum_qt.ferrum.drawing_standard.resolved_drawing_standard_values(standard)
	size = defaults["font_size"] if font is None or font.size is None else font.size
	color = defaults["line_color"] if font is None or font.color is None else font.color
	if type(size) is not float or not math.isfinite(size) or size <= 0.0:
		raise ValueError("selected Rust atom font size is not representable by AtomDialog")
	if type(color) is not str:
		raise TypeError("selected Rust atom label color must be a string")
	return size, color


#============================================
def _require_int_in_range(value: object, minimum: int, maximum: int, label: str) -> None:
	"""Reject a valid Rust fact only when this particular visual form cannot show it."""
	if type(value) is not int or value < minimum or value > maximum:
		raise ValueError(f"selected Rust atom {label} is not representable by AtomDialog")


#============================================
def _property_change(field: object, value: object, extension: object) -> object:
	"""Convert one closed AtomDialog field without accepting legacy-shaped input."""
	if field == "element" and type(value) is str:
		return extension.DocumentAtomPropertyChangeV1.element(value)
	if field == "charge" and type(value) is int:
		return extension.DocumentAtomPropertyChangeV1.formal_charge(value)
	if field == "valency" and type(value) is int:
		valence = None if value == 0 else value
		return extension.DocumentAtomPropertyChangeV1.valence(valence)
	if field == "isotope" and (value is None or type(value) is int):
		return extension.DocumentAtomPropertyChangeV1.isotope(value)
	if field == "multiplicity" and type(value) is int:
		return extension.DocumentAtomPropertyChangeV1.multiplicity(value)
	if field == "show" and type(value) is bool:
		return extension.DocumentAtomPropertyChangeV1.show(value)
	if field == "show_hydrogens" and type(value) is bool:
		return extension.DocumentAtomPropertyChangeV1.show_hydrogens(value)
	if field == "font_size" and type(value) is float:
		return extension.DocumentAtomPropertyChangeV1.font_size(value)
	if field == "line_color" and type(value) is str:
		return extension.DocumentAtomPropertyChangeV1.label_color(value)
	raise ValueError("Ferrum AtomDialog supplied an unsupported property change")
