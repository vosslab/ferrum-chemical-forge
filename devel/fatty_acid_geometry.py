"""Arrange unbranched acid chains on a common scale without changing E/Z chemistry."""

# Standard Library
import dataclasses
import math
import pathlib
import sys

# Third-party modules
import lxml.etree
import ferrum_chem

# Local modules
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "tests/e2e"))
import stereo_geometry

HEAD = (70.0, 180.0)


@dataclasses.dataclass(frozen=True)
class Chain:
	"""Double bonds in order from the acid carbon, with their native bond IDs."""

	carbons: int
	delta: tuple[int, ...]
	geometry: tuple[str, ...]
	alkene_ids: tuple[str, ...]


#============================================
def _chain(
		atoms: list[lxml.etree._Element], bonds: list[lxml.etree._Element], edges: list[tuple[int, int]],
		) -> tuple[list[int], list[int], int, int]:
	"""Walk from the carbonyl carbon to the methyl end in either SMILES orientation."""
	neighbors = [dict() for _ in atoms]
	for index, (a, b) in enumerate(edges):
		neighbors[a][b] = neighbors[b][a] = index
	if any(atom.attrib.get("charge", "0") != "0" for atom in atoms):
		raise ValueError("Expected a neutral acid")
	oxygens = {}
	for i, atom in enumerate(atoms):
		if atom.attrib["name"] == "O":
			neighbor, = neighbors[i]
			bond_type = bonds[neighbors[i][neighbor]].attrib["type"]
			oxygens[bond_type] = (i, neighbor)
		elif atom.attrib["name"] != "C":
			raise ValueError("Expected a chain of carbon atoms")
	oh, head = oxygens["n1"]
	carbonyl, partner = oxygens["n2"]
	if head != partner or len(neighbors[head]) != 3:
		raise ValueError("Expected a single COOH group")
	path = [head]
	indices = []
	while True:
		atom = path[-1]
		options = neighbors[atom].keys() - {oh, carbonyl, *path}
		if not options:
			break
		if len(options) != 1:
			raise ValueError("Expected an unbranched fatty acid")
		next_carbon, = options
		indices.append(neighbors[atom][next_carbon])
		path.append(next_carbon)
	if len(path) != len(atoms) - 2 or len(edges) != len(atoms) - 1:
		raise ValueError("Expected one acyclic chain")
	return path, indices, oh, carbonyl


#============================================
def lay_out(document: lxml.etree._Element) -> Chain:
	"""Assign a comparable extended conformation, then verify its drawn ligand positions."""
	molecule, = document.findall("{*}molecule")
	atoms = molecule.findall("{*}atom")
	bonds = molecule.findall("{*}bond")
	path, indices, oh, carbonyl = _chain(atoms, bonds, stereo_geometry.document_bonds(document))
	stereo = {
		int(item.attrib["bondIndex"]): item.attrib["configuration"]
		for item in molecule.findall("{*}stereoSemantics/{*}doubleBond")
	}
	alkenes = {i: bond for i, bond in enumerate(indices, 1) if bonds[bond].attrib["type"] == "n2"}
	if set(alkenes.values()) != set(stereo) or not set(stereo.values()) <= {"Z", "E"}:
		raise ValueError("Each carbon-carbon double bond needs a defined E/Z configuration")
	x, y = HEAD
	bond_length = ferrum_chem.BOND_LENGTH_PT
	points = {
		path[0]: HEAD,
		oh: (x - bond_length * math.cos(math.pi / 6), y + bond_length / 2),
		carbonyl: (x, y - bond_length),
	}
	# The usual zigzag expresses trans geometry. A cis pair turns in the same
	# direction twice, so the bond following C=C runs vertically for one step.
	for i, atom in enumerate(path[1:], 1):
		angle = 30 if i % 2 else -30
		if i - 1 in alkenes and stereo[alkenes[i - 1]] == "Z":
			angle *= -3
		x += bond_length * math.cos(math.radians(angle))
		y += bond_length * math.sin(math.radians(angle))
		points[atom] = (x, y)
	for index, (x, y) in points.items():
		point = atoms[index].find("{*}point")
		point.attrib.update({"x": str(x), "y": str(y)})
	stereo_geometry.require_page_fit(document, "fatty acid")
	stereo_geometry.require_double_bond_geometry(document, stereo, "fatty acid")
	chain = Chain(
		len(path), tuple(alkenes), tuple(stereo[i] for i in alkenes.values()),
		tuple(bonds[i].attrib["id"] for i in alkenes.values()),
	)
	return chain
