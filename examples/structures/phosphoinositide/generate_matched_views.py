"""Generate aligned PIP2, DAG, and IP3 CDML from verified SMILES sources."""

# Standard Library
import argparse
import math
import pathlib
import xml.etree.ElementTree

# PIP3 modules
import defusedxml.ElementTree
import yaml

# Local modules
import ferrum_chem


CDML_NAMESPACE = "urn:ferrum:cdml"
OBJECT_NAMESPACE = "urn:ferrum:document-object:v1"
POINT_TAG = f"{{{CDML_NAMESPACE}}}point"
MOLECULE_TAG = f"{{{CDML_NAMESPACE}}}molecule"
ATOM_TAG = f"{{{CDML_NAMESPACE}}}atom"
BOND_TAG = f"{{{CDML_NAMESPACE}}}bond"
STEREO_TAG = f"{{{CDML_NAMESPACE}}}stereoSemantics"
TETRAHEDRAL_TAG = f"{{{CDML_NAMESPACE}}}tetrahedral"

xml.etree.ElementTree.register_namespace("", CDML_NAMESPACE)
xml.etree.ElementTree.register_namespace("ferrum-object", OBJECT_NAMESPACE)


# ============================================
def parse_args() -> argparse.Namespace:
	"""Parse source and output paths for one deterministic example generation."""
	parser = argparse.ArgumentParser(description=__doc__)
	parser.add_argument("--output-dir", required=True, type=pathlib.Path)
	return parser.parse_args()


# ============================================
def source_data() -> dict:
	"""Read the authored verified molecule records beside this generator."""
	path = pathlib.Path(__file__).with_name("source.yaml")
	value = yaml.safe_load(path.read_text(encoding="utf-8"))
	if type(value) is not dict:
		raise ValueError("phosphoinositide source must be a mapping")
	return value


# ============================================
def insert_smiles(
		smiles: str, bond_length: float, x: float, y: float, page_mm: tuple[float, float],
	) -> str:
	"""Prepare one configured molecule through Ferrum's public native boundary."""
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
	return result.observation.snapshot.cdml


# ============================================
def atom_points(document: str) -> list[tuple[float, float]]:
	"""Require every generated atom to retain a finite placed coordinate."""
	root = defusedxml.ElementTree.fromstring(document, forbid_dtd=True)
	molecule = root.find(MOLECULE_TAG)
	if molecule is None:
		raise ValueError("Ferrum did not create a molecule")
	points = []
	for atom in molecule.findall(ATOM_TAG):
		point = atom.find(POINT_TAG)
		if point is None:
			raise ValueError("Ferrum generated an atom without a point")
		points.append((float(point.attrib["x"]), float(point.attrib["y"])))
	return points


# ============================================
def assert_native_graph(document: str, expected: dict) -> None:
	"""Reject a native result whose graph or stereochemical facts changed."""
	root = defusedxml.ElementTree.fromstring(document, forbid_dtd=True)
	molecule = root.find(MOLECULE_TAG)
	if molecule is None:
		raise ValueError("Ferrum did not create a molecule")
	counts = {
		"atoms": len(molecule.findall(ATOM_TAG)),
		"bonds": len(molecule.findall(BOND_TAG)),
		"tetrahedral_centers": len(molecule.findall(f"{STEREO_TAG}/{TETRAHEDRAL_TAG}")),
	}
	if counts != expected:
		raise ValueError(f"native graph facts changed: {counts!r}")
	atom_points(document)


# ============================================
def stereo_semantics(document: str) -> tuple[str, ...]:
	"""Return the authored stereo records, independent of displayed geometry."""
	root = defusedxml.ElementTree.fromstring(document, forbid_dtd=True)
	molecule = root.find(MOLECULE_TAG)
	if molecule is None:
		raise ValueError("Ferrum did not create a molecule")
	return tuple(
		xml.etree.ElementTree.tostring(record, encoding="unicode")
		for record in molecule.findall(STEREO_TAG)
	)


# ============================================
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


# ============================================
def align_to_parent(
		document: str, parent: str, alignment: list[list[int]],
	) -> str:
	"""Rigidly align two mapped atoms without reflecting source chirality."""
	child = atom_points(document)
	parent_points = atom_points(parent)
	if len(alignment) != 2 or any(len(pair) != 2 for pair in alignment):
		raise ValueError("a matched view needs two ordered child-parent pairs")
	(c0_index, p0_index), (c1_index, p1_index) = alignment
	c0, c1 = child[c0_index], child[c1_index]
	p0, p1 = parent_points[p0_index], parent_points[p1_index]
	cx, cy = c1[0] - c0[0], c1[1] - c0[1]
	px, py = p1[0] - p0[0], p1[1] - p0[1]
	child_length = math.hypot(cx, cy)
	parent_length = math.hypot(px, py)
	if not math.isclose(child_length, parent_length, rel_tol=0.0, abs_tol=1e-6):
		raise ValueError("matched landmarks have incompatible native bond lengths")
	cosine = (cx * px + cy * py) / (child_length * parent_length)
	sine = (cx * py - cy * px) / (child_length * parent_length)
	root = defusedxml.ElementTree.fromstring(document, forbid_dtd=True)
	for point in root.findall(f".//{POINT_TAG}"):
		x = float(point.attrib["x"]) - c0[0]
		y = float(point.attrib["y"]) - c0[1]
		point.attrib["x"] = str(p0[0] + cosine * x - sine * y)
		point.attrib["y"] = str(p0[1] + sine * x + cosine * y)
	return xml.etree.ElementTree.tostring(root, encoding="unicode")


# ============================================
def copy_mapped_parent_geometry(
		document: str, parent: str, pairs: list[tuple[int, int]],
	) -> str:
	"""Copy every shared parent point and wedge/hash direction by reaction map."""
	child_root = defusedxml.ElementTree.fromstring(document, forbid_dtd=True)
	parent_root = defusedxml.ElementTree.fromstring(parent, forbid_dtd=True)
	child_molecule = child_root.find(MOLECULE_TAG)
	parent_molecule = parent_root.find(MOLECULE_TAG)
	if child_molecule is None or parent_molecule is None:
		raise ValueError("Ferrum did not create a molecule")
	child_atoms = child_molecule.findall(ATOM_TAG)
	parent_atoms = parent_molecule.findall(ATOM_TAG)
	if len({child for child, _ in pairs}) != len(pairs):
		raise ValueError("child correspondence indices must be unique")
	if len({parent for _, parent in pairs}) != len(pairs):
		raise ValueError("parent correspondence indices must be unique")
	child_by_parent = {parent_index: child_index for child_index, parent_index in pairs}
	for child_index, parent_index in pairs:
		child_atom = child_atoms[child_index]
		parent_atom = parent_atoms[parent_index]
		if child_atom.attrib["name"] != parent_atom.attrib["name"]:
			raise ValueError("mapped atoms have incompatible elements")
		child_point = child_atom.find(POINT_TAG)
		parent_point = parent_atom.find(POINT_TAG)
		if child_point is None or parent_point is None:
			raise ValueError("mapped atom lacks a coordinate")
		child_point.attrib.update(parent_point.attrib)
	child_bonds = child_molecule.findall(BOND_TAG)
	parent_bonds = parent_molecule.findall(BOND_TAG)
	child_index_by_id = {atom.attrib["id"]: index for index, atom in enumerate(child_atoms)}
	parent_index_by_id = {atom.attrib["id"]: index for index, atom in enumerate(parent_atoms)}
	child_by_edge = {
		frozenset((child_index_by_id[bond.attrib["start"]], child_index_by_id[bond.attrib["end"]])): bond
		for bond in child_bonds
	}
	for parent_bond in parent_bonds:
		parent_start = parent_index_by_id[parent_bond.attrib["start"]]
		parent_end = parent_index_by_id[parent_bond.attrib["end"]]
		if parent_start not in child_by_parent or parent_end not in child_by_parent:
			continue
		child_bond = child_by_edge.get(
			frozenset((child_by_parent[parent_start], child_by_parent[parent_end]))
		)
		if child_bond is None:
			raise ValueError(
				f"mapped parent bond {parent_start}-{parent_end} is absent from product"
			)
		if parent_bond.attrib["type"] in {"w1", "h1"}:
			child_bond.attrib["type"] = parent_bond.attrib["type"]
		elif child_bond.attrib["type"] in {"w1", "h1"}:
			child_bond.attrib["type"] = "n1"
	return xml.etree.ElementTree.tostring(child_root, encoding="unicode")


# ============================================
def assert_mapped_geometry(
		document: str, parent: str, pairs: list[tuple[int, int]],
	) -> None:
	"""Require all retained product points to overlay their mapped parent points."""
	child = atom_points(document)
	parent_points = atom_points(parent)
	for child_index, parent_index in pairs:
		if not (
				math.isclose(child[child_index][0], parent_points[parent_index][0], abs_tol=1e-6)
				and math.isclose(child[child_index][1], parent_points[parent_index][1], abs_tol=1e-6)
		):
			raise ValueError("mapped product atom did not retain its parent coordinate")


# ============================================
def assert_mapped_bond_presentation(
		document: str, parent: str, pairs: list[tuple[int, int]],
	) -> None:
	"""Require copied wedge/hash directions for every retained mapped bond."""
	child_root = defusedxml.ElementTree.fromstring(document, forbid_dtd=True)
	parent_root = defusedxml.ElementTree.fromstring(parent, forbid_dtd=True)
	child_molecule = child_root.find(MOLECULE_TAG)
	parent_molecule = parent_root.find(MOLECULE_TAG)
	if child_molecule is None or parent_molecule is None:
		raise ValueError("Ferrum did not create a molecule")
	child_atoms = child_molecule.findall(ATOM_TAG)
	parent_atoms = parent_molecule.findall(ATOM_TAG)
	child_by_parent = {parent_index: child_index for child_index, parent_index in pairs}
	child_index_by_id = {atom.attrib["id"]: index for index, atom in enumerate(child_atoms)}
	parent_index_by_id = {atom.attrib["id"]: index for index, atom in enumerate(parent_atoms)}
	child_by_edge = {
		frozenset((child_index_by_id[bond.attrib["start"]], child_index_by_id[bond.attrib["end"]])): bond
		for bond in child_molecule.findall(BOND_TAG)
	}
	for parent_bond in parent_molecule.findall(BOND_TAG):
		parent_start = parent_index_by_id[parent_bond.attrib["start"]]
		parent_end = parent_index_by_id[parent_bond.attrib["end"]]
		if parent_start not in child_by_parent or parent_end not in child_by_parent:
			continue
		child_bond = child_by_edge[
			frozenset((child_by_parent[parent_start], child_by_parent[parent_end]))
		]
		if parent_bond.attrib["type"] in {"w1", "h1"} and (
				child_bond.attrib["type"] != parent_bond.attrib["type"]
		):
			raise ValueError("mapped wedge/hash direction changed")


# ============================================
def assert_no_nonbonded_crowding(document: str, bond_length: float) -> None:
	"""Reject overlapping nonbonded atom centers at the selected drawing scale."""
	root = defusedxml.ElementTree.fromstring(document, forbid_dtd=True)
	molecule = root.find(MOLECULE_TAG)
	if molecule is None:
		raise ValueError("Ferrum did not create a molecule")
	atoms = molecule.findall(ATOM_TAG)
	index_by_id = {atom.attrib["id"]: index for index, atom in enumerate(atoms)}
	bonded = {
		frozenset((index_by_id[bond.attrib["start"]], index_by_id[bond.attrib["end"]]))
		for bond in molecule.findall(BOND_TAG)
	}
	points = atom_points(document)
	minimum = bond_length * 0.5
	for first, point in enumerate(points):
		for second in range(first + 1, len(points)):
			if frozenset((first, second)) in bonded:
				continue
			if math.dist(point, points[second]) < minimum:
				raise ValueError("nonbonded atom centers are too crowded to label clearly")


# ============================================
def assert_page_fit(document: str, page_mm: tuple[float, float], margin: float) -> None:
	"""Require a visible margin around a fixed-scale lecture illustration."""
	width = page_mm[0] * 72.0 / 25.4
	height = page_mm[1] * 72.0 / 25.4
	for x, y in atom_points(document):
		if not (margin <= x <= width - margin and margin <= y <= height - margin):
			raise ValueError("mapped lecture illustration would clip at its page boundary")


# ============================================
def main() -> int:
	"""Generate one stable native CDML source for each cleavage participant."""
	args = parse_args()
	data = source_data()
	placement = data["placement"]
	bond_length = float(placement["bond_length"])
	x, y = (float(value) for value in placement["anchor"])
	page_mm = tuple(float(value) for value in data["page_mm"])
	if len(page_mm) != 2 or any(value <= 0 for value in page_mm):
		raise ValueError("page_mm must give two positive dimensions")
	args.output_dir.mkdir(parents=True, exist_ok=True)
	documents = {}
	for identifier, record in data["structures"].items():
		document = insert_smiles(record["smiles"], bond_length, x, y, page_mm)
		assert_native_graph(document, record["expected"])
		documents[identifier] = document
	semantics = {identifier: stereo_semantics(document) for identifier, document in documents.items()}
	parent = documents["pip2_18_0_20_4"]
	correspondences = {
		identifier: expand_pairs(record["pairs"])
		for identifier, record in data["correspondences"].items()
	}
	documents["dag_18_0_20_4"] = align_to_parent(
		documents["dag_18_0_20_4"], parent,
		data["correspondences"]["dag_18_0_20_4"]["alignment"],
	)
	documents["ip3_145"] = align_to_parent(
		documents["ip3_145"], parent,
		data["correspondences"]["ip3_145"]["alignment"],
	)
	for identifier, pairs in correspondences.items():
		documents[identifier] = copy_mapped_parent_geometry(documents[identifier], parent, pairs)
		assert_mapped_geometry(documents[identifier], parent, pairs)
		assert_mapped_bond_presentation(documents[identifier], parent, pairs)
	for identifier, record in data["structures"].items():
		assert_native_graph(documents[identifier], record["expected"])
		if stereo_semantics(documents[identifier]) != semantics[identifier]:
			raise ValueError("mapped geometry altered stereochemical semantics")
		assert_no_nonbonded_crowding(documents[identifier], bond_length)
		assert_page_fit(documents[identifier], page_mm, bond_length)
	for identifier, document in documents.items():
		(args.output_dir / f"{identifier}.cdml").write_text(document, encoding="utf-8")
	return 0


# ============================================
if __name__ == "__main__":
	raise SystemExit(main())
