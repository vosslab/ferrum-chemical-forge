"""Render a same-scale teaching gallery of hormones and anabolic steroids."""

# Standard Library
import re
import html
import math
import pathlib
import dataclasses

# Third-party modules
import ferrum_chem
import lxml.etree
import rdkit.Chem

# Local modules
import gallery_artwork as art
import gallery_ink


WIDTH = 1920
PIXELS_PER_POINT = 3.0

# Five PubChem records outside the local teaching collection, pinned for offline capture.
EXTERNAL = {
	5754: {
		"CID": 5754,
		"Full name": "cortisol",
		"Molecular formula": "C21H30O5",
		"SMILES": "C[C@]12CCC(=O)C=C1CC[C@@H]3[C@@H]2[C@H](C[C@]4([C@H]3CC[C@@]4(C(=O)CO)O)C)O",
	},
	222786: {
		"CID": 222786,
		"Full name": "cortisone",
		"Molecular formula": "C21H28O5",
		"SMILES": "C[C@]12CCC(=O)C=C1CC[C@@H]3[C@@H]2C(=O)C[C@]4([C@H]3CC[C@@]4(C(=O)CO)O)C",
	},
	5743: {
		"CID": 5743,
		"Full name": "dexamethasone",
		"Molecular formula": "C22H29FO5",
		"SMILES": "C[C@@H]1C[C@H]2[C@@H]3CCC4=CC(=O)C=C[C@@]4([C@]3([C@H](C[C@@]2([C@]1(C(=O)CO)O)C)O)F)C",
	},
	6128: {
		"CID": 6128,
		"Full name": "androstenedione",
		"Molecular formula": "C19H26O2",
		"SMILES": "C[C@]12CCC(=O)C=C1CC[C@@H]3[C@@H]2CC[C@]4([C@H]3CCC4=O)C",
	},
	10635: {
		"CID": 10635,
		"Full name": "dihydrotestosterone",
		"Molecular formula": "C19H30O2",
		"SMILES": "C[C@]12CCC(=O)C[C@@H]1CC[C@@H]3[C@@H]2CC[C@]4([C@H]3CC[C@@H]4O)C",
	},
}

PLATES = {
	"steroids_origins": (5997, 5994, 5754, 222786, 6238, 5743),
	"steroids_estrogens": (5757, 5870),
	"steroids_androgens": (6128, 6013, 10635, 9904, 6010, 25015),
	"steroids_peds": (5995, 66359, 9677, 5878, 25249, 5281034),
}

CAPTIONS = {
	5997: "Eight-carbon side chain",
	5994: "Two-carbon side chain",
	6238: "Additional OH at C17",
	5754: "OH at C11",
	222786: "Carbonyl at C11",
	5743: "Fluorine at C9",
	5757: "Aromatic A ring, two OH",
	5870: "Aromatic A ring, one OH",
	6013: "OH at C17",
	6128: "Carbonyl at C17",
	10635: "Saturated C4-C5 bond",
	9904: "Missing C19 methyl",
	6010: "Additional methyl at C17",
	25015: "Double bonds at C9 and C11",
	5995: "C17 propionate ester",
	9677: "C17 decanoate ester",
	66359: "C17 acetate ester",
	5878: "Oxygen replaces C2",
	25249: "Fused pyrazole",
	5281034: "Hydroxymethylene at C2",
}


@dataclasses.dataclass(frozen=True)
class Steroid:
	"""One identity-checked Ferrum drawing ready for a comparable plate."""

	cid: int
	name: str
	formula: str
	caption: str
	svg: lxml.etree._Element
	left: float
	right: float
	top: float
	bottom: float


#============================================
def _bounds(document: lxml.etree._Element) -> tuple[float, float, float, float]:
	"""Return the admitted CDML bounds before a rigid plate move."""
	points = document.findall(".//{*}point")
	if not points:
		raise ValueError("Steroid did not retain coordinates")
	xs = [float(point.attrib["x"]) for point in points]
	ys = [float(point.attrib["y"]) for point in points]
	return min(xs), max(xs), min(ys), max(ys)


#============================================
def _steroid(record: dict) -> Steroid:
	"""Import and render one configured isomeric structure through Ferrum."""
	document = art.molecule(record)
	for atom in document.findall(".//{*}atom"):
		if atom.attrib.get("name") == "N" and atom.attrib.get("explicit_hydrogens") == "1":
			atom.set("hydrogens", "on")
	_orient_core(document, record["SMILES"])
	before = art.convert(record["SMILES"].encode("ascii"), "smiles", "inchi_standard")
	cdml = lxml.etree.tostring(document)
	after = art.convert(cdml, "cdml", "inchi_standard")
	if before != after:
		raise ValueError(f"CDML import changed PubChem CID {record['CID']}")
	# Read the 2D wedges independently of the stored CDML tetrahedral parities.
	block = art.convert(cdml, "cdml", "molblock_v2000").decode("ascii")
	drawn = rdkit.Chem.MolFromMolBlock(block)
	if drawn is None or rdkit.Chem.MolToInchi(drawn) != before.decode("ascii").strip():
		raise ValueError(f"Drawn stereochemistry changed PubChem CID {record['CID']}")
	svg = art.render(document)
	left, right, top, bottom = _bounds(document)
	name = "17-Hydroxyprogesterone" if record["CID"] == 6238 else record["Full name"].capitalize()
	return Steroid(
		record["CID"], name, record["Molecular formula"],
		CAPTIONS[record["CID"]], svg, left, right, top, bottom,
	)


#============================================
def _formula_label(x: float, y: float, value: str) -> str:
	"""Render formula digits as subscript without relying on missing font glyphs."""
	parts = []
	was_digit = False
	for segment in re.split(r"(\d+)", value):
		if not segment:
			continue
		if segment.isdigit():
			parts.append(f'<tspan dy="7" font-size="21">{segment}</tspan>')
			was_digit = True
		else:
			delta = ' dy="-7"' if was_digit else ""
			parts.append(f'<tspan{delta}>{html.escape(segment)}</tspan>')
			was_digit = False
	return (
		f'<text x="{x}" y="{y}" font-size="28" fill="{art.TEAL}" text-anchor="middle" '
		f'font-family="Atkinson Hyperlegible Next" font-weight="700">{"".join(parts)}</text>'
	)


#============================================
def _cell(steroid: Steroid, x: int, y: int, width: int, height: int) -> str:
	"""Center the molecule in the space between the formula and the comparison cue."""
	middle = x + width / 2
	drawing_x = middle - PIXELS_PER_POINT * (steroid.left + steroid.right) / 2
	drawing_y = y + (height + 60) / 2 - PIXELS_PER_POINT * (steroid.top + steroid.bottom) / 2
	return "".join((
		f'<rect x="{x + 10}" y="{y + 10}" width="{width - 20}" height="{height - 20}" '
		'fill="#f3f7fa" rx="18"/>',
		art.label(middle, y + 63, steroid.name, 44, anchor="middle"),
		_formula_label(middle, y + 105, steroid.formula),
		art.place(steroid.svg, drawing_x, drawing_y, PIXELS_PER_POINT),
		art.label(middle, y + height - 36, steroid.caption, 32, art.PURPLE, "middle"),
	))


#============================================
def _plate(path: pathlib.Path, rows: list[Steroid]) -> None:
	"""Give long esters more space without changing the bond scale."""
	parts = []
	y = 0
	margins = []
	for left, right in zip(rows[::2], rows[1::2], strict=True):
		height = round(PIXELS_PER_POINT * max(left.bottom - left.top, right.bottom - right.top)) + 266
		# Preserve equal columns unless a side chain needs the extra space.
		split = max(WIDTH // 2, round(PIXELS_PER_POINT * (left.right - left.left)) + 100)
		parts.append(_cell(left, 0, y, split, height))
		parts.append(_cell(right, split, y, WIDTH - split, height))
		margins.append((y, y + height, split))
		y += height
	ink = art.webp(path, WIDTH, y, parts)
	for top, bottom, split in margins:
		if ink[top:bottom, split - 10:split + 10].any() or ink[[top + 130, bottom - 80], :].any():
			raise ValueError(f"{path.name} chemical ink crossed into a caption or neighboring cell")


#============================================
def _junction_hydrogens(molecule: lxml.etree._Element, graph: rdkit.Chem.Mol) -> rdkit.Chem.Mol:
	"""Give a configured junction with three ring bonds a visible fourth ligand."""
	centers = {}
	for stereo in molecule.findall(".//{*}tetrahedral"):
		index = int(stereo.attrib["center"])
		atom = graph.GetAtomWithIdx(index)
		if "H" in stereo.attrib["ligands"].split(",") and all(b.IsInRing() for b in atom.GetBonds()):
			centers[index] = stereo
	if not centers:
		return graph
	atoms = molecule.findall("{*}atom")
	graph = rdkit.Chem.AddHs(graph, onlyOnAtoms=list(centers))
	for index in range(len(atoms), graph.GetNumAtoms()):
		parent, = graph.GetAtomWithIdx(index).GetNeighbors()
		center = parent.GetIdx()
		# Replace the implicit ligand in place to preserve tetrahedral parity.
		stereo = centers[center]
		stereo.set("ligands", stereo.attrib["ligands"].replace("H", str(index)))
		del atoms[center].attrib["explicit_hydrogens"]
		hydrogen = lxml.etree.Element(art.CDML + "atom", id=f"junction-h-{center}", name="H")
		lxml.etree.SubElement(hydrogen, art.CDML + "point", z="0")
		molecule.find("{*}bond").addprevious(hydrogen)
		bond = lxml.etree.Element(
			art.CDML + "bond", id=f"junction-bond-{center}", type="n1",
			start=atoms[center].attrib["id"], end=hydrogen.attrib["id"],
		)
		molecule.findall("{*}bond")[-1].addnext(bond)
	return graph


#============================================
def _sterol_chain(graph: rdkit.Chem.Mol, positions: list[complex], c17: int) -> None:
	"""Extend the eight-carbon sterol tail to the right above the D ring."""
	chain = rdkit.Chem.MolFromSmarts("[C;R]-[CH;!R](-[CH3])-[CH2]-[CH2]-[CH2]-[CH](-[CH3])-[CH3]")
	for start, c20, c21, c22, c23, c24, c25, c26, c27 in graph.GetSubstructMatches(chain):
		if start != c17:
			continue
		length = ferrum_chem.BOND_LENGTH_PT
		up = complex(math.sqrt(3) / 2, -0.5) * length
		down = up.conjugate()
		positions[c20] = positions[c17] - 1j * length
		positions[c21] = positions[c20] - down
		positions[c22] = positions[c20] + up
		positions[c23] = positions[c22] + down
		positions[c24] = positions[c23] + up
		positions[c25] = positions[c24] + down
		positions[c26] = positions[c25] + up
		positions[c27] = positions[c25] + 1j * length


#============================================
def _place_atoms(molecule: lxml.etree._Element, graph: rdkit.Chem.Mol, core: dict[int, int]) -> None:
	"""Place the A/B junction vertically with D at upper right."""
	atoms = molecule.findall("{*}atom")
	coords = [complex(*gallery_ink.atom_point_pt(a)) for a in atoms if a.get("name") != "H"]
	origin = coords[core[10]]
	axis = coords[core[5]] - origin
	positions = [(point - origin) * 1j * abs(axis) / axis for point in coords]
	if positions[core[13]].real < 0:
		positions = [-point.conjugate() for point in positions]
	positions.extend([0j] * (graph.GetNumAtoms() - len(positions)))
	# Project angular methyls, junction hydrogens and the C9 fluorine vertically.
	for site in (5, 8, 9, 10, 13, 14):
		center = core[site]
		for neighbor in graph.GetAtomWithIdx(center).GetNeighbors():
			if neighbor.GetIdx() in core.values():
				continue
			length = ferrum_chem.BOND_LENGTH_PT
			if neighbor.GetAtomicNum() == 1:
				length = ferrum_chem.COVALENT_H_BOND_LENGTH_PT
			direction = -1j if site in (8, 10, 13) else 1j
			positions[neighbor.GetIdx()] = positions[center] + direction * length
	_sterol_chain(graph, positions, core[17])
	conformer = rdkit.Chem.Conformer(len(atoms))
	conformer.Set3D(False)
	for index, (atom, position) in enumerate(zip(atoms, positions, strict=True)):
		if atom.attrib["name"] != graph.GetAtomWithIdx(index).GetSymbol():
			raise ValueError("Ferrum and RDKit disagree on steroid atom order")
		point = atom.find("{*}point")
		point.set("x", str(origin.real + position.real))
		point.set("y", str(origin.imag + position.imag))
		# CDML has a downward y axis. RDKit computes wedge directions with y up.
		conformer.SetAtomPosition(index, (position.real, -position.imag, 0.0))
	graph.AddConformer(conformer)


#============================================
def _orient_core(document: lxml.etree._Element, smiles: str) -> None:
	"""Match the steroid nucleus, place the junctions and label C11 and C17 oxygens."""
	molecule = document.find("{*}molecule")
	graph = rdkit.Chem.MolFromSmiles(smiles)
	# Connectivity alone covers aromatic A rings and the O at position 2 in oxandrolone.
	query = rdkit.Chem.MolFromSmarts("*1~*~*~*~*2~*~*~*3~*4~*~*~*~*~4~*~*~*~3~*~1~2")
	match, = graph.GetSubstructMatches(query)
	core = dict(zip((1, 2, 3, 4, 5, 6, 7, 8, 14, 15, 16, 17, 13, 12, 11, 9, 10), match, strict=True))
	graph = _junction_hydrogens(molecule, graph)
	_place_atoms(molecule, graph, core)
	atoms = molecule.findall("{*}atom")
	bonds = molecule.findall("{*}bond")
	indices = {a.attrib["id"]: i for i, a in enumerate(atoms)}
	lookup = {}
	for index, bond in enumerate(bonds):
		start, end = (indices[bond.attrib[key]] for key in ("start", "end"))
		lookup[start, end] = lookup[end, start] = index
		if graph.GetBondBetweenAtoms(start, end) is None:
			raise ValueError("Ferrum and RDKit disagree on steroid connectivity")
		for site, color in ((core[11], "#b13913"), (core[17], art.TEAL)):
			if site in (start, end):
				other = atoms[end if start == site else start]
				if other.attrib["name"] == "O":
					bond.set("color", color)
					lxml.etree.SubElement(other, art.CDML + "font", color=color)
	# Keep the perimeter continuous. Transfer ring wedges to the fourth ligand,
	# recomputing the sense from the final projection even for unchanged endpoints.
	directions = rdkit.Chem.BondDir
	styles = {directions.BEGINWEDGE: "w1", directions.BEGINDASH: "h1"}
	for mark in molecule.findall(".//{*}tetrahedralDirectedBond"):
		center, end = (int(mark.attrib[key]) for key in ("start", "end"))
		arm = graph.GetBondBetweenAtoms(center, end)
		if arm.IsInRing():
			bonds[int(mark.attrib["bondIndex"])].set("type", "n1")
			arm, = [b for b in graph.GetAtomWithIdx(center).GetBonds() if not b.IsInRing()]
			end = arm.GetOtherAtomIdx(center)
		rdkit.Chem.WedgeBond(arm, center, graph.GetConformer())
		style = styles[arm.GetBondDir()]
		index = lookup[center, end]
		bonds[index].attrib.update({
			"start": atoms[center].attrib["id"], "end": atoms[end].attrib["id"], "type": style,
		})
		mark.attrib.update({"bondIndex": str(index), "end": str(end), "presentation": style})


#============================================
def capture(records: dict[int, dict], staging: pathlib.Path) -> list[str]:
	"""Render all plates and return the linked identity table rows."""
	records = {**EXTERNAL, **records}
	ids = tuple(dict.fromkeys(cid for plate in PLATES.values() for cid in plate))
	missing = [str(cid) for cid in ids if cid not in records]
	if missing:
		raise ValueError(f"Missing steroid source records: {', '.join(missing)}")
	steroids = {cid: _steroid(records[cid]) for cid in ids}
	for name, ids in PLATES.items():
		_plate(staging / f"{name}.webp", [steroids[cid] for cid in ids])
	return [
		f"| [{steroid.name}](https://pubchem.ncbi.nlm.nih.gov/compound/{steroid.cid}) | "
		f"{steroid.formula} | {steroid.caption} |"
		for steroid in sorted(steroids.values(), key=lambda item: item.name)
	]
