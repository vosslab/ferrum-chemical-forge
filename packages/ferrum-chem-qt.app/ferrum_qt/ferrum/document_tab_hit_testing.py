"""Installed-projection hit testing for Ferrum document tabs."""

# Standard Library
import dataclasses

# PIP3 modules
import PySide6.QtCore

# local repo modules
import ferrum_qt.ferrum.document_tab_errors as native_document_tab_errors


# A deliberately narrow device-space target for unlabelled atoms at explicit
# gesture starts. It is not a general canvas hit-test tolerance.
_IMPLICIT_ATOM_PICK_RADIUS_PX = 6


#============================================
@dataclasses.dataclass(frozen=True, slots=True)
class _ImplicitAtomPick:
	"""One durable atom selected from the installed projection."""

	object_id: str


#============================================
def durable_structure_at_viewport_point(
		tab: object, point: PySide6.QtCore.QPoint,
		) -> tuple[str, str] | None:
	"""Return the topmost installed opaque document target at one viewport point."""
	tab._require_live()
	if not isinstance(point, PySide6.QtCore.QPoint):
		raise TypeError("Ferrum structure hit testing requires a QPoint")
	projection = tab._require_projection()
	for item in tab._view.items(point):
		current = item
		while current is not None:
			target = projection.item_targets.get(current)
			if target is not None:
				# Canvas targets deliberately carry only opaque durable document
				# identities. Rust restores chemical type when an operation needs it.
				if target.kind == "document_object":
					return target.durable_selection_key()
				break
			current = current.parentItem()
	return None


#============================================
def durable_atom_at_viewport_point(
		tab: object, point: PySide6.QtCore.QPoint,
		) -> str | None:
	"""Return the topmost durable Rust atom hit by one viewport point."""
	target = tab.durable_structure_at_viewport_point(point)
	if target is None:
		return None
	resolved = tab.structure_targets_for_ids((target[1],))
	import ferrum_qt.ferrum.engine as engine
	if resolved[0].kind is not engine.StructureTargetKindV1.atom:
		return None
	return resolved[0].object_id


#============================================
def durable_attachment_atom_at_viewport_point(
		tab: object, point: PySide6.QtCore.QPoint,
		) -> str | None:
	"""Return one C6 attachment atom from a hit or unique nearby projection."""
	tab._require_live()
	if not isinstance(point, PySide6.QtCore.QPoint):
		raise TypeError("Ferrum attachment hit testing requires a QPoint")
	picked = _durable_or_unique_projection_atom_at_viewport_point(tab, point)
	return picked.object_id if picked is not None else None


#============================================
def _durable_or_unique_projection_atom_at_viewport_point(
		tab: object, point: PySide6.QtCore.QPoint,
		) -> _ImplicitAtomPick | None:
	"""Prefer one rendered atom, else one unique nearby projection atom."""
	rendered_atom_id = tab.durable_atom_at_viewport_point(point)
	if tab._document_observation is None:
		raise native_document_tab_errors.FerrumNativeDocumentTabError(
			"Ferrum tab has no installed document projection",
		)
	if rendered_atom_id is not None:
		rendered_atoms: list[_ImplicitAtomPick] = []
		for molecule in tab._document_observation.projection.molecules:
			for atom in molecule.atoms:
				if (
					type(atom.document_object_id) is str and atom.document_object_id
					and atom.document_object_id == rendered_atom_id
				):
					rendered_atoms.append(_ImplicitAtomPick(atom.document_object_id))
		return rendered_atoms[0] if len(rendered_atoms) == 1 else None
	radius_squared = _IMPLICIT_ATOM_PICK_RADIUS_PX ** 2
	nearest_distance: int | None = None
	nearest_atoms: list[_ImplicitAtomPick] = []
	for molecule in tab._document_observation.projection.molecules:
		for atom in molecule.atoms:
			if type(atom.document_object_id) is not str or not atom.document_object_id:
				continue
			viewport_atom = tab._view.mapFromScene(PySide6.QtCore.QPointF(
				atom.position.x, atom.position.y,
			))
			delta_x = viewport_atom.x() - point.x()
			delta_y = viewport_atom.y() - point.y()
			distance_squared = delta_x * delta_x + delta_y * delta_y
			if distance_squared > radius_squared:
				continue
			if nearest_distance is None or distance_squared < nearest_distance:
				nearest_distance = distance_squared
				nearest_atoms = [_ImplicitAtomPick(atom.document_object_id)]
			elif distance_squared == nearest_distance:
				nearest_atoms.append(_ImplicitAtomPick(atom.document_object_id))
	return nearest_atoms[0] if len(nearest_atoms) == 1 else None


#============================================
def durable_atom_at_scene_position(
		tab: object, point: PySide6.QtCore.QPointF,
		) -> str | None:
	"""Return one exact installed Rust atom at a keyboard cursor position."""
	tab._require_live()
	if not isinstance(point, PySide6.QtCore.QPointF):
		raise TypeError("Ferrum keyboard atom lookup requires a QPointF")
	if tab._document_observation is None:
		raise native_document_tab_errors.FerrumNativeDocumentTabError(
			"Ferrum tab has no installed document projection",
		)
	matches = tuple(
		atom.document_object_id
		for molecule in tab._document_observation.projection.molecules
		for atom in molecule.atoms
		if (
			atom.document_object_id is not None
			and atom.position.x == point.x()
			and atom.position.y == point.y()
		)
	)
	if len(matches) > 1:
		raise native_document_tab_errors.FerrumNativeDocumentTabError(
			"more than one durable atom occupies the keyboard cursor position",
		)
	return None if not matches else matches[0]


#============================================
def durable_atom_scene_position(
		tab: object, atom_id: str,
		) -> PySide6.QtCore.QPointF:
	"""Return the exact installed Rust point for one durable atom."""
	tab._require_live()
	if type(atom_id) is not str or not atom_id:
		raise TypeError("Ferrum atom position requires a durable atom identifier")
	if tab._document_observation is None:
		raise native_document_tab_errors.FerrumNativeDocumentTabError(
			"Ferrum tab has no installed document projection",
		)
	for molecule in tab._document_observation.projection.molecules:
		for atom in molecule.atoms:
			if atom.document_object_id == atom_id:
				return PySide6.QtCore.QPointF(atom.position.x, atom.position.y)
	raise native_document_tab_errors.FerrumNativeDocumentTabError(
		"atom is not in the current Rust projection",
	)
