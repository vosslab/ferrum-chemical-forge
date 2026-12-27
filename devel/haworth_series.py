"""Enumerate the simple sugars and verify their Haworth projections against Fischer codes."""

# Standard Library
import collections
import dataclasses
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
	smiles: str

	@property
	def title(self) -> str:
		"""Use the carbohydrate stem, as in D-gluco + pyranose."""
		return f"{self.anomer}-{self.name.removesuffix('ose')}o{self.form}"

	@property
	def slug(self) -> str:
		"""Give the two CLI exports the same basename."""
		return self.title.lower().replace("-", "_")


#============================================
def cyclic_smiles(code: str, size: int, anomer: str) -> str:
	"""Walk from the ring oxygen through the anomeric carbon to the closing carbon."""
	ketose = code.startswith("MK")
	d_series = code[-2] == "D"
	alpha = anomer == "alpha"
	# In this traversal the C1 branch at a ketose center reverses local parity.
	if ketose:
		start = "[C@@](O)(CO)" if alpha == d_series else "[C@](O)(CO)"
	else:
		start = "[C@H](O)" if alpha == d_series else "[C@@H](O)"
	first = 2 if ketose else 1
	closing = first + size - 1
	middle = "".join(
		"[C@@H](O)" if letter == "L" else "[C@H](O)" for letter in code[first:closing - 1]
	)
	end = "C1"
	if closing < len(code):
		end = "[C@H]1CO" if d_series else "[C@@H]1CO"
	return f"O1{start}{middle}{end}"


#============================================
def gallery_cases() -> list[GalleryCase]:
	"""Allow at most one external carbon, including the C1 branch of a 2-ketose."""
	cases = []
	for group in yaml.safe_load(SUGAR_CODES.read_text(encoding="utf-8")).values():
		for code, name in group.items():
			if not re.fullmatch(r"(A|MK)[RL]*[DL]M", code):
				continue
			for form, size in RING_CARBONS.items():
				if not int(code.startswith("MK")) <= len(code) - size <= 1:
					continue
				for anomer in ("alpha", "beta"):
					smiles = cyclic_smiles(code, size, anomer)
					cases.append(GalleryCase(code, name, form, anomer, smiles))
	# Each independent Fischer center can be left or right. Cyclization adds one more.
	expected = {
		(form, length, ketose): 2 ** (length - 1 - ketose)
		for form, size in RING_CARBONS.items()
		for length, ketose in ((size, False), (size + 1, False), (size + 1, True))
	}
	actual = collections.Counter((c.form, len(c.code), c.code.startswith("MK")) for c in cases)
	if actual != expected or len({c.slug for c in cases}) != len(cases):
		raise ValueError(f"Incomplete or duplicate gallery series: {actual}")
	return cases


#============================================
def check_projection(case: GalleryCase, document: pathlib.Path) -> None:
	"""Recover each substituent from CDML connectivity, independent of SMILES order."""
	parser = lxml.etree.XMLParser(resolve_entities=False, no_network=True)
	root = lxml.etree.fromstring(document.read_bytes(), parser=parser)
	atoms = {atom.attrib["id"]: atom for atom in root.findall(".//{*}atom")}
	bonds = root.findall(".//{*}bond")
	names = {key: atom.attrib["name"] for key, atom in atoms.items()}
	count = len(case.code)
	if len(bonds) != 2 * count or collections.Counter(names.values()) != {"C": count, "O": count}:
		raise ValueError(f"{case.title} has the wrong elemental composition or bond count")
	neighbors = {key: set() for key in atoms}
	ring = set()
	for bond in bonds:
		a, b = bond.attrib["start"], bond.attrib["end"]
		neighbors[a].add(b)
		neighbors[b].add(a)
		if "haworth_position" in bond.attrib:
			ring.update((a, b))
	if len(ring) != RING_CARBONS[case.form] + 1:
		raise ValueError(f"{case.title} has the wrong ring size")
	xy = {
		key: tuple(float(atom.find("{*}point").attrib[axis].removesuffix("cm")) for axis in "xy")
		for key, atom in atoms.items()
	}
	oxygen, = (key for key in ring if names[key] == "O")
	center = max(neighbors[oxygen], key=lambda key: xy[key][0])
	previous = oxygen
	first = 2 if case.code.startswith("MK") else 1
	for position in range(first, first + len(ring) - 1):
		# Fischer right (including final D) projects down. The closing carbon
		# uses its oxygen in the ring and presents its remaining carbon instead.
		expected = {}
		if position == first:
			expected["O"] = (case.name[0] == "D") == (case.anomer == "alpha")
			if first == 2:
				expected["C"] = not expected["O"]
		elif position < first + len(ring) - 2:
			expected["O"] = case.code[position - 1] in "RD"
		elif position < count:
			expected["C"] = case.name[0] == "L"
		actual = {}
		for ligand in neighbors[center] - ring:
			if xy[ligand][0] != xy[center][0] or xy[ligand][1] == xy[center][1]:
				raise ValueError(f"{case.title} C{position} has a displaced substituent")
			actual[names[ligand]] = xy[ligand][1] > xy[center][1]
		if actual != expected:
			raise ValueError(f"{case.title} C{position} faces (down): {actual}, expected {expected}")
		following, = (neighbors[center] & ring) - {previous}
		previous, center = center, following
	if center != oxygen:
		raise ValueError(f"{case.title} does not close through the ring oxygen")

