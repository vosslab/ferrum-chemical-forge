"""Check the CLI's skeletal glyphs, line weights and attachment points before capture."""

# Standard Library
import collections
import copy
import math
import pathlib
import statistics
import sys

# Third-party modules
import cv2
import ferrum_chem
import lxml.etree
import numpy
import resvg_py

# Local modules
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
import measure_stack.animation_hydrogen as hydrogen
import measure_stack.measure as measure

PIXELS_PER_POINT = 6
WEDGES = {"w1": "solid-wedge", "h1": "hashed-wedge"}


#============================================
def atom_point_pt(atom: lxml.etree._Element) -> tuple[float, float]:
	"""Read the center of a CDML atom in points."""
	point = atom.find("{*}point")
	x = ferrum_chem.parse_length_pt(point.attrib["x"])
	y = ferrum_chem.parse_length_pt(point.attrib["y"])
	if x is None or y is None:
		raise ValueError(f"Invalid CDML point for atom {atom.attrib['id']}")
	return x, y


#============================================
def _require_ratio(median: float, to_hydrogen: bool) -> None:
	"""Keep the publication gate in sync with the native drawing standard."""
	low, high = ferrum_chem.bond_to_label_ratio_range(to_hydrogen)
	# Coordinate subtraction and unit conversion can round a boundary ratio.
	if not low - 1e-12 <= median <= high + 1e-12:
		kind = "covalent H bond" if to_hydrogen else "non-hydrogen bond"
		raise ValueError(f"Median {kind}-to-label ratio {median:.6g} is outside {low:g} to {high:g}")


#============================================
def verify_bond_to_label_ratios(document: lxml.etree._Element) -> dict[str, float]:
	"""Check median center distances against the drawing's nominal label size."""
	standard = document.find("{*}standard")
	label_size = ferrum_chem.LABEL_SIZE_PT
	if standard is not None and "font_size" in standard.attrib:
		font_size = standard.attrib["font_size"]
		label_size = ferrum_chem.parse_length_pt(font_size)
		if label_size is None or label_size <= 0:
			raise ValueError(f"Invalid CDML standard font size {font_size!r}")
	bond_lengths = []
	hydrogen_bond_lengths = []
	for molecule in document.findall("{*}molecule"):
		atoms = {atom.attrib["id"]: atom for atom in molecule.findall("{*}atom")}
		points = {key: atom_point_pt(atom) for key, atom in atoms.items()}
		for bond in molecule.findall("{*}bond"):
			if "haworth_position" in bond.attrib:
				continue
			start, end = bond.attrib["start"], bond.attrib["end"]
			length = math.dist(points[start], points[end])
			if any(atoms[key].attrib["name"] == "H" for key in (start, end)):
				hydrogen_bond_lengths.append(length)
			else:
				bond_lengths.append(length)
	report = {}
	if bond_lengths:
		ratio = statistics.median(bond_lengths) / label_size
		_require_ratio(ratio, to_hydrogen=False)
		report["median_bond_to_label_ratio"] = ratio
	if hydrogen_bond_lengths:
		hydrogen_ratio = statistics.median(hydrogen_bond_lengths) / label_size
		_require_ratio(hydrogen_ratio, to_hydrogen=True)
		report["median_covalent_h_bond_to_label_ratio"] = hydrogen_ratio
		if not bond_lengths:
			# An H-only drawing reports its equivalent non-hydrogen ratio as well.
			hydrogen_fraction = ferrum_chem.COVALENT_H_BOND_LENGTH_PT / ferrum_chem.BOND_LENGTH_PT
			report["median_bond_to_label_ratio"] = hydrogen_ratio / hydrogen_fraction
	return report


#============================================
def _alpha(group: lxml.etree._Element, left: int, top: int, width: int, height: int) -> numpy.ndarray:
	"""Rasterize the actual vector layer in a fixed, local measurement frame."""
	svg = (
		f'<svg xmlns="http://www.w3.org/2000/svg" width="{width * PIXELS_PER_POINT}" height="{height * PIXELS_PER_POINT}" '
		f'viewBox="{left} {top} {width} {height}">'
		f'{lxml.etree.tostring(group, encoding="unicode")}</svg>'
	)
	png = resvg_py.svg_to_bytes(svg_string=svg, skip_system_fonts=True)
	image = cv2.imdecode(numpy.frombuffer(png, numpy.uint8), cv2.IMREAD_UNCHANGED)
	return image[:, :, 3].copy()


#============================================
def _endpoint(
		bond: str, alpha: numpy.ndarray, label: lxml.etree._Element,
		frame: tuple[int, int, int, int], other: numpy.ndarray, double: bool,
		) -> None:
	"""Compare the isolated footprint against the core outline and the entire label."""
	glyph = copy.deepcopy(label)
	del glyph[0][1:]
	core = _alpha(glyph, *frame) != 0
	full = _alpha(label, *frame) != 0
	target = measure._center(core, bond)
	height = measure._glyph_height(core, bond)
	mask = alpha != 0
	gap, error, _, overlap = measure._endpoint_metrics(mask, core, full, target, other, double)
	policy = measure.MeasurementPolicy()
	minimum = policy.min_parallel_gap_strokes if double else policy.min_gap_strokes
	gap_ok = minimum * measure._stroke_width(mask) <= gap <= height * policy.max_gap_glyph_height
	if min(abs(target - other)) <= 1.0:
		low, high = measure._STATIC_GAP_GLYPH_HEIGHT
		gap_ok &= low * height - 0.5 <= gap <= high * height + 0.5
	if overlap or error > height * policy.max_perpendicular_glyph_height or not gap_ok:
		raise ValueError(f"{bond} misses a glyph, gap {gap / height:.3f}, offset {error / height:.3f} caps")


#============================================
def _verify_molecule(mol: lxml.etree._Element, drawing: lxml.etree._Element) -> None:
	"""Relate every visible atom and bond to its native SVG source group."""
	atoms = mol.findall("{*}atom")
	bonds = mol.findall("{*}bond")
	groups = {int(group.attrib["data-ferrum-source-order"]): group for group in drawing}
	valence = collections.Counter()
	for bond in bonds:
		order = {"n1": 1, "w1": 1, "h1": 1, "n2": 2}[bond.attrib["type"]]
		for end in ("start", "end"):
			valence[bond.attrib[end]] += order
	expected = set(range(len(atoms), len(atoms) + len(bonds)))
	points = {}
	labels = {}
	heights = []
	visible = []
	for index, atom in enumerate(atoms):
		key, name = atom.attrib["id"], atom.attrib["name"]
		x, y = atom_point_pt(atom)
		points[key] = (x, y)
		if name == "C":
			continue
		expected.add(index)
		group = groups[index]
		labels[key] = group
		# Compute attached hydrogen counts from the neutral molecule graph.
		attached = {"N": 3, "O": 2, "H": 1, "F": 1}[name] - valence[key]
		if attached not in (0, 1, 2) or len(group[0]) != 1 + attached:
			raise ValueError(f"Incorrect hydrogen display at {key}")
		visible.append({"id": key, "element": name, "explicit_hydrogens": attached})
		core = copy.deepcopy(group)
		del core[0][1:]
		mask = _alpha(core, int(x) - 9, int(y) - 9, 18, 18) != 0
		heights.append(measure._glyph_height(mask, key))
	if len(groups) != len(drawing) or set(groups) != expected:
		raise ValueError("CLI dropped a bond or changed the skeletal atom labels")
	# Reuse Ferrum's outline audit for explicit H, terminal OH and the H2N subscript.
	report = hydrogen.hydrogen_tallies(drawing, {"atoms": visible})
	if report["violations"]:
		raise ValueError(report["violations"])
	for index, bond in enumerate(bonds, start=len(atoms)):
		name = bond.attrib["id"]
		group = groups[index]
		kind = bond.attrib["type"]
		lanes = 2 if kind == "n2" else 1
		keys = (bond.attrib["start"], bond.attrib["end"])
		if kind not in WEDGES and all(key not in labels for key in keys):
			# A skeletal backbone needs a continuous primary stroke through both
			# vertices, including at a cis or trans double bond.
			for index_key, key in enumerate(keys, 1):
				endpoint = tuple(float(group[0].attrib[f"{axis}{index_key}"]) for axis in ("x", "y"))
				if math.dist(points[key], endpoint) > 1 / PIXELS_PER_POINT:
					raise ValueError(f"{name} leaves a gap in the backbone at {key}")
		xs, ys = zip(*(points[key] for key in keys))
		left, top = math.floor(min(xs)) - 24, math.floor(min(ys)) - 24
		frame = (left, top, math.ceil(max(xs)) + 24 - left, math.ceil(max(ys)) + 24 - top)
		alpha = _alpha(group, *frame)
		start, end = (numpy.array((y - top, x - left)) * PIXELS_PER_POINT - 0.5 for x, y in zip(xs, ys))
		for key, other in zip(keys, (end, start)):
			if key in labels:
				_endpoint(name, alpha, labels[key], frame, other, lanes == 2)
		if kind in WEDGES:
			layer = measure.BondLayer(name, *keys, WEDGES[kind], alpha != 0)
			if not measure._style_topology(layer, start, end)["style_topology_pass"]:
				raise ValueError(f"{name} lost its {layer.style} shape")
			continue
		if len(group) != lanes or any(line.attrib["stroke-linecap"] != "round" for line in group):
			raise ValueError(f"{name} lost its rounded ends or a bond lane")
		if measure._component_count(alpha != 0) != lanes:
			raise ValueError(f"{name} has missing, broken or merged strokes")
		# Integrate three interior samples across the isolated bond, projecting onto its normal.
		if abs(end[0] - start[0]) > abs(end[1] - start[1]):
			alpha, start, end = alpha.T, start[::-1], end[::-1]
		projection = abs(end[1] - start[1]) / math.dist(start, end)
		width = measure._horizontal_width(alpha, start, end) * projection / lanes
		low, high = measure._REGULAR_HORIZONTAL_WIDTH_GLYPH_HEIGHT
		if not low <= width / numpy.median(heights) <= high:
			raise ValueError(f"{name} has the wrong line weight")


#============================================
def verify(document: lxml.etree._Element, svg: lxml.etree._Element) -> None:
	"""Check the visible chemistry separately from the noncovalent presentation guides."""
	ratios = verify_bond_to_label_ratios(document)
	if svg.findall(".//{*}image") or svg.findall(".//{*}text"):
		raise ValueError("Native chemistry must use vector strokes and outlined glyphs")
	molecules = document.findall("{*}molecule")
	if len(svg) != len(molecules) + len(document.findall("{*}polyline")):
		raise ValueError("The rendered diagram lost a molecule or a contact dash")
	for mol, group in zip(molecules, svg[:len(molecules)], strict=True):
		_verify_molecule(mol, group)
	if "median_bond_to_label_ratio" in ratios:
		message = f"Median bond-to-label ratio {ratios['median_bond_to_label_ratio']:.4f}"
		if "median_covalent_h_bond_to_label_ratio" in ratios:
			message += f", covalent H {ratios['median_covalent_h_bond_to_label_ratio']:.4f}"
		print(message)
