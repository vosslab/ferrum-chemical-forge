"""Rust mutation and projection refresh helpers for Ferrum document tabs."""

# local repo modules
import ferrum_qt.ferrum.document_tab_errors as native_document_tab_errors


#============================================
def apply_prepared_molecule_coordinates(tab: object, prepared: object) -> object:
	"""Commit one exact worker-prepared coordinate update through Rust."""
	tab._require_mutable()
	import ferrum_qt.ferrum.engine as engine
	if type(prepared) is not engine.PreparedMoleculeCoordinatesV1:
		raise TypeError("Ferrum coordinate update requires exact frozen Ferrum data")
	result = tab._session.apply_molecule_coordinates_v1(
		tab.current_snapshot.revision, prepared,
	)
	tab._install_mutation_result(result)
	return result


#============================================
def apply_prepared_clean_geometry(
		tab: object, prepared: object, restore: tuple[str, ...],
		) -> object:
	"""Commit one exact multi-molecule clean result and restore selection."""
	tab._require_mutable()
	import ferrum_qt.ferrum.engine as engine
	if type(prepared) is not engine.PreparedCleanGeometryV1:
		raise TypeError("Ferrum clean geometry requires exact frozen Ferrum data")
	if type(restore) is not tuple or any(
		type(object_id) is not str or not object_id for object_id in restore
	):
		raise TypeError("Ferrum clean geometry requires exact durable object IDs")
	result = tab._session.apply_clean_geometry_v1(tab.current_snapshot.revision, prepared)
	tab._install_mutation_result(result, restore)
	return result


#============================================
def add_atom_at(
		tab: object, molecule_object_id: str, element: str, x: float, y: float,
		) -> object:
	"""Create one Rust-allocated free-standing atom at an exact scene point."""
	tab._require_mutable()
	if type(molecule_object_id) is not str or type(element) is not str:
		raise TypeError("Ferrum atom insertion requires molecule and element strings")
	if type(x) is not float or type(y) is not float:
		raise TypeError("Ferrum atom insertion coordinates must be floats")
	tab._require_canvas_authorable_molecule(molecule_object_id)
	import ferrum_qt.ferrum.engine as engine
	operation = engine.DocumentOperationV1.create_atom_v1(molecule_object_id, element, x, y, 0.0)
	result = tab._apply_current_document_operation_v1(operation)
	outcome = result.outcome
	if outcome.kind != "atom_created_v1" or outcome.atom_created is None:
		raise native_document_tab_errors.FerrumNativeDocumentTabError(
			"Ferrum atom creation returned an unknown operation outcome",
		)
	tab._install_mutation_result(result, (outcome.atom_created.atom_identifier,))
	return result


#============================================
def insert_prepared_molecule(tab: object, molecule: object) -> object:
	"""Commit one frozen worker-built molecule as an atomic Rust edit."""
	tab._require_mutable()
	import ferrum_qt.ferrum.engine as engine
	if type(molecule) is not engine.MoleculeInsertionV1:
		raise TypeError("Ferrum molecule insertion requires exact frozen Ferrum data")
	revision = tab.current_snapshot.revision
	operation = engine.DocumentOperationV1.insert_molecule_v1(molecule)
	request = operation.transition_request_v1(revision)
	prepared = tab.prepare_session_operation_transition_v1(request)
	result = tab.commit_session_operation_transition_v1(prepared)
	outcome = result.outcome
	if outcome.kind != "molecule_inserted_v1" or outcome.molecule_inserted is None:
		raise native_document_tab_errors.FerrumNativeDocumentTabError(
			"Ferrum molecule insertion returned an unknown operation outcome",
		)
	selection = tuple(outcome.molecule_inserted.atom_identifiers)
	tab._install_mutation_result(result, selection)
	return result


#============================================
def change_selected_atom_element(tab: object, element: str) -> object:
	"""Submit one selected atom element change against the installed revision."""
	tab._require_mutable()
	address = tab.selected_molecule_atom_address()
	result = tab._live_document_session_v1.set_atom_element_v1(
		address.revision, address.digest, address.molecule_id, address.atom_id, element,
	)
	tab._install_mutation_result(result, (address.atom_id,))
	return result


#============================================
def apply_current_document_operation_v1(tab: object, operation: object) -> object:
	"""Apply one exact document operation against the installed snapshot revision."""
	import ferrum_qt.ferrum.engine as engine
	if type(operation) is not engine.DocumentOperationV1:
		raise TypeError("Ferrum document submission requires an exact document operation")
	return tab._session.apply_document_operation_v1(tab.current_snapshot.revision, operation)


#============================================
def move_atom_to(tab: object, atom_id: str, x: float, y: float) -> object:
	"""Move one durable atom to an exact finite scene point through Rust."""
	tab._require_mutable()
	if type(atom_id) is not str or not atom_id:
		raise TypeError("Ferrum atom movement requires a durable atom identifier")
	if type(x) is not float or type(y) is not float:
		raise TypeError("Ferrum atom movement coordinates must be floats")
	address = tab.molecule_atom_address(atom_id)
	result = tab._live_document_session_v1.set_atom_position_v1(
		address.revision, address.digest, address.molecule_id, address.atom_id, x, y, 0.0,
	)
	tab._install_mutation_result(result, (address.atom_id,))
	return result


#============================================
def create_wavy(
		tab: object, start_x: float, start_y: float, end_x: float, end_y: float,
		) -> object:
	"""Create one Rust-owned Wavy path from two exact scene endpoints."""
	tab._require_mutable()
	if any(type(value) is not float for value in (start_x, start_y, end_x, end_y)):
		raise TypeError("Ferrum Wavy creation coordinates must be floats")
	revision = tab.current_snapshot.revision
	prepared = tab._session.prepare_create_wavy_v1(revision, start_x, start_y, end_x, end_y)
	result = tab._session.commit_create_wavy(revision, prepared)
	prior_wavy_ids = frozenset(
		entry.polyline.target.document_object_id
		for entry in tab.current_document_observation().projection.presentation_stack.entries
		if entry.kind == "wavy"
		and entry.polyline is not None
		and entry.polyline.target.record_kind == "wavy"
	)
	created = tuple(
		entry.polyline.target.document_object_id
		for entry in result.observation.projection.presentation_stack.entries
		if entry.kind == "wavy"
		and entry.polyline is not None
		and entry.polyline.target.record_kind == "wavy"
		and entry.polyline.target.document_object_id not in prior_wavy_ids
	)
	if len(created) != 1:
		tab._install_mutation_result(result)
		raise native_document_tab_errors.FerrumNativeDocumentTabError(
			"accepted Wavy creation has no unique durable projected target",
		)
	tab._install_mutation_result(result, (created[0],))
	return result


#============================================
def undo(tab: object) -> object:
	"""Ask Rust to undo exactly the currently installed authoritative revision."""
	tab._require_mutable()
	result = tab._session.undo(tab.current_snapshot.revision)
	tab._install_mutation_result(result)
	return result


#============================================
def redo(tab: object) -> object:
	"""Ask Rust to redo exactly the currently installed authoritative revision."""
	tab._require_mutable()
	result = tab._session.redo(tab.current_snapshot.revision)
	tab._install_mutation_result(result)
	return result


#============================================
def refresh_authoritative(tab: object) -> bool:
	"""Install the accepted Rust revision after a prior projection failure."""
	tab._require_live()
	if tab._pending_snapshot is None:
		return True
	try:
		observation = tab._publish_live_render_plan_v2(tab._pending_snapshot.revision)
		installed = tab._install_observation(observation)
	except native_document_tab_errors.FerrumNativeDocumentTabError:
		return False
	if not installed:
		return False
	tab._restore_pending_durable_selection()
	tab._pending_result = None
	tab._pending_snapshot = None
	tab._pending_durable_selection = None
	tab._pending_focus_atom_object_id = None
	tab.selection_changed.emit()
	return True


#============================================
def refresh_from_current_revision(tab: object) -> None:
	"""Observe the current Rust revision and install it only if projection succeeds."""
	snapshot = tab._session.snapshot()
	observation = tab._publish_live_render_plan_v2(snapshot.revision)
	if not tab._install_observation(observation):
		raise native_document_tab_errors.FerrumNativeDocumentTabError(
			"Ferrum tab could not install its render observation",
		)


#============================================
def install_mutation_result(
		tab: object, result: object, durable_selection: tuple[str, ...] | None = None, *,
		focus_atom_object_id: str | None = None,
		) -> None:
	"""Install a Rust-accepted result or retain exact recovery ownership."""
	if focus_atom_object_id is not None and (
		type(focus_atom_object_id) is not str or not focus_atom_object_id
	):
		raise TypeError("Ferrum focus atom requires a durable document object identifier")
	if durable_selection is not None and (
		type(durable_selection) is not tuple
		or any(type(object_id) is not str or not object_id for object_id in durable_selection)
	):
		raise TypeError("Ferrum selection restore requires exact durable document object IDs")
	keyboard_cursor_scene = tab._view.keyboard_cursor_scene()
	authoritative = result.observation
	tab._pending_result = result
	tab._pending_snapshot = authoritative.snapshot
	tab._pending_durable_selection = durable_selection
	tab._pending_focus_atom_object_id = focus_atom_object_id
	tab.clear_structure_action_selection_v1()
	try:
		observation = tab._publish_live_render_plan_v2(authoritative.snapshot.revision)
	except native_document_tab_errors.FerrumNativeDocumentTabError as exc:
		raise native_document_tab_errors.FerrumNativeDocumentTabMutationPresentationError(result) from exc
	try:
		installed = tab._install_observation(observation)
	except Exception as exc:
		raise native_document_tab_errors.FerrumNativeDocumentTabMutationPresentationError(result) from exc
	if not installed:
		raise native_document_tab_errors.FerrumNativeDocumentTabMutationPresentationError(result)
	if keyboard_cursor_scene is not None:
		tab._view.set_keyboard_cursor_scene(keyboard_cursor_scene)
	tab._restore_pending_durable_selection()
	tab._pending_result = None
	tab._pending_snapshot = None
	tab._pending_durable_selection = None
	tab._pending_focus_atom_object_id = None
	tab.selection_changed.emit()


#============================================
def restore_pending_durable_selection(tab: object) -> None:
	"""Apply a post-mutation selection only after its replacement scene installs."""
	focus_atom_object_id = tab._pending_focus_atom_object_id
	if focus_atom_object_id is not None:
		projection = tab._require_projection()
		import ferrum_qt.ferrum.engine as engine
		targets = tab._resolve_structure_targets_for_ids((focus_atom_object_id,))
		if targets[0].kind is not engine.StructureTargetKindV1.atom:
			raise native_document_tab_errors.FerrumNativeDocumentTabError(
				"Ferrum focus atom does not map to one installed render target",
			)
		projection.select_durable((("document_object", focus_atom_object_id),))
		return
	if tab._pending_durable_selection is None:
		return
	tab._require_projection().select_durable(tuple(
		("document_object", object_id)
		for object_id in tab._pending_durable_selection
	))
