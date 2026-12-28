"""Ferrum main-window atom, bond, and history action handlers."""

# PIP3 modules
import PySide6.QtWidgets

# local repo modules
import ferrum_qt.dialogs.atom_dialog
import ferrum_qt.ferrum.atom_element
import ferrum_qt.ferrum.atom_number
import ferrum_qt.ferrum.atom_properties
import ferrum_qt.ferrum.bond_properties
import ferrum_qt.ferrum.document_tab_errors as native_document_tab_errors


ATOM_MARK_ACTIONS = (
	("plus", "Circled Plus"),
	("minus", "Circled Minus"),
	("radical", "Radical"),
	("biradical", "Biradical"),
	("electronpair", "Electron Pair"),
	("dotted_electronpair", "Dotted Electron Pair"),
	("pz_orbital", "p Orbital"),
)


#============================================
class FerrumNativeMainWindowActionsMixin:
	"""Present atom, bond, and history actions through the live Rust tab."""

	#============================================
	def _on_change_element(self) -> None:
		"""Collect one element spelling and submit it only to the active Ferrum tab."""
		ferrum_qt.ferrum.atom_element.run_change_selected_atom_element_dialog(self)
		self._refresh_actions()

	#============================================
	def _on_edit_atom_properties(self) -> None:
		"""Use the shared visual form while keeping the Rust session authoritative."""
		tab = self._active_native_tab()
		if tab is None:
			return
		try:
			atom = tab.selected_atom_projection()
			model = ferrum_qt.ferrum.atom_properties.dialog_model_from_projection(
				atom, tab.drawing_standard_projection(),
			)
			dialog = ferrum_qt.dialogs.atom_dialog.AtomDialog(model, self)
		except Exception as exc:
			self._refresh_actions()
			self._show_edit_refusal(self._typed_refusal(
				"edit_document", "unavailable_operation", str(exc),
			))
			return
		if dialog.exec() != PySide6.QtWidgets.QDialog.DialogCode.Accepted:
			return
		try:
			changes = ferrum_qt.ferrum.atom_properties.property_changes_from_dialog(
				dialog.changes(),
			)
			if not changes:
				return
			tab.apply_selected_atom_properties(changes)
		except Exception as exc:
			self._refresh_actions()
			self._show_edit_refusal(self._typed_refusal(
				"edit_document", "unavailable_operation", str(exc),
			))
			return
		self.statusBar().showMessage(self.tr("Updated one Ferrum atom."), 5000)
		self._refresh_actions()

	#============================================
	def _on_set_atom_number(self) -> None:
		"""Collect and assign one persistent number through the active Rust tab."""
		tab = self._active_native_tab()
		if tab is None:
			return
		try:
			atom = tab.selected_atom_projection()
			dialog = ferrum_qt.ferrum.atom_number.FerrumNativeAtomNumberDialog(
				atom.number, atom.show_number, self,
			)
		except Exception as exc:
			self._show_edit_refusal(self._typed_refusal(
				"edit_document", "unavailable_operation", str(exc),
			))
			return
		if dialog.exec() != PySide6.QtWidgets.QDialog.DialogCode.Accepted:
			return
		try:
			number, show_number = dialog.assignment()
			tab.set_selected_atom_number(number, show_number)
		except Exception as exc:
			self._refresh_actions()
			self._show_edit_refusal(self._typed_refusal(
				"edit_document", "unavailable_operation", str(exc),
			))
			return
		self.statusBar().showMessage(self.tr("Updated one Ferrum atom number."), 5000)
		self._refresh_actions()

	#============================================
	def _on_clear_atom_number(self) -> None:
		"""Clear one selected persistent number through the active Rust tab."""
		tab = self._active_native_tab()
		if tab is None:
			return
		try:
			tab.clear_selected_atom_number()
		except Exception as exc:
			self._refresh_actions()
			self._show_edit_refusal(self._typed_refusal(
				"edit_document", "unavailable_operation", str(exc),
			))
			return
		self.statusBar().showMessage(self.tr("Cleared one Ferrum atom number."), 5000)
		self._refresh_actions()

	#============================================
	def _on_toggle_atom_mark(self, kind_name: str, _checked: bool = False) -> None:
		"""Toggle one closed mark kind through the active authoritative Rust tab."""
		tab = self._active_native_tab()
		if tab is None:
			return
		try:
			import ferrum_qt.ferrum.engine as engine
			kind = getattr(engine.AtomMarkKindV1, kind_name)
			tab.toggle_selected_atom_mark(kind)
		except Exception as exc:
			self._refresh_actions()
			self._show_edit_refusal(self._typed_refusal(
				"edit_document", "unavailable_operation", str(exc),
			))
			return
		self.statusBar().showMessage(self.tr("Toggled one Ferrum atom mark."), 5000)
		self._refresh_actions()

	#============================================
	def _on_remove_atom_mark(self) -> None:
		"""Choose and remove one exact same-type ordinal from a selected Rust atom."""
		tab = self._active_native_tab()
		if tab is None:
			return
		try:
			marks = tab.selected_atom_marks()
			choices = tuple(
				f"{self._atom_mark_label(mark.kind)} #{mark.same_type_ordinal + 1}"
				for mark in marks
			)
			selected, accepted = PySide6.QtWidgets.QInputDialog.getItem(
				self, self.tr("Remove Atom Mark"), self.tr("Mark:"), choices, 0, False,
			)
			if not accepted:
				return
			mark = marks[choices.index(selected)]
			import ferrum_qt.ferrum.engine as engine
			tab.apply_selected_atom_mark(
				engine.AtomMarkActionV1.remove, mark.kind, mark.same_type_ordinal,
			)
		except Exception as exc:
			self._refresh_actions()
			self._show_edit_refusal(self._typed_refusal(
				"edit_document", "unavailable_operation", str(exc),
			))
			return
		self.statusBar().showMessage(self.tr("Removed one Ferrum atom mark."), 5000)
		self._refresh_actions()

	#============================================
	def _atom_mark_label(self, kind: object) -> str:
		"""Return one UI label for an exact closed extension mark value."""
		import ferrum_qt.ferrum.engine as engine
		for kind_name, label in ATOM_MARK_ACTIONS:
			if kind == getattr(engine.AtomMarkKindV1, kind_name):
				return self.tr(label)
		raise TypeError("Ferrum atom mark projection contains an unknown kind")

	#============================================
	def _on_edit_bond_properties(self) -> None:
		"""Delegate the bounded visual form to its focused Ferrum adapter."""
		ferrum_qt.ferrum.bond_properties.run_bond_properties_dialog(self)

	#============================================
	def _on_reverse_selected_wedge_direction(self) -> None:
		"""Reverse one selected solid or hashed wedge through Rust."""
		tab = self._active_native_tab()
		if tab is None:
			return
		self.cancel_active_pointer_authoring()
		try:
			tab.reverse_selected_wedge_direction()
		except native_document_tab_errors.FerrumNativeDocumentTabError as exc:
			self._refresh_actions()
			self._show_edit_refusal(self._typed_refusal(
				"edit_document", "unavailable_operation", str(exc),
			))
			return
		self.statusBar().showMessage(self.tr("Reversed selected wedge direction."), 5000)
		self._refresh_actions()

	#============================================
	def _on_delete_selected_atom(self) -> None:
		"""Delete one selected atom through the active Rust document session."""
		tab = self._active_native_tab()
		if tab is None:
			return
		self._cancel_atom_insertion()
		self._cancel_line_gesture()
		try:
			tab.delete_selected_atom()
		except Exception as exc:
			self._refresh_actions()
			self._show_edit_refusal(self._typed_refusal(
				"edit_document", "unavailable_operation", str(exc),
			))
			return
		self.statusBar().showMessage(
			self.tr("Deleted one Ferrum atom and its incident bonds."), 5000,
		)
		self._refresh_actions()

	#============================================
	def _on_delete_selected_bond(self) -> None:
		"""Delete one selected bond through the active Rust document session."""
		tab = self._active_native_tab()
		if tab is None:
			return
		self._cancel_atom_insertion()
		self._cancel_line_gesture()
		try:
			tab.delete_selected_bond()
		except Exception as exc:
			self._refresh_actions()
			self._show_edit_refusal(self._typed_refusal(
				"edit_document", "unavailable_operation", str(exc),
			))
			return
		self.statusBar().showMessage(self.tr("Deleted one Ferrum bond."), 5000)
		self._refresh_actions()

	#============================================
	def _on_change_bond_order(self) -> None:
		"""Choose and submit one closed Rust bond-order value."""
		tab = self._active_native_tab()
		if tab is None:
			return
		self._cancel_atom_insertion()
		self._cancel_line_gesture()
		labels = (self.tr("Single"), self.tr("Double"), self.tr("Triple"))
		selected, accepted = PySide6.QtWidgets.QInputDialog.getItem(
			self, self.tr("Change Bond Order"), self.tr("Bond order:"), labels, 0, False,
		)
		if not accepted:
			return
		import ferrum_qt.ferrum.engine as engine
		orders = (
			engine.DocumentBondOrderV1.single,
			engine.DocumentBondOrderV1.double,
			engine.DocumentBondOrderV1.triple,
		)
		try:
			tab.set_selected_bond_order(orders[labels.index(selected)])
		except Exception as exc:
			self._refresh_actions()
			self._show_edit_refusal(self._typed_refusal(
				"edit_document", "unavailable_operation", str(exc),
			))
			return
		self.statusBar().showMessage(
			self.tr("Changed one Ferrum bond to {0}.").format(selected.lower()), 5000,
		)
		self._refresh_actions()

	#============================================
	def _on_undo(self) -> None:
		"""Attempt the Rust undo operation and report typed unavailable history truth."""
		self._run_native_history_action("undo")

	#============================================
	def _on_add_single_bond(self) -> None:
		"""Connect exactly two selected atoms through the authoritative Rust session."""
		tab = self._active_native_tab()
		if tab is None:
			return
		try:
			tab.add_single_bond_between_selected_atoms()
		except Exception as exc:
			self._refresh_actions()
			self._show_edit_refusal(self._typed_refusal(
				"edit_document", "unavailable_operation", str(exc),
			))
			return
		self.statusBar().showMessage(self.tr("Added one Ferrum single bond."), 5000)
		self._refresh_actions()

	#============================================
	def _on_redo(self) -> None:
		"""Attempt the Rust redo operation and report typed unavailable history truth."""
		self._run_native_history_action("redo")

	#============================================
	def _run_native_history_action(self, name: str) -> None:
		"""Cancel revision-bound pointer state before one Rust history transition."""
		tab = self._active_native_tab()
		if tab is None:
			return
		if not self._cancel_line_gesture():
			self._refresh_actions()
			return
		try:
			getattr(tab, name)()
		except Exception as exc:
			self._refresh_actions()
			self._show_edit_refusal(self._typed_refusal("edit_document", "no_undo", str(exc)))
			return
		self._refresh_actions()
