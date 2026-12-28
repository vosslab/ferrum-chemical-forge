"""Measure stereochemistry in editable CDML and the final skeletal SVG separately."""

# Standard Library
import math
import statistics

# PIP3 modules
import cv2
import lxml.etree
import numpy
import resvg_py

import ferrum_chem


SAMPLE_SCALE = 4.0
PAGE_WIDTH = 210.0 * ferrum_chem.POINTS_PER_MILLIMETRE
PAGE_HEIGHT = 297.0 * ferrum_chem.POINTS_PER_MILLIMETRE


#============================================
def require_static_bond_to_label_ratio(root: lxml.etree._Element, label: str) -> None:
	"""Keep selected single-molecule static views near the shared 2:1 standard."""
	positions = document_atoms(root)
	bond_lengths = [
		math.dist(positions[start], positions[end])
		for start, end in document_bonds(root)
	]
	if not bond_lengths:
		raise ValueError(f"{label} has no bonds to measure")
	standard = root.find("{*}standard")
	label_size = ferrum_chem.LABEL_SIZE_PT
	if standard is not None and "font_size" in standard.attrib:
		parsed_size = ferrum_chem.parse_length_pt(standard.attrib["font_size"])
		if parsed_size is None:
			raise ValueError(f"{label} has an invalid standard font size")
		label_size = parsed_size
	ratio_range = ferrum_chem.bond_to_label_ratio_range(False)
	ratios = [length / label_size for length in bond_lengths]
	median = statistics.median(ratios)
	if not all(ratio_range[0] <= ratio <= ratio_range[1] for ratio in ratios):
		raise ValueError(f"{label} has a bond-to-label ratio outside {ratio_range}: {ratios}")
	if not math.isclose(median, ferrum_chem.BOND_TO_LABEL_RATIO, rel_tol=0.0, abs_tol=1e-6):
		raise ValueError(
			f"{label} median bond-to-label ratio {median} is not near "
			f"the shared {ferrum_chem.BOND_TO_LABEL_RATIO}:1 standard"
		)


#============================================
def coordinate_points(raw: str) -> float:
	"""Read one CDML length in scene points."""
	points = ferrum_chem.parse_length_pt(raw)
	if points is None:
		raise ValueError(f"Invalid CDML length: {raw!r}")
	return points


#============================================
def document_atoms(root: lxml.etree._Element) -> list[tuple[float, float]]:
	"""Read indexed source atom positions from one generated CDML document."""
	positions = []
	for atom in root.xpath("//*[local-name()='atom']"):
		point, = atom.xpath("./*[local-name()='point']")
		positions.append((coordinate_points(point.attrib["x"]), coordinate_points(point.attrib["y"])))
	return positions


#============================================
def document_bonds(root: lxml.etree._Element) -> list[tuple[int, int]]:
	"""Recover source-indexed bond endpoints without depending on durable IDs."""
	atoms = root.xpath("//*[local-name()='atom']")
	indices = {atom.attrib["id"]: index for index, atom in enumerate(atoms)}
	return [
		(indices[bond.attrib["start"]], indices[bond.attrib["end"]])
		for bond in root.xpath("//*[local-name()='bond']")
	]


#============================================
def _opposite_sides(a: tuple, b: tuple, c: tuple, d: tuple) -> bool:
	"""Ask whether the line through a and b separates c and d."""
	dx, dy = b[0] - a[0], b[1] - a[1]
	first = dx * (c[1] - a[1]) - dy * (c[0] - a[0])
	second = dx * (d[1] - a[1]) - dy * (d[0] - a[0])
	return first * second < 0


#============================================
def require_clear_chains(root: lxml.etree._Element, label: str) -> None:
	"""These reference structures all have a clear layout."""
	points = document_atoms(root)
	bonds = document_bonds(root)
	for index, (a, b) in enumerate(bonds):
		for other, (c, d) in enumerate(bonds[:index]):
			if not _opposite_sides(points[a], points[b], points[c], points[d]):
				continue
			if not _opposite_sides(points[c], points[d], points[a], points[b]):
				continue
			raise ValueError(f"{label} crossing at bonds {other} and {index}")


#============================================
def require_page_fit(root: lxml.etree._Element, label: str) -> None:
	"""Require every editable atom center to remain inside Ferrum's CDML page."""
	positions = document_atoms(root)
	width, height = PAGE_WIDTH, PAGE_HEIGHT
	paper = root.find("{*}paper")
	if paper is not None and paper.attrib["type"] == "custom":
		width, height = (
			float(paper.attrib[name]) * ferrum_chem.POINTS_PER_MILLIMETRE
			for name in ("size_x", "size_y")
		)
	outside = [
		index for index, (x, y) in enumerate(positions)
		if not (0.0 < x < width and 0.0 < y < height)
	]
	if outside:
		raise ValueError(f"{label} places source atoms outside the page: {outside}")


#============================================
def _alpha(svg: str, width: float, height: float) -> numpy.ndarray:
	"""Sample actual painted strokes, including clipped lines, solid wedges and hashes."""
	png = resvg_py.svg_to_bytes(
		svg_string=svg, skip_system_fonts=True,
		width=math.ceil(width * SAMPLE_SCALE), height=math.ceil(height * SAMPLE_SCALE),
	)
	image = cv2.imdecode(numpy.frombuffer(png, numpy.uint8), cv2.IMREAD_UNCHANGED)
	if image is None or image.ndim != 3 or image.shape[2] != 4:
		raise ValueError("Skeletal SVG did not rasterize to an RGBA image")
	return image[:, :, 3]


#============================================
def _layer_ink(groups: list[lxml.etree._Element], box: tuple[float, ...]) -> numpy.ndarray:
	"""Keep isolated bond and label layers registered to the same scene pixels."""
	view_box = " ".join(str(value) for value in box)
	content = "".join(lxml.etree.tostring(group, encoding="unicode") for group in groups)
	svg = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{view_box}">{content}</svg>'
	return _alpha(svg, box[2], box[3])


#============================================
def _bond_ink(
		group: lxml.etree._Element, start: numpy.ndarray, end: numpy.ndarray, label: str,
		) -> tuple[numpy.ndarray, numpy.ndarray]:
	"""Sample a single scene group in page coordinates, retaining antialias coverage."""
	middle = (start + end) / 2
	radius = math.ceil(math.dist(start, end))
	if radius == 0:
		raise ValueError(f"{label} has coincident atom centers")
	x, y = middle - radius
	size = radius * 2
	alpha = _layer_ink([group], (x, y, size, size))
	rows, columns = alpha.nonzero()
	if not len(rows):
		raise ValueError(f"{label} has no visible ink at its atoms")
	points = (numpy.column_stack((columns, rows)) + 0.5) / SAMPLE_SCALE + (x, y)
	weights = alpha[rows, columns]
	return points, weights


#============================================
def _check_attachment(
		group: lxml.etree._Element, style: str, points: numpy.ndarray, weights: numpy.ndarray,
		ends: numpy.ndarray, hidden: tuple[bool, bool], label: str,
		) -> None:
	"""Require continuous skeletal vertices and a wedge that widens away from its center."""
	length = math.dist(*ends)
	axis = (ends[1] - ends[0]) / length
	axial = (points - ends[0]) @ axis
	left, right = axial.min(), axial.max()
	# A hashed wedge starts one hash interval from its apex. A solid apex
	# can miss the first sample. Allow one stroke width at a bare vertex.
	lines = group.findall("{*}line")
	tolerance = max((float(line.attrib["stroke-width"]) for line in lines), default=1.0)
	if (hidden[0] and abs(left) > tolerance) or (hidden[1] and abs(length - right) > tolerance):
		raise ValueError(f"{label} does not reach its skeletal vertex")
	if style == "n2":
		# The second lane can be offset from an axis through the atoms.
		return
	offset = (points - ends[0]) @ numpy.array([-axis[1], axis[0]])
	if abs(numpy.average(offset, weights=weights)) > 1 / SAMPLE_SCALE:
		raise ValueError(f"{label} ink is displaced from its source axis")
	if style not in {"w1", "h1"}:
		return
	if style == "h1" and len(lines) < 3:
		raise ValueError(f"{label} lost its hash marks")
	if style == "w1" and group.find("{*}path[@fill-rule='evenodd']") is None:
		raise ValueError(f"{label} lost its solid wedge")
	# Both filled and hashed wedges put more ink in the half away from
	# the stereocenter. Use the painted span since a label clips its end.
	if numpy.average(axial, weights=weights) <= (left + right) / 2 + 1 / SAMPLE_SCALE:
		raise ValueError(f"{label} wedge does not widen away from the stereocenter")


#============================================
def _check_drawn_double_bond(
		item: lxml.etree._Element, bonds: list[tuple[int, int]],
		group: lxml.etree._Element, centroids: dict[int, numpy.ndarray], label: str,
		) -> float:
	"""Use CDML for connectivity only. Recover both the axis and ligand sides from SVG."""
	index = int(item.attrib["bondIndex"])
	lines = group.findall("{*}line")
	if len(lines) != 2:
		raise ValueError(f"{label} bond {index} lost a double-bond stroke")
	ends = numpy.array([
		[[float(line.attrib[f"x{i}"]), float(line.attrib[f"y{i}"])] for i in (1, 2)]
		for line in lines
	])
	axis = ends[0, 1] - ends[0, 0]
	length = math.hypot(*axis)
	if not length or not math.dist(*ends[1]):
		raise ValueError(f"{label} bond {index} has a zero-length stroke")
	normal = numpy.array([-axis[1], axis[0]]) / length
	origin = ends.mean(axis=(0, 1))
	offsets = (ends - origin) @ normal
	width = max(float(line.attrib["stroke-width"]) for line in lines)
	if numpy.ptp(offsets[1]) > width or numpy.min(abs(offsets)) <= width / 2:
		raise ValueError(f"{label} bond {index} lacks two separate parallel lanes")
	points, _ = _bond_ink(group, ends[0, 0], ends[0, 1], label)
	painted_offsets = (points - origin) @ normal
	if painted_offsets.min() >= -width / 2 or painted_offsets.max() <= width / 2:
		raise ValueError(f"{label} bond {index} has ink in only one lane")
	sides = []
	for atom, key in zip(bonds[index], ("startLigand", "endLigand"), strict=True):
		edge = {atom, int(item.attrib[key])}
		carrier, = (i for i, pair in enumerate(bonds) if set(pair) == edge)
		sides.append(float((centroids[carrier] - origin) @ normal))
	configuration = item.attrib["configuration"]
	if min(map(abs, sides)) <= width / 2 or (sides[0] * sides[1] > 0) != (configuration == "Z"):
		raise ValueError(f"{label} SVG bond {index} contradicts {configuration}, ligand offsets {sides}")
	gap = float(numpy.ptp(offsets.mean(axis=1)))
	return gap


#============================================
def require_skeletal_scene(document: lxml.etree._Element, svg: str, label: str) -> dict[int, float]:
	"""Check viewport and stereo ink, returning the measured lane gap at each configured bond."""
	root = lxml.etree.fromstring(svg.encode("utf-8"))
	view_box = tuple(float(value) for value in root.attrib["viewBox"].split())
	if len(view_box) != 4 or not all(map(math.isfinite, view_box)) or min(view_box[2:]) <= 0:
		raise ValueError(f"{label} has an invalid SVG viewport")
	alpha = _alpha(svg, *view_box[2:])
	if not alpha.any() or alpha[[0, -1], :].any() or alpha[:, [0, -1]].any():
		raise ValueError(f"{label} has missing or clipped ink at its SVG viewport")
	positions = numpy.array(document_atoms(document))
	x, y, width, height = view_box
	for index, (px, py) in enumerate(positions):
		if not (x < px < x + width and y < py < y + height):
			raise ValueError(f"{label} atom {index} lies outside the published SVG")
	bonds = document_bonds(document)
	scene = root.findall(".//{*}g[@data-ferrum-space='scene']")
	groups = {int(group.attrib["data-ferrum-source-order"]) - len(positions): group for group in scene}
	if len(scene) != len(bonds) or set(groups) != set(range(len(bonds))):
		raise ValueError(f"{label} must draw every one of its {len(bonds)} bonds exactly once")
	letters = root.findall(".//{*}g[@data-ferrum-space='atom-local']")
	labeled = {int(group.attrib["data-ferrum-source-order"]) for group in letters}
	for index, atom in enumerate(document.findall(".//{*}atom")):
		if atom.attrib["name"] != "C" and index not in labeled:
			raise ValueError(f"{label} lost the label at atom {index}")
	if letters:
		# Check the full label, including charges and H, against every bond.
		covered = _layer_ink(letters, view_box) != 0
		if numpy.any(covered & (_layer_ink(scene, view_box) != 0)):
			raise ValueError(f"{label} has bond ink touching a label")
	styles = [bond.attrib["type"] for bond in document.findall(".//{*}bond")]
	centroids = {}
	for index, (start, end) in enumerate(bonds):
		identifier = f"{label} bond {index}"
		group = groups[index]
		ends = positions[[start, end]]
		points, weights = _bond_ink(group, ends[0], ends[1], identifier)
		hidden = (start not in labeled, end not in labeled)
		_check_attachment(group, styles[index], points, weights, ends, hidden, identifier)
		centroids[index] = numpy.average(points, axis=0, weights=weights)
	gaps = {}
	for item in document.findall(".//{*}doubleBond"):
		index = int(item.attrib["bondIndex"])
		gaps[index] = _check_drawn_double_bond(item, bonds, groups[index], centroids, label)
	return gaps


#============================================
def require_double_bond_geometry(
		root: lxml.etree._Element, expected: dict[int, str], label: str,
		) -> None:
	"""Require drawn E/Z ligand positions to agree with durable semantics."""
	positions = document_atoms(root)
	bonds = document_bonds(root)
	semantics = root.xpath("//*[local-name()='stereoSemantics']/*[local-name()='doubleBond']")
	actual = {int(item.attrib["bondIndex"]): item for item in semantics}
	if len(semantics) != len(expected) or set(actual) != set(expected):
		raise ValueError(f"{label} E/Z records differ: {sorted(actual)}")
	for bond_index, configuration in expected.items():
		item = actual[bond_index]
		if item.attrib["configuration"] != configuration:
			raise ValueError(f"{label} bond {bond_index} lost {configuration} semantics")
		start, end = bonds[bond_index]
		start_ligand = int(item.attrib["startLigand"])
		end_ligand = int(item.attrib["endLigand"])
		axis_x = positions[end][0] - positions[start][0]
		axis_y = positions[end][1] - positions[start][1]
		first = axis_x * (positions[start_ligand][1] - positions[start][1])
		first -= axis_y * (positions[start_ligand][0] - positions[start][0])
		second = axis_x * (positions[end_ligand][1] - positions[start][1])
		second -= axis_y * (positions[end_ligand][0] - positions[start][0])
		if min(abs(first), abs(second)) <= 1e-6:
			raise ValueError(f"{label} bond {bond_index} has collinear E/Z ligand ink")
		is_z = first * second > 0.0
		if is_z != (configuration == "Z"):
			raise ValueError(f"{label} bond {bond_index} draws the wrong {configuration} geometry")


#============================================
def require_tetrahedral_page_parity(root: lxml.etree._Element, centers: set[int], label: str) -> None:
	"""Require a directed wedge or hash to change with a mirrored 2D ligand order."""
	positions = document_atoms(root)
	records = root.findall(".//{*}stereoSemantics/{*}tetrahedral")
	marks = root.findall(".//{*}stereoDepictions/{*}tetrahedralDirectedBond")
	if len(records) != len(centers) or len(marks) != len(centers):
		raise ValueError(f"{label} must have one descriptor and one directed bond per configured center")
	semantics = {int(item.attrib["center"]): item for item in records}
	directed = {int(item.attrib["start"]): item for item in marks}
	if set(semantics) != centers or set(directed) != centers:
		raise ValueError(f"{label} requires configured centers and directed bonds at {sorted(centers)}")
	bonds = document_bonds(root)
	drawn_bonds = root.xpath("//*[local-name()='bond']")
	for center in centers:
		item = semantics[center]
		ligands = [int(value) if value.isdecimal() else center for value in item.attrib["ligands"].split(",")]
		depiction = directed[center]
		bond_index = int(depiction.attrib["bondIndex"])
		bond = drawn_bonds[bond_index]
		if bonds[bond_index] != (center, int(depiction.attrib["end"])):
			raise ValueError(f"{label} center {center} has inconsistent directed bond endpoints")
		if bond.attrib["type"] != depiction.attrib["presentation"]:
			raise ValueError(f"{label} center {center} has inconsistent directed bond ink")
		# View the opposite face from the directed ligand. A hydrogen or
		# lone pair projects at the center, including on a bridged ring.
		tip = bonds[bond_index][1]
		odd_permutation = ligands.index(tip) % 2
		ligands.remove(tip)
		first, second, third = (positions[index] for index in ligands)
		determinant = (second[0] - first[0]) * (third[1] - first[1])
		determinant -= (second[1] - first[1]) * (third[0] - first[0])
		if abs(determinant) <= 1e-6:
			raise ValueError(f"{label} center {center} has collinear visible ligands")
		wedge_sign = 1 if depiction.attrib["presentation"] == "w1" else -1
		expected = -1 if item.attrib["parity"] == "counterClockwise" else 1
		if odd_permutation:
			expected *= -1
		if math.copysign(1, determinant) * wedge_sign != expected:
			raise ValueError(f"{label} center {center} has stereo ink opposite its page ligand order")
