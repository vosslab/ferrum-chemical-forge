"""Public mixed-stereochemistry coverage for eicosanoid preparation."""

# Standard Library
import json

# PIP3 modules
import pytest

# Local modules
import ferrum_chem


EICOSANOIDS = (
	(
		"prostaglandin_e1",
		"CCCCC[C@@H](/C=C/[C@H]1[C@@H](CC(=O)[C@@H]1CCCCCCC(=O)O)O)O",
	),
	(
		"thromboxane_a2",
		"CCCCC[C@@H](/C=C/[C@@H]1[C@H]([C@@H]2C[C@@H](O2)O1)C/C=C\\CCCC(=O)O)O",
	),
	(
		"prostacyclin",
		"CCCCC[C@@H](/C=C/[C@H]1[C@@H](C[C@H]2[C@@H]1C/C(=C/CCCC(=O)O)/O2)O)O",
	),
)
PGE1_TETRAHEDRAL_PARITY_VARIANT = (
	"CCCCC[C@@H](/C=C/[C@@H]1[C@@H](CC(=O)[C@@H]1CCCCCCC(=O)O)O)O"
)


#============================================
def committed_molecule(smiles: str) -> tuple[object, object, str]:
	"""Commit one native SMILES molecule and retain its selected-root facts."""
	placement = ferrum_chem.validate_insertion_placement_v1(40.0, 200.0, 150.0)
	molecule = ferrum_chem.prepare_smiles_molecule_v1(smiles, placement)
	session = ferrum_chem.DocumentSession.load("<cdml xmlns='urn:ferrum:cdml'/>")
	operation = ferrum_chem.DocumentOperationV1.insert_molecule_v1(molecule)
	pending = session.prepare_session_operation_transition_v1(
		operation.transition_request_v1(0))
	committed = session.commit_session_operation_transition_v1(pending)
	molecule_id = committed.observation.projection.molecules[0].document_object_id
	return session, committed.observation, molecule_id


#============================================
def molecule_report(smiles: str) -> tuple[str, dict[str, object]]:
	"""Return the durable semantic report for one committed native molecule."""
	_, observation, molecule_id = committed_molecule(smiles)
	snapshot = observation.snapshot
	response = json.loads(ferrum_chem.execute_operation_v1(json.dumps({
		"schema": "ferrum-operation-request-v1",
		"request_id": "eicosanoid-mixed-stereo",
		"operation": {
			"kind": "document.molecule.report.v1",
			"snapshot": {
				"cdml": snapshot.cdml,
				"revision": snapshot.revision,
				"digest_hex": snapshot.digest,
			},
			"molecule_ids": [molecule_id],
		},
	})))
	record = response["outcome"]["report"]["records"][0]
	return snapshot.cdml, record["stereo_semantics"]


#============================================
def exported_smiles(observation: object, molecule_id: str) -> str:
	"""Export one selected root as canonical SMILES from an exact observation."""
	snapshot = observation.snapshot
	receipt = ferrum_chem.export_document_molecule(
		observation,
		snapshot.revision,
		snapshot.digest,
		molecule_id,
		ferrum_chem.DocumentMoleculeExportFormat.canonical_smiles,
	)
	return receipt.text


#============================================
def coordinated_observation(
		session: object, observation: object, molecule_id: str) -> object:
	"""Apply a native coordinate update to the exact committed molecule."""
	prepared = ferrum_chem.prepare_molecule_coordinates_v1(observation, molecule_id)
	return session.apply_molecule_coordinates_v1(
		observation.snapshot.revision, prepared).observation


#============================================
def mapped_observation(
		session: object, observation: object, molecule_id: str) -> object:
	"""Mirror the projected molecule, forcing every directed bond to switch face."""
	molecule = observation.projection.molecules[0]
	positions = tuple(
		(400.0 - atom.position.x, atom.position.y)
		for atom in molecule.atoms
	)
	prepared = ferrum_chem.prepare_mapped_coordinates_v1(
		observation, molecule_id, positions)
	return session.apply_molecule_coordinates_v1(
		observation.snapshot.revision, prepared).observation


#============================================
def native_stereo_facts(smiles: str) -> tuple[set[int], dict[int, str]]:
	"""Read source-indexed configured centers and E/Z facts from Ferrum's native parser."""
	molecule = ferrum_chem.parse_smiles(smiles)
	centers = {
		index
		for index, atom in enumerate(molecule.atoms)
		if atom.chirality in (
			ferrum_chem.SmilesAtomChiralityV1.tetrahedral_cw,
			ferrum_chem.SmilesAtomChiralityV1.tetrahedral_ccw,
		)
	}
	configurations = {}
	for index, bond in enumerate(molecule.bonds):
		if bond.stereo in (
			ferrum_chem.SmilesBondStereoV1.e,
			ferrum_chem.SmilesBondStereoV1.trans,
		):
			configurations[index] = "e"
		if bond.stereo in (
			ferrum_chem.SmilesBondStereoV1.z,
			ferrum_chem.SmilesBondStereoV1.cis,
		):
			configurations[index] = "z"
	return centers, configurations


#============================================
def configured_identity(smiles: str) -> str:
	"""Compare whole molecules, including stereo at each site, across atom reorderings."""
	return ferrum_chem.molecule_to_inchi(
		ferrum_chem.parse_smiles(smiles), ferrum_chem.InchiModeV1.standard
	)


#============================================
@pytest.mark.parametrize(("name", "smiles"), EICOSANOIDS)
def test_eicosanoid_preparation_retains_native_stereo(
		name: str, smiles: str) -> None:
	"""Each named lipid retains every native configured center and E/Z bond."""
	cdml, semantics = molecule_report(smiles)
	native_centers, native_configurations = native_stereo_facts(smiles)
	report_centers = {entry["center"] for entry in semantics["tetrahedral"]}
	report_configurations = {
		entry["bond_index"]: entry["configuration"]
		for entry in semantics["double_bonds"]
	}

	assert report_centers == native_centers, name
	assert report_configurations == native_configurations, name
	assert len(semantics["tetrahedral"]) == len(native_centers), name
	assert len(semantics["double_bonds"]) == len(native_configurations), name
	assert 'type="w1"' in cdml or 'type="h1"' in cdml, name


#============================================
def test_eicosanoid_tetrahedral_parity_does_not_change_alkene_configuration() -> None:
	"""Changing one tetrahedral center leaves the independent E/Z fact intact."""
	_, original = molecule_report(EICOSANOIDS[0][1])
	_, inverted = molecule_report(PGE1_TETRAHEDRAL_PARITY_VARIANT)

	assert original["tetrahedral"] != inverted["tetrahedral"]
	assert original["double_bonds"] == inverted["double_bonds"]


#============================================
@pytest.mark.parametrize(("name", "smiles"), EICOSANOIDS + (
	("trans", "C/C=C/C"), ("cis", "C/C=C\\C"), ("unspecified", "CC=CC"),
))
def test_canonical_smiles_round_trip_retains_stereo(
		name: str, smiles: str) -> None:
	"""Direct and coordinate-bearing CDML exports retain every E/Z configuration."""
	session, direct, molecule_id = committed_molecule(smiles)
	coordinate_bearing = coordinated_observation(session, direct, molecule_id)
	expected = configured_identity(smiles)

	for route, observation in (
			("direct", direct), ("coordinates", coordinate_bearing)):
		actual = configured_identity(exported_smiles(observation, molecule_id))
		assert actual == expected, f"{name} {route} export lost mixed stereochemistry"


#============================================
def test_mapped_coordinates_refresh_stereo_without_mutating_cdml_in_python() -> None:
	"""Mapped positions retain identity and receive native page-dependent stereo ink."""
	session, direct, molecule_id = committed_molecule(EICOSANOIDS[0][1])
	mapped = mapped_observation(session, direct, molecule_id)
	assert configured_identity(exported_smiles(mapped, molecule_id)) == configured_identity(
		EICOSANOIDS[0][1])
	assert mapped.snapshot.revision == direct.snapshot.revision + 1
	marks = ferrum_chem.DocumentBondPresentationV1
	original = direct.projection.molecules[0].bonds
	mirrored = mapped.projection.molecules[0].bonds
	changes = [
		(before.presentation, after.presentation)
		for before, after in zip(original, mirrored, strict=True)
		if before.presentation in (marks.solid_wedge, marks.hashed_wedge)
	]
	assert len(changes) == 4
	for before, after in changes:
		assert after == (marks.solid_wedge if before == marks.hashed_wedge else marks.hashed_wedge)


#============================================
def test_mapped_coordinates_reject_invalid_points_and_alkene_inversion() -> None:
	"""An exact mapped placement cannot omit positions, collapse or invert an E alkene."""
	_, direct, molecule_id = committed_molecule("C/C=C/C")
	prepare = ferrum_chem.prepare_mapped_coordinates_v1
	start = ((0, 1), (0, 0), (1, 0))
	with pytest.raises(ferrum_chem.MoleculeCoordinateError, match="names 3 atoms"):
		prepare(direct, molecule_id, start)
	for component in (True, float("nan")):
		with pytest.raises(ferrum_chem.OperationValidationError):
			prepare(direct, molecule_id, (*start, (1, component)))
	with pytest.raises(ferrum_chem.MoleculeCoordinateError, match="degenerate"):
		prepare(direct, molecule_id, (*start, (1, 0)))
	with pytest.raises(ferrum_chem.MoleculeCoordinateError, match="contradicts"):
		prepare(direct, molecule_id, (*start, (1, 1)))
	prepare(direct, molecule_id, (*start, (1, -1)))
