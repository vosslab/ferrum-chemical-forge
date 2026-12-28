"""Render a same-scale teaching gallery of hormones and anabolic steroids."""

# Standard Library
import re
import html
import pathlib
import dataclasses

# Third-party modules
import lxml.etree
import rdkit.Chem

# Local modules
import gallery_artwork as art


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
	_orient_core(document)
	before = art.convert(record["SMILES"].encode("ascii"), "smiles", "inchi_standard")
	after = art.convert(lxml.etree.tostring(document), "cdml", "inchi_standard")
	if before != after:
		raise ValueError(f"CDML import changed PubChem CID {record['CID']}")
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
def _orient_core(document: lxml.etree._Element) -> None:
	"""Set the C10-C13 axis horizontal, with the five-membered ring at the right."""
	atoms = document.findall(".//{*}atom")
	bonds = document.findall(".//{*}bond")
	# Match the fused skeleton by connectivity alone. This includes aromatic
	# A rings and the oxygen at position 2 in oxandrolone.
	graph = rdkit.Chem.RWMol()
	indices = {a.get("id"): graph.AddAtom(rdkit.Chem.Atom(6)) for a in atoms}
	for bond in bonds:
		graph.AddBond(indices[bond.get("start")], indices[bond.get("end")], rdkit.Chem.BondType.SINGLE)
	# Traversal order is 1-8, 14-17, 13, 12, 11, 9, 10.
	core, = graph.GetSubstructMatches(rdkit.Chem.MolFromSmiles("C1CCCC2CCC3C4CCCC4CCC3C12"))
	# Trace oxygen substituents at C11 and C17 throughout the series.
	for site, color in ((core[14], "#b13913"), (core[11], art.TEAL)):
		for bond in bonds:
			ends = [indices[bond.get(key)] for key in ("start", "end")]
			if site in ends:
				other = atoms[ends[1 - ends.index(site)]]
				if other.get("name") == "O":
					bond.set("color", color)
					lxml.etree.SubElement(other, art.CDML + "font", color=color)
	points = [atom.find("{*}point") for atom in atoms]
	coords = [complex(float(p.get("x")), float(p.get("y"))) for p in points]
	c10, c13, c14 = (coords[core[i]] for i in (16, 12, 8))
	rotation = abs(c13 - c10) / (c13 - c10)
	reflect = ((c14 - c13) * rotation).imag < 0
	for point, coord in zip(points, coords, strict=True):
		position = (coord - c10) * rotation
		if reflect:
			position = position.conjugate()
		point.set("x", str(c10.real + position.real))
		point.set("y", str(c10.imag + position.imag))
	# Reflection reverses the viewer's side. Swap the depiction, keeping the
	# configured tetrahedral parities intact for the InChI round trip.
	if reflect:
		for mark in document.findall(".//{*}tetrahedralDirectedBond"):
			style = {"w1": "h1", "h1": "w1"}[mark.get("presentation")]
			mark.set("presentation", style)
			bonds[int(mark.get("bondIndex"))].set("type", style)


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
