"""Generate aligned PIP2, DAG, and IP3 CDML from verified SMILES sources."""

# Standard Library
import argparse
import math
import pathlib

# PIP3 modules
import yaml

# Local modules
import ferrum_chem


#============================================
def parse_args() -> argparse.Namespace:
	"""Parse source and output paths for one deterministic example generation."""
	parser = argparse.ArgumentParser(description=__doc__)
	parser.add_argument("--output-dir", required=True, type=pathlib.Path)
	return parser.parse_args()


#============================================
def source_data() -> dict:
	"""Read the authored verified molecule records beside this generator."""
	path = pathlib.Path(__file__).with_name("source.yaml")
	value = yaml.safe_load(path.read_text(encoding="utf-8"))
	if type(value) is not dict:
		raise ValueError("phosphoinositide source must be a mapping")
	return value


#============================================
def pubchem_reference_smiles(record: dict) -> str:
	"""Return the named PubChem parent without changing the depicted charge state."""
	protonation = record["reference_protonation"]
	if protonation == "as_authored":
		reference = record["smiles"]
	elif protonation == "neutral":
		# PubChem identifies the neutral acid while this illustration depicts PIP2(5-).
		reference = record["smiles"].replace("[O-]", "O")
	else:
		raise ValueError(f"unknown PubChem protonation state: {protonation}")
	return reference


#============================================
def assert_pubchem_identity(record: dict) -> None:
	"""Reject a source whose connectivity or configured centers differ from PubChem."""
	reference = pubchem_reference_smiles(record)
	molecule = ferrum_chem.parse_smiles(reference)
	inchi = ferrum_chem.molecule_to_inchi(molecule, ferrum_chem.InchiModeV1.standard)
	key = ferrum_chem.inchi_to_inchi_key(inchi)
	if key != record["pubchem_inchi_key"]:
		raise ValueError(
			f"PubChem CID {record['pubchem_cid']} identity differs: {key}"
		)


#============================================
def insert_smiles(
		smiles: str, bond_length: float, x: float, y: float, page_mm: tuple[float, float],
		) -> tuple[ferrum_chem.DocumentSession, ferrum_chem.SessionDocumentObservationV1]:
	"""Keep the committed observation so that the coordinate update targets this exact molecule."""
	placement = ferrum_chem.validate_insertion_placement_v1(bond_length, x, y)
	molecule = ferrum_chem.prepare_smiles_molecule_v1(smiles, placement)
	width_mm, height_mm = page_mm
	document = (
		'<cdml xmlns="urn:ferrum:cdml"><paper type="custom" '
		f'orientation="portrait" size_x="{width_mm}" size_y="{height_mm}"/></cdml>'
	)
	session = ferrum_chem.DocumentSession.load(document)
	operation = ferrum_chem.DocumentOperationV1.insert_molecule_v1(molecule)
	result = session.apply_document_operation_v1(0, operation)
	return session, result.observation


#============================================
def checked_molecule(
		observation: ferrum_chem.SessionDocumentObservationV1, record: dict,
		) -> ferrum_chem.MoleculeProjectionV1:
	"""Verify the actual document identity, including protonation and every configured center."""
	molecule, = observation.projection.molecules
	expected = record["expected"]
	if len(molecule.atoms) != expected["atoms"] or len(molecule.bonds) != expected["bonds"]:
		raise ValueError(f"{record['name']} graph size changed")
	charge = sum(atom.formal_charge for atom in molecule.atoms if atom.formal_charge is not None)
	if charge != record["depicted_net_charge"]:
		raise ValueError(f"{record['name']} net charge changed to {charge}")
	source = ferrum_chem.parse_smiles(record["smiles"])
	chirality = ferrum_chem.SmilesAtomChiralityV1
	centers = sum(atom.chirality in (chirality.tetrahedral_cw, chirality.tetrahedral_ccw) for atom in source.atoms)
	if centers != expected["tetrahedral_centers"]:
		raise ValueError(f"{record['name']} tetrahedral center count changed")
	identity = ferrum_chem.molecule_to_inchi(source, ferrum_chem.InchiModeV1.standard)
	snapshot = observation.snapshot
	export = ferrum_chem.export_document_molecule(
		observation, snapshot.revision, snapshot.digest, molecule.document_object_id,
		ferrum_chem.DocumentMoleculeExportFormat.inchi_standard,
	)
	if export.text.strip() != identity:
		raise ValueError(f"{record['name']} configured identity changed")
	return molecule


#============================================
def atom_points(molecule: ferrum_chem.MoleculeProjectionV1) -> tuple[tuple[float, float], ...]:
	"""Read page points in the same atom order used by the native coordinate API."""
	points = tuple((atom.position.x, atom.position.y) for atom in molecule.atoms)
	return points


#============================================
def bond_pairs(molecule: ferrum_chem.MoleculeProjectionV1) -> set[frozenset[int]]:
	"""Index each bond using the atom IDs from this projection."""
	indices = {atom.document_object_id: index for index, atom in enumerate(molecule.atoms)}
	edges = {
		frozenset((indices[bond.start.document_object_id], indices[bond.end.document_object_id]))
		for bond in molecule.bonds
	}
	return edges


#============================================
def expand_pairs(specification: list[dict | list[int]]) -> list[tuple[int, int]]:
	"""Expand explicit atom pairs and compact contiguous reaction-map ranges."""
	pairs = []
	for entry in specification:
		if type(entry) is list and len(entry) == 2:
			pairs.append((entry[0], entry[1]))
			continue
		if type(entry) is dict:
			child_start = entry["child_start"]
			parent_start = entry["parent_start"]
			count = entry["count"]
			pairs.extend((child_start + index, parent_start + index) for index in range(count))
			continue
		raise ValueError("correspondence must be one pair or one contiguous range")
	return pairs


#============================================
def mapped_points(
		product: ferrum_chem.MoleculeProjectionV1, parent: ferrum_chem.MoleculeProjectionV1,
		pairs: list[tuple[int, int]],
		) -> tuple[tuple[float, float], ...]:
	"""Check the complete product correspondence before transferring any geometry."""
	if sorted(child for child, _ in pairs) != list(range(len(product.atoms))):
		raise ValueError("each product atom must be mapped once")
	targets = dict(pairs)
	retained = set(targets.values())
	if len(retained) != len(pairs) or not retained.issubset(range(len(parent.atoms))):
		raise ValueError("mapped parent atoms must be distinct and in range")
	for child, source in pairs:
		if product.atoms[child].element != parent.atoms[source].element:
			raise ValueError("mapped atoms have incompatible elements")
	projected = {frozenset(targets[index] for index in edge) for edge in bond_pairs(product)}
	if projected != {edge for edge in bond_pairs(parent) if edge <= retained}:
		raise ValueError("product bonds do not match the retained parent graph")
	points = atom_points(parent)
	ordered = tuple(points[targets[index]] for index in range(len(product.atoms)))
	return ordered


#============================================
def check_layout(
		molecule: ferrum_chem.MoleculeProjectionV1, page_mm: tuple[float, float], bond_length: float,
		) -> None:
	"""Keep labels on the page and separate nonbonded atoms at the requested scale."""
	width, height = (dimension * ferrum_chem.POINTS_PER_MILLIMETRE for dimension in page_mm)
	points = atom_points(molecule)
	bonded = bond_pairs(molecule)
	for first, (x, y) in enumerate(points):
		if not (bond_length <= x <= width - bond_length and bond_length <= y <= height - bond_length):
			raise ValueError("mapped illustration would clip at its page boundary")
		for second in range(first + 1, len(points)):
			if frozenset((first, second)) in bonded:
				continue
			if math.dist(points[first], points[second]) < bond_length / 2:
				raise ValueError("nonbonded atom centers are too crowded to label clearly")


#============================================
def generate_documents(data: dict) -> dict[str, str]:
	"""Generate matched views with Ferrum in charge of chemistry, placement and stereobond ink."""
	placement = data["placement"]
	bond_length = float(placement.get("bond_length", ferrum_chem.BOND_LENGTH_PT))
	x, y = (float(value) for value in placement["anchor"])
	page_mm = tuple(float(value) for value in data["page_mm"])
	if len(page_mm) != 2 or any(value <= 0 for value in page_mm):
		raise ValueError("page_mm must give two positive dimensions")
	structures = data["structures"]
	maps = data["correspondences"]
	parent_id = "pip2_18_0_20_4"
	if set(maps) != set(structures) - {parent_id}:
		raise ValueError("every cleavage product needs a correspondence")
	for record in structures.values():
		assert_pubchem_identity(record)
	record = structures[parent_id]
	_, observation = insert_smiles(record["smiles"], bond_length, x, y, page_mm)
	parent = checked_molecule(observation, record)
	check_layout(parent, page_mm, bond_length)
	documents = {parent_id: observation.snapshot.cdml}
	for identifier, correspondence in maps.items():
		record = structures[identifier]
		session, observation = insert_smiles(record["smiles"], bond_length, x, y, page_mm)
		product = checked_molecule(observation, record)
		targets = mapped_points(product, parent, expand_pairs(correspondence["pairs"]))
		update = ferrum_chem.prepare_mapped_coordinates_v1(observation, product.document_object_id, targets)
		applied = session.apply_molecule_coordinates_v1(observation.snapshot.revision, update)
		matched = checked_molecule(applied.observation, record)
		for actual, target in zip(atom_points(matched), targets, strict=True):
			if math.dist(actual, target) > 1e-6:
				raise ValueError(f"{identifier} lost a mapped parent position")
		check_layout(matched, page_mm, bond_length)
		documents[identifier] = applied.observation.snapshot.cdml
	return documents


#============================================
def main() -> int:
	"""Generate one stable native CDML source for each cleavage participant."""
	args = parse_args()
	documents = generate_documents(source_data())
	args.output_dir.mkdir(parents=True, exist_ok=True)
	for identifier, document in documents.items():
		(args.output_dir / f"{identifier}.cdml").write_text(document, encoding="utf-8")
	return 0


#============================================
if __name__ == "__main__":
	raise SystemExit(main())
