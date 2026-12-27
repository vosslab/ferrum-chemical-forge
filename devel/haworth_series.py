"""Enumerate the simple sugars and verify their Haworth projections against Fischer codes."""

# Standard Library
import dataclasses
import math
import pathlib
import re

# Third-party modules
import lxml.etree
import yaml

SUGAR_CODES = pathlib.Path(__file__).resolve().parents[1] / "data/sugar_codes.yaml"
RING_CARBONS = {"pyranose": 5, "furanose": 4}


@dataclasses.dataclass(frozen=True)
class GalleryCase:
	"""One named cyclic monosaccharide with an explicit ring size and anomer."""

	code: str
	name: str
	form: str
	anomer: str

	@property
	def title(self) -> str:
		"""Spell the cyclic name, including the heptose anomer placement."""
		stem = self.name.removesuffix("ose")
		if "-glycero-" in stem:
			prefix, descriptor = stem.split("-glycero-", maxsplit=1)
			return f"{prefix}-glycero-{self.anomer}-{descriptor}o{self.form}"
		return f"{self.anomer}-{stem}o{self.form}"

	@property
	def slug(self) -> str:
		"""Give the two CLI exports the same basename."""
		return self.title.lower().replace("-", "_")

	@property
	def mirror_code(self) -> str:
		"""Return the Fischer code of the enantiomer, without relying on names."""
		body = self.code[:-2].translate(str.maketrans("RL", "LR"))
		terminal = "L" if self.code[-2] == "D" else "D"
		return f"{body}{terminal}M"

	@property
	def pair_code(self) -> str:
		"""Use the D-terminal member as the stable identity of a mirror pair."""
		return self.code if self.code.endswith("DM") else self.mirror_code

	@property
	def plate_key(self) -> tuple[str, str]:
		"""Keep the four anomer and enantiomer panels together by chemistry."""
		return self.pair_code, self.form

	@property
	def plate_slug(self) -> str:
		"""Give each mirror-pair plate a stable and unique published filename."""
		if "-glycero-" not in self.name:
			return self.ring_title.lower().replace("-", "_")
		return f"{self.pair_code.lower()}_{self.form}"

	@property
	def compact_title(self) -> str:
		"""Keep the narrow raster-panel captions legible for long sugar names."""
		if "-glycero-" in self.name:
			prefix, descriptor = self.name.removesuffix("-heptose").split("-glycero-", maxsplit=1)
			return f"{self.anomer}-{prefix},{descriptor}"
		if "-2-heptulose" in self.name:
			return f"{self.anomer}-{self.name}"
		return self.title

	@property
	def ring_title(self) -> str:
		"""Name a plate from its D-terminal representative without its anomer."""
		stem = self.name.removesuffix("ose")
		if "-glycero-" in stem:
			prefix, descriptor = stem.split("-glycero-", maxsplit=1)
			return f"{prefix}-glycero-{descriptor}o{self.form}"
		if stem[:2] in {"D-", "L-"}:
			stem = stem[2:]
		return f"{stem.capitalize()}o{self.form}"


def gallery_cases() -> list[GalleryCase]:
	"""Enumerate every supported aldo and 2-ketose ring through seven carbons."""
	names = {
		code: name
		for group in yaml.safe_load(SUGAR_CODES.read_text(encoding="utf-8")).values()
		for code, name in group.items()
	}
	eligible = {
		code: name for code, name in names.items()
		if re.fullmatch(r"(?:A|MK)[RL]*[DL]M", code) and 4 <= len(code) <= 7
	}
	cases = []
	for code, name in eligible.items():
		ketose = code.startswith("MK")
		for form, ring_carbons in RING_CARBONS.items():
			if len(code) < ring_carbons + int(ketose):
				continue
			for anomer in ("alpha", "beta"):
				case = GalleryCase(code, name, form, anomer)
				if case.mirror_code not in eligible:
					raise ValueError(f"{code} lacks its mirror code {case.mirror_code}")
				cases.append(case)
	if len({case.slug for case in cases}) != len(cases):
		raise ValueError("Gallery case titles must be unique")
	if len({(case.plate_key, case.code, case.anomer) for case in cases}) != len(cases):
		raise ValueError("Gallery chemistry contains duplicate mirror-pair panels")
	expected = 2 * (
		sum(2 ** (carbons - 2) * (1 if carbons == 4 else 2) for carbons in range(4, 8))
		+ sum(2 ** (carbons - 3) * (1 if carbons == 5 else 2) for carbons in range(5, 8))
	)
	if len(cases) != expected:
		raise ValueError(f"Incomplete gallery series: expected 336 cases, found {len(cases)}")
	return cases


#============================================
def _bond_between(bonds: list[lxml.etree._Element], first: str, second: str) -> lxml.etree._Element:
	"""Return the one CDML bond joining two named atoms."""
	matches = [
		bond for bond in bonds
		if {bond.attrib["start"], bond.attrib["end"]} == {first, second}
	]
	if len(matches) != 1:
		raise ValueError(f"Expected one bond between {first} and {second}")
	return matches[0]


#============================================
def _point(atom: lxml.etree._Element) -> tuple[float, float]:
	"""Read a CDML atom point in centimetres."""
	point = atom.find("{*}point")
	return tuple(float(point.attrib[axis].removesuffix("cm")) for axis in "xy")


#============================================
def _closing_marker(case: GalleryCase, ring_last_carbon: int) -> str:
	"""Find the Fischer center that fixes the ring closure direction."""
	for position in range(ring_last_carbon, 1, -1):
		token = case.code[position - 1]
		if token in "RLD":
			return token
	raise ValueError(f"{case.title} has no configured Haworth closure direction")


#============================================
def _anomer_reference_marker(case: GalleryCase) -> str:
	"""Use the verified C5 reference for aldoheptoses and D/L elsewhere."""
	if case.code.startswith("A") and len(case.code) == 7:
		return case.code[4]
	return case.code[-2]


#============================================
def _require_vertical(
		case: GalleryCase, center: str, ligand: str,
		coordinates: dict[str, tuple[float, float]], expected_down: bool,
		) -> None:
	"""Keep direct Haworth arms vertical and on their configured face."""
	center_x, center_y = coordinates[center]
	ligand_x, ligand_y = coordinates[ligand]
	if not math.isclose(center_x, ligand_x, abs_tol=1e-9) or (ligand_y > center_y) != expected_down:
		raise ValueError(f"{case.title} arm {center}->{ligand} is not on its configured vertical face")


#============================================
def _verify_tail_stereochemistry(
		case: GalleryCase, carbon: str, parent: str, hydroxyl: str, following: str,
		bonds: list[lxml.etree._Element], atoms: dict[str, lxml.etree._Element],
		coordinates: dict[str, tuple[float, float]], marker: str,
		) -> None:
	"""Check one external Fischer center from its directed arm and paper handedness."""
	if atoms[carbon].attrib.get("show") != "no":
		raise ValueError(f"{case.title} external carbon {carbon} must be hidden")
	if (
		atoms[parent].attrib["name"] != "C"
		or atoms[hydroxyl].attrib["name"] != "O"
		or atoms[following].attrib["name"] != "C"
	):
		raise ValueError(f"{case.title} external carbon {carbon} has the wrong neighbours")
	arm = _bond_between(bonds, carbon, hydroxyl)
	if arm.attrib["start"] != carbon or arm.attrib["end"] != hydroxyl or arm.attrib["type"] not in {"w1", "h1"}:
		raise ValueError(f"{case.title} external hydroxyl {carbon}->{hydroxyl} lacks directed stereo")
	for neighbour in (parent, following):
		if _bond_between(bonds, carbon, neighbour).attrib["type"] != "n1":
			raise ValueError(f"{case.title} external carbon {carbon} requires normal chain bonds")
	x, y = coordinates[parent]
	ox, oy = coordinates[hydroxyl]
	nx, ny = coordinates[following]
	cross = (ox - x) * (ny - y) - (oy - y) * (nx - x)
	if math.isclose(cross, 0.0, abs_tol=1e-9):
		raise ValueError(f"{case.title} external carbon {carbon} has collinear stereo arms")
	clockwise = cross > 0
	depicted_clockwise = clockwise if arm.attrib["type"] == "w1" else not clockwise
	if depicted_clockwise != (marker == "L"):
		raise ValueError(f"{case.title} external carbon {carbon} reverses Fischer {marker} stereo")


#============================================
def check_projection(case: GalleryCase, document: pathlib.Path) -> None:
	"""Recover ring and tail stereo from CDML connectivity rather than source order."""
	parser = lxml.etree.XMLParser(resolve_entities=False, no_network=True)
	root = lxml.etree.fromstring(document.read_bytes(), parser=parser)
	atoms = {atom.attrib["id"]: atom for atom in root.findall(".//{*}atom")}
	bonds = root.findall(".//{*}bond")
	names = {key: atom.attrib["name"] for key, atom in atoms.items()}
	neighbours = {key: set() for key in atoms}
	ring = set()
	for bond in bonds:
		first, second = bond.attrib["start"], bond.attrib["end"]
		neighbours[first].add(second)
		neighbours[second].add(first)
		if "haworth_position" in bond.attrib:
			ring.update((first, second))
	if len(ring) != RING_CARBONS[case.form] + 1:
		raise ValueError(f"{case.title} has the wrong ring size")
	coordinates = {key: _point(atom) for key, atom in atoms.items()}
	oxygen, = (key for key in ring if names[key] == "O")
	first_carbon = 2 if case.code.startswith("MK") else 1
	path = []
	previous = oxygen
	center = max(neighbours[oxygen] & ring, key=lambda key: coordinates[key][0])
	for _ in range(RING_CARBONS[case.form]):
		path.append(center)
		following, = (neighbours[center] & ring) - {previous}
		previous, center = center, following
	if center != oxygen:
		raise ValueError(f"{case.title} does not close through the ring oxygen")
	if len(path) == 5:
		# Check actual CLI output after coordinate placement and serialization.
		o, right, front_right, front_left, left, back_left = (coordinates[key] for key in [oxygen, *path])
		pairs = (
			(o[0], front_right[0]), (back_left[0], front_left[0]), (left[1], right[1]),
			(o[1], back_left[1]), (front_left[1], front_right[1]),
			(left[1], (front_left[1] + back_left[1]) / 2),
		)
		if any(not math.isclose(a, b, abs_tol=1e-9) for a, b in pairs):
			raise ValueError(f"{case.title} pyranose corners do not share rows and columns")
	last_carbon = first_carbon + len(path) - 1
	closure_marker = _closing_marker(case, last_carbon)
	anomer_reference = _anomer_reference_marker(case)
	for offset, center in enumerate(path):
		position = first_carbon + offset
		outside = neighbours[center] - ring
		expected = {}
		if position == first_carbon:
			expected["O"] = (anomer_reference in "RD") == (case.anomer == "alpha")
			if first_carbon == 2:
				expected["C"] = not expected["O"]
		elif position < last_carbon:
			expected["O"] = case.code[position - 1] in "RD"
		elif position < len(case.code):
			expected["C"] = closure_marker == "L"
		actual = {}
		for ligand in outside:
			actual[names[ligand]] = coordinates[ligand][1] > coordinates[center][1]
			_require_vertical(case, center, ligand, coordinates, actual[names[ligand]])
		if actual != expected:
			raise ValueError(f"{case.title} C{position} faces (down): {actual}, expected {expected}")
	if last_carbon == len(case.code):
		return
	parent = path[-1]
	current, = (neighbours[parent] - ring)
	for position in range(last_carbon + 1, len(case.code)):
		attachments = neighbours[current] - {parent}
		hydroxyl, = (key for key in attachments if names[key] == "O")
		following, = (key for key in attachments if names[key] == "C")
		if len(neighbours[current]) != 3:
			raise ValueError(f"{case.title} external carbon {current} lacks three neighbours")
		_verify_tail_stereochemistry(
			case, current, parent, hydroxyl, following, bonds, atoms, coordinates, case.code[position - 1],
		)
		parent, current = current, following
	terminal_oxygen, = (key for key in neighbours[current] - {parent} if names[key] == "O")
	terminal_bond = _bond_between(bonds, current, terminal_oxygen)
	if terminal_bond.attrib.get("condensed") != "hydroxymethyl":
		raise ValueError(f"{case.title} terminal CH2OH is not condensed")
	if len(neighbours[current]) != 2 or names[terminal_oxygen] != "O":
		raise ValueError(f"{case.title} has an invalid terminal CH2OH")

