"""Draw mixed sheets and their two limiting arrangements with real tetraglycine strands."""

# Standard Library
import copy
import math
import pathlib

# Third-party modules
import lxml.etree
import numpy
import ferrum_chem

# Local modules
import gallery_artwork as art

# The zigzag advances along the strand at 30 degrees to its centerline.
STEP = ferrum_chem.BOND_LENGTH_PT / 2 * math.sqrt(3)
BACKBONE_HALF_RISE = ferrum_chem.BOND_LENGTH_PT / 4
O_OFFSET = BACKBONE_HALF_RISE + ferrum_chem.BOND_LENGTH_PT
H_OFFSET = BACKBONE_HALF_RISE + ferrum_chem.COVALENT_H_BOND_LENGTH_PT
# Facing H and O extend toward each other from adjacent strand centerlines.
PITCH = O_OFFSET + H_OFFSET + ferrum_chem.HYDROGEN_BOND_CONTACT_PT
ORIGIN = 60
SHEETS = {
	"mixed": (1, 1, -1),
	"parallel": (1, 1),
	"antiparallel": (1, -1),
	"four_strands": (1, -1, -1, 1),
}


#============================================
def _residues(mol: lxml.etree._Element) -> list[tuple]:
	"""Walk from the free amino end to the carboxyl end, independent of SMILES order."""
	atoms = {atom.attrib["id"]: atom for atom in mol.findall("{*}atom")}
	neighbors = {key: {} for key in atoms}
	for bond in mol.findall("{*}bond"):
		a, b = bond.attrib["start"], bond.attrib["end"]
		neighbors[a][b] = neighbors[b][a] = bond.attrib["type"]
	nitrogen, = (key for key in atoms if atoms[key].attrib["name"] == "N" and len(neighbors[key]) == 1)
	residues = []
	previous = None
	for index in range(4):
		alpha, = neighbors[nitrogen].keys() - {previous}
		carbon, = neighbors[alpha].keys() - {nitrogen}
		oxygen, = (key for key, order in neighbors[carbon].items() if order == "n2")
		following, = neighbors[carbon].keys() - {alpha, oxygen}
		residue = tuple(atoms[key] for key in (nitrogen, alpha, carbon, oxygen, following))
		expected = "NCCOO" if index == 3 else "NCCON"
		if "".join(atom.attrib["name"] for atom in residue) != expected:
			raise ValueError("Expected the neutral tetraglycine backbone")
		residues.append(residue)
		previous, nitrogen = carbon, following
	return residues


#============================================
def _place(atom: lxml.etree._Element, x: float, y: float) -> None:
	"""Give an existing graph atom its teaching projection."""
	point = atom.find("{*}point")
	point.set("x", str(x))
	point.set("y", str(y))


#============================================
def _strand(
		source: lxml.etree._Element, row: int, direction: int,
		) -> tuple[lxml.etree._Element, dict]:
	"""Arrange one chain and expose the three amide hydrogens as bonded atoms."""
	mol = copy.deepcopy(source)
	# Each copy has independent XML IDs and receives fresh document IDs on import.
	for node in mol.iter():
		node.attrib.pop("{urn:ferrum:document-object:v1}id", None)
		for key in ("id", "start", "end"):
			if key in node.attrib:
				node.set(key, f"s{row}-{node.attrib[key]}")
	sites = {}
	for i, (nitrogen, alpha, carbon, oxygen, following) in enumerate(_residues(mol)):
		# Inverting x swaps the chain direction. Keep each peptide group's face fixed.
		column = 3 * i if direction == 1 else 11 - 3 * i
		x = ORIGIN + column * STEP
		y = ORIGIN + row * PITCH
		face = -1 if i % 2 == 0 else 1
		step = direction * STEP
		_place(nitrogen, x, y + face * BACKBONE_HALF_RISE)
		_place(alpha, x + step, y - face * BACKBONE_HALF_RISE)
		_place(carbon, x + 2 * step, y + face * BACKBONE_HALF_RISE)
		sites[i, "O"] = (x + 2 * step, y + face * O_OFFSET)
		_place(oxygen, *sites[i, "O"])
		lxml.etree.SubElement(nitrogen, art.CDML + "font", color="#243f95")
		lxml.etree.SubElement(oxygen, art.CDML + "font", color="#942710")
		if i == 3:
			_place(following, x + 3 * step, y - face * BACKBONE_HALF_RISE)
		if i == 0:
			continue
		atom_id = f"h-{row}-{i}"
		hydrogen = lxml.etree.Element(art.CDML + "atom", id=atom_id, name="H")
		lxml.etree.SubElement(hydrogen, art.CDML + "point")
		sites[i, "H"] = (x, y + face * H_OFFSET)
		_place(hydrogen, *sites[i, "H"])
		mol.find("{*}bond").addprevious(hydrogen)
		bond = lxml.etree.Element(
			art.CDML + "bond", type="n1", id=f"nh-{row}-{i}", start=nitrogen.attrib["id"], end=atom_id,
		)
		mol.findall("{*}bond")[-1].addnext(bond)
	return mol, sites


#============================================
def _contacts(
		doc: lxml.etree._Element, row: int, top: dict, bottom: dict, parallel: bool,
		) -> list[tuple]:
	"""Link only facing H and O sites, leaving the free amino groups unpaired."""
	# In the parallel register, H and O of the same residue face two different
	# partners. In the antiparallel register the central pair is reciprocal.
	pairs = ((1, 0), (1, 2), (3, 2)) if parallel else ((1, 2), (1, 2), (3, 0))
	contacts = []
	for index, ((i, j), kind) in enumerate(zip(pairs, "HOH", strict=True)):
		start = top[i, kind]
		end = bottom[j, "O" if kind == "H" else "H"]
		dx, dy = end[0] - start[0], end[1] - start[1]
		expected_dx = STEP if parallel else 0
		expected_dy = ferrum_chem.HYDROGEN_BOND_CONTACT_PT
		if not math.isclose(abs(dx), expected_dx, abs_tol=1e-8) or not math.isclose(dy, expected_dy):
			raise ValueError("Sheet register fails to align the facing H and O sites")
		contacts.append((start, end))
		# Keep guides as presentation objects, outside every covalent graph.
		inset = 7 / math.hypot(dx, dy)
		for dash in range(5):
			line = lxml.etree.SubElement(
				doc, art.CDML + "polyline", id=f"contact-{row}-{index}-{dash}",
				line_color=art.TEAL if parallel else art.PURPLE, width="1.25",
			)
			for t in (dash, dash + 0.55):
				fraction = inset + (1 - 2 * inset) * t / 4.55
				lxml.etree.SubElement(
					line, art.CDML + "point", x=str(start[0] + fraction * dx), y=str(start[1] + fraction * dy),
				)
	return contacts


#============================================
def _arrow(y: float, direction: int, name: str) -> str:
	"""Cue N-to-C direction beside the corresponding strand, separate from the chemistry."""
	letter = art.label(65, y + 17, name, 54, anchor="middle")
	arrow = (
		f'<g transform="translate(172 {y}) scale({direction} 1)">'
		f'<path d="M-54 -7 H18 V-20 L54 0 L18 20 V7 H-54 Z" fill="{art.INK}"/></g>'
	)
	return letter + arrow


#============================================
def _check_contact(
		ink: numpy.ndarray, start: tuple, end: tuple, pixels_per_point: float, dx: float, dy: float,
		) -> None:
	"""Sample between the rendered glyphs to check the five separate contact dashes."""
	distance = math.dist(start, end)
	samples = []
	for index in range(1, int((distance - 10) * pixels_per_point)):
		t = (5 + index / pixels_per_point) / distance
		x, y = (a + t * (b - a) for a, b in zip(start, end))
		samples.append(ink[round(dy + pixels_per_point * y), round(dx + pixels_per_point * x)])
	runs = sum(b and not a for a, b in zip(samples, samples[1:]))
	if samples[0] or samples[-1] or runs != 5:
		raise ValueError("A hydrogen bond lost its dashes or overlaps an atom")


#============================================
def _sheet(
		document: lxml.etree._Element, directions: tuple[int, ...], path: pathlib.Path,
		) -> tuple[lxml.etree._Element, list[tuple]]:
	"""Render one multistrand CDML scene and label its two kinds of interfaces."""
	doc = copy.deepcopy(document)
	source = doc.find("{*}molecule")
	doc.remove(source)
	pixels_per_point = 4.35
	dx, dy = 194, 186 - ORIGIN * pixels_per_point
	parts = []
	strands = []
	contacts = []
	for row, direction in enumerate(directions):
		mol, sites = _strand(source, row, direction)
		doc.append(mol)
		strands.append(sites)
		parts.append(_arrow(186 + row * PITCH * pixels_per_point, direction, chr(65 + row)))
	for row, (top, bottom) in enumerate(zip(strands, strands[1:])):
		parallel = directions[row] == directions[row + 1]
		contacts.extend(_contacts(doc, row, top, bottom, parallel))
		y = 186 + PITCH * pixels_per_point * (row + 0.5)
		text, color = ("Parallel", art.TEAL) if parallel else ("Antiparallel", art.PURPLE)
		parts.append(art.label(131, y + 12, text, 40, color, "middle"))
	svg = art.render(doc)
	height = round(372 + (len(strands) - 1) * PITCH * pixels_per_point)
	parts.append(f'<path d="M270 40 V{height - 40}" stroke="#cedbe3" stroke-width="3"/>')
	parts.append(art.place(svg, dx, dy, pixels_per_point))
	ink = art.webp(path, 1680, height, parts)
	for start, end in contacts:
		_check_contact(ink, start, end, pixels_per_point, dx, dy)
	return svg, contacts


#============================================
def _pairing(sheets: list[tuple], path: pathlib.Path) -> None:
	"""Magnify the same two central contacts in the two verified source drawings."""
	parts = []
	top, pixels_per_point = 169, 6
	x, y, width, height = 80, 44, art.DETAIL_WIDTH // pixels_per_point, 124
	view_box = f"{x} {y} {width} {height}"
	headers = (("Parallel", art.TEAL, "Gly 1 and Gly 3"), ("Antiparallel", art.PURPLE, "Gly 3"))
	for center, (svg, _), (name, color, partners) in zip(art.DETAIL_CENTERS, sheets, headers, strict=True):
		parts.append(art.label(center, 68, name, 53, color, "middle"))
		parts.append(art.label(center, 135, "A  /  Gly 2", 42, anchor="middle"))
		parts.append(art.detail(
			center, top, height * pixels_per_point, view_box, art.place(svg, 0, 0, 1),
		))
		parts.append(art.label(center, 983, f"B  /  {partners}", 42, anchor="middle"))
	ink = art.webp(path, 1680, 1026, parts)
	for center, (_, contacts) in zip(art.DETAIL_CENTERS, sheets, strict=True):
		left = center - art.DETAIL_WIDTH // 2
		for start, end in contacts[:2]:
			_check_contact(
				ink, start, end, pixels_per_point,
				left - x * pixels_per_point, top - y * pixels_per_point,
			)


#============================================
def capture(records: dict[int, dict], staging: pathlib.Path) -> None:
	"""Demonstrate the same verified peptide in each strand orientation."""
	record = records[69481]
	doc = art.molecule(record)
	reference = art.convert(record["SMILES"].encode("ascii"), "smiles", "inchi_standard")
	for direction in (1, -1):
		copy_doc = copy.deepcopy(doc)
		copy_doc[0] = _strand(doc[0], 0, direction)[0]
		if art.convert(lxml.etree.tostring(copy_doc), "cdml", "inchi_standard") != reference:
			raise ValueError("Making amide hydrogens visible changed the tetraglycine structure")
	sheets = {
		name: _sheet(doc, directions, staging / f"beta_sheet_{name}.webp")
		for name, directions in SHEETS.items()
	}
	_pairing([sheets["parallel"], sheets["antiparallel"]], staging / "beta_sheet_contacts.webp")
