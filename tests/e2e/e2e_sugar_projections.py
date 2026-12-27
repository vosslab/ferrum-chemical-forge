"""Exercise graph-derived carbohydrate projections through Ferrum's public CLI."""

# Standard Library
import argparse
import json
import math
from pathlib import Path
import re
import subprocess
import sys
import tempfile

# Third-party modules
import lxml.etree
import yaml


ALPHA_GLUCOSE = "OC[C@H]1O[C@H](O)[C@H](O)[C@@H](O)[C@@H]1O"
BETA_GLUCOSE = "OC[C@H]1O[C@@H](O)[C@H](O)[C@@H](O)[C@@H]1O"
ALPHA_L_ALLOSE = "OC[C@@H]1O[C@@H](O)[C@@H](O)[C@@H](O)[C@H]1O"
RIBOSE = "OC[C@H]1O[C@@H](O)[C@H](O)[C@@H]1O"
DEOXYRIBOSE = "OC[C@H]1O[C@@H](O)C[C@@H]1O"
SUCROSE = "OC[C@H]1O[C@@](CO)(O[C@H]2O[C@H](CO)[C@@H](O)[C@H](O)[C@H]2O)[C@@H](O)[C@@H]1O"
MALTOSE = "OC[C@H]1O[C@H](O[C@H]2[C@H](O)[C@@H](O)[C@H](O)O[C@@H]2CO)[C@H](O)[C@@H](O)[C@@H]1O"
LACTOSE = "OC[C@H]1O[C@@H](O[C@H]2[C@H](O)[C@@H](O)[C@H](O)O[C@@H]2CO)[C@H](O)[C@@H](O)[C@H]1O"
ISOMALTOSE = (
	"OC[C@H]1O[C@H](OC[C@H]2O[C@@H](O)[C@H](O)[C@@H](O)[C@@H]2O)"
	"[C@H](O)[C@@H](O)[C@@H]1O"
)
BETA_GALACTOSE = "OC[C@H]1O[C@@H](O)[C@H](O)[C@@H](O)[C@H]1O"
ALPHA_FRUCTOSE = "OC[C@H]1O[C@@](O)(CO)[C@@H](O)[C@@H]1O"
MALTOTRIOSE = (
	"OC[C@H]1O[C@H](O[C@H]2[C@H](O)[C@@H](O)[C@@H](O[C@H]3[C@H](O)"
	"[C@@H](O)[C@@H](O)O[C@@H]3CO)O[C@@H]2CO)[C@H](O)[C@@H](O)[C@@H]1O"
)
BETA_CELLOTETRAOSE = (
	"OC[C@H]1O[C@@H](O[C@H]2[C@H](O)[C@@H](O)[C@H](O[C@H]3[C@H](O)[C@@H](O)"
	"[C@H](O[C@H]4[C@H](O)[C@@H](O)[C@H](O)O[C@@H]4CO)O[C@@H]3CO)O[C@@H]2CO)"
	"[C@H](O)[C@@H](O)[C@@H]1O"
)
GLYCOGEN_BRANCH = (
	"OC[C@H]1O[C@H](OC[C@H]2O[C@@H](O)[C@H](O)[C@@H](O)[C@@H]2O[C@H]2O"
	"[C@H](CO)[C@@H](O)[C@H](O)[C@H]2O)[C@H](O)[C@@H](O)[C@@H]1O"
)
OPEN_GLUCOSE = "O=C[C@H](O)[C@@H](O)[C@H](O)[C@H](O)CO"
DIHYDROXYACETONE = "O=C(CO)CO"
KETOSE_CASES = (
	(
		"d_fructose",
		"O=C(CO)[C@@H](O)[C@H](O)[C@H](O)CO",
		(False, True, True),
	),
	(
		"l_psicose",
		"O=C(CO)[C@@H](O)[C@@H](O)[C@@H](O)CO",
		(False, False, False),
	),
	(
		"l_tagatose",
		"O=C(CO)[C@H](O)[C@H](O)[C@@H](O)CO",
		(True, True, False),
	),
)

REPO_ROOT = Path(__file__).resolve().parents[2]
BIOMOLECULES_PATH = REPO_ROOT / "data" / "biomolecule_smiles.yaml"
GLYCOGEN_FRAGMENT = REPO_ROOT / "examples" / "structures" / "glycogen_branch.smi"
_SVG = "{http://www.w3.org/2000/svg}svg"
_XML_PARSER = lxml.etree.XMLParser(
	load_dtd=False,
	resolve_entities=False,
	no_network=True,
	huge_tree=False,
)
_TRANSLATE = re.compile(r"translate\(([-0-9.]+) ([-0-9.]+)\)")
_MOVE_LINE = re.compile(
	r"^M([-0-9.]+) ([-0-9.]+) L([-0-9.]+) ([-0-9.]+)$"
)


class SugarProjectionE2eError(RuntimeError):
	"""Raised when a public carbohydrate-projection workflow loses its contract."""


def parse_args() -> argparse.Namespace:
	"""Parse the required staged Ferrum CLI path."""
	parser = argparse.ArgumentParser(description=__doc__)
	parser.add_argument("--ferrum", type=Path, required=True)
	args = parser.parse_args()
	return args


def invoke(ferrum: Path, command: str, smiles: str, destination: Path) -> str:
	"""Render one named projection and return its published SVG source."""
	result = subprocess.run(
		[str(ferrum), command, smiles, "-o", str(destination)],
		text=True,
		stdout=subprocess.PIPE,
		stderr=subprocess.PIPE,
		check=False,
	)
	if result.returncode != 0 or result.stdout or result.stderr:
		raise SugarProjectionE2eError(
			f"{command} did not publish {destination.name}: {result.stderr.strip()}"
		)
	if not destination.is_file():
		raise SugarProjectionE2eError(f"{command} did not publish its requested SVG")
	return destination.read_text(encoding="utf-8")


def source_origins(svg: str) -> dict[int, tuple[float, float]]:
	"""Read public atom-local SVG origins and reject malformed drawing geometry."""
	root = lxml.etree.fromstring(svg.encode("utf-8"), parser=_XML_PARSER)
	if root.tag != _SVG:
		raise SugarProjectionE2eError("projection output is not an SVG document")
	view_box = root.attrib.get("viewBox", "").split()
	if len(view_box) != 4 or not all(math.isfinite(float(value)) for value in view_box):
		raise SugarProjectionE2eError("projection SVG has no finite viewport")
	origins = {}
	for group in root.findall(".//{http://www.w3.org/2000/svg}g"):
		if group.attrib.get("data-ferrum-space") != "atom-local":
			continue
		match = _TRANSLATE.fullmatch(group.attrib.get("transform", ""))
		if match is None:
			raise SugarProjectionE2eError("atom-local SVG group lacks a finite translation")
		origin = tuple(float(value) for value in match.groups())
		if not all(math.isfinite(value) for value in origin):
			raise SugarProjectionE2eError("projection SVG emitted a non-finite atom origin")
		origins[int(group.attrib["data-ferrum-source-order"])] = origin
	if len(origins) < 5:
		raise SugarProjectionE2eError("projection SVG lacks its expected labeled structure")
	if not root.findall(".//{http://www.w3.org/2000/svg}path"):
		raise SugarProjectionE2eError("projection SVG lacks vector molecular ink")
	return origins


def beta_d_fructofuranose_smiles() -> str:
	"""Load the shipped beta-D-fructofuranose record used by the CLI proof."""
	data = yaml.safe_load(BIOMOLECULES_PATH.read_text(encoding="utf-8"))
	if type(data) is not dict:
		raise SugarProjectionE2eError("biomolecule reference data is not a mapping")
	record = data["carbs"]["monosaccharides"]["beta-D-fructofuranose"]
	if type(record) is not dict or type(record["smiles"]) is not str:
		raise SugarProjectionE2eError("beta-D-fructofuranose lacks a SMILES record")
	return record["smiles"]


def aldohexose_positions(svg: str) -> dict[int, tuple[float, float]]:
	"""Recover bare pyranose vertices from their vertical substituent bonds."""
	root = lxml.etree.fromstring(svg.encode("utf-8"), parser=_XML_PARSER)
	positions = source_origins(svg)
	# Bond source order follows the 12 atoms in the glucose and allose inputs.
	for center, ligand, order in ((4, 5, 16), (6, 7, 18), (8, 9, 20), (10, 11, 22), (2, 1, 13)):
		line = root.find(f".//{{*}}g[@data-ferrum-source-order='{order}']/{{*}}line")
		if center in positions or line is None:
			raise SugarProjectionE2eError(f"aldohexose lost its skeletal vertex {center}")
		ends = visible_endpoints(line, "aldohexose")
		if any(not math.isclose(end[0], positions[ligand][0]) for end in ends):
			raise SugarProjectionE2eError(f"aldohexose arm {center} is off axis")
		positions[center] = max(ends, key=lambda end: math.dist(end, positions[ligand]))
	return positions


def require_vertical_side(
		positions: dict[int, tuple[float, float]],
		center: int,
		ligand: int,
		below: bool,
		label: str,
		) -> None:
	"""Require a named Haworth ligand to remain above or below its ring carbon."""
	dy = positions[ligand][1] - positions[center][1]
	if dy == 0 or (dy > 0) != below:
		raise SugarProjectionE2eError(f"{label} has the wrong projection face")


def require_glucose_haworth_faces(alpha: str, beta: str) -> None:
	"""Require the four D-glucose sides and its sole alpha/beta inversion."""
	alpha_positions = aldohexose_positions(alpha)
	beta_positions = aldohexose_positions(beta)
	# Source atom order comes from the public isomeric SMILES constants above.
	for positions, label, anomeric_below in (
		(alpha_positions, "alpha-D-glucopyranose", True),
		(beta_positions, "beta-D-glucopyranose", False),
	):
		require_vertical_side(positions, 4, 5, anomeric_below, f"{label} C1-OH")
		require_vertical_side(positions, 6, 7, True, f"{label} C2-OH")
		require_vertical_side(positions, 8, 9, False, f"{label} C3-OH")
		require_vertical_side(positions, 10, 11, True, f"{label} C4-OH")
		require_vertical_side(positions, 2, 1, False, f"{label} C5-CH2OH")


def visible_endpoints(element: lxml.etree._Element, label: str) -> tuple[tuple[float, float], ...]:
	"""Read a visible single-bond primitive's two scene-space endpoints."""
	name = lxml.etree.QName(element).localname
	if name == "line":
		coordinates = tuple(
			float(element.attrib[attribute])
			for attribute in ("x1", "y1", "x2", "y2")
		)
	elif name == "path":
		match = _MOVE_LINE.fullmatch(element.attrib.get("d", ""))
		if match is None:
			raise SugarProjectionE2eError(f"{label} has a non-linear single-bond path")
		coordinates = tuple(float(value) for value in match.groups())
	else:
		raise SugarProjectionE2eError(f"{label} has a non-stroked single-bond primitive")
	if not all(math.isfinite(value) for value in coordinates):
		raise SugarProjectionE2eError(f"{label} has non-finite single-bond geometry")
	return ((coordinates[0], coordinates[1]), (coordinates[2], coordinates[3]))


def nearest_origin(point: tuple[float, float], origins: dict[int, tuple[float, float]]) -> tuple[int, float]:
	"""Return the source atom nearest to one visible bond endpoint."""
	return min(
		(
			(source_order, math.dist(point, origin))
			for source_order, origin in origins.items()
		),
		key=lambda item: item[1],
	)


def require_visible_source_bonds(
		svg: str, expected: int, label: str, contiguous: bool = True,
		allow_multiple_strokes: bool = False,
		) -> None:
	"""Require each source bond to publish one geometric SVG connection."""
	root = lxml.etree.fromstring(svg.encode("utf-8"), parser=_XML_PARSER)
	origins = source_origins(svg)
	atom_count = len(origins)
	expected_orders = set(range(atom_count, atom_count + expected))
	groups = {
		int(group.attrib["data-ferrum-source-order"]): group
		for group in root.findall(".//{http://www.w3.org/2000/svg}g")
		if group.attrib.get("data-ferrum-space") == "scene"
	}
	if len(groups) != expected or (contiguous and set(groups) != expected_orders):
		raise SugarProjectionE2eError(
			f"{label} published {len(groups)} source bond groups, expected {expected}"
		)
	for source_order, group in groups.items():
		ink = [
			element for element in group
			if lxml.etree.QName(element).localname in {"line", "path"}
			and float(element.attrib.get("stroke-width", "0")) > 0.0
		]
		if not ink or (not allow_multiple_strokes and len(ink) != 1):
			raise SugarProjectionE2eError(
				f"{label} source bond {source_order} lacks visible ink"
			)
		first, second = visible_endpoints(ink[0], f"{label} source bond {source_order}")
		first_atom, first_distance = nearest_origin(first, origins)
		second_atom, second_distance = nearest_origin(second, origins)
		bond_length = math.dist(first, second)
		maximum_gap = max(12.0, bond_length * 0.35)
		if first_atom == second_atom or max(first_distance, second_distance) > maximum_gap:
			raise SugarProjectionE2eError(
				f"{label} source bond {source_order} does not join two atom glyphs"
			)


def haworth_cases() -> tuple[tuple[str, str, int, int], ...]:
	"""Share structures, total bonds and ring counts with the ink audit."""
	return (
		("alpha_glucose", ALPHA_GLUCOSE, 12, 1),
		("beta_glucose", BETA_GLUCOSE, 12, 1),
		("alpha_l_allose", ALPHA_L_ALLOSE, 12, 1),
		("beta_galactose", BETA_GALACTOSE, 12, 1),
		("ribose", RIBOSE, 10, 1),
		("deoxyribose", DEOXYRIBOSE, 9, 1),
		("alpha_fructofuranose", ALPHA_FRUCTOSE, 12, 1),
		("beta_fructofuranose", beta_d_fructofuranose_smiles(), 12, 1),
		("sucrose", SUCROSE, 24, 2),
		("maltose", MALTOSE, 24, 2),
		("lactose", LACTOSE, 24, 2),
		("isomaltose", ISOMALTOSE, 24, 2),
		("alpha_maltotriose", MALTOTRIOSE, 36, 3),
		("glycogen_branch", GLYCOGEN_BRANCH, 36, 3),
		("glycogen_fragment", GLYCOGEN_FRAGMENT.read_text(encoding="ascii").strip(), 72, 6),
		("beta_cellotetraose", BETA_CELLOTETRAOSE, 48, 4),
	)


def check_haworth(ferrum: Path, temp: Path) -> None:
	"""Cover configured mono-, linked-, and branched carbohydrate structures."""
	drawings = {}
	for name, smiles, bond_count, rings in haworth_cases():
		svg = invoke(ferrum, "haworth", smiles, temp / f"{name}.svg")
		root = lxml.etree.fromstring(svg.encode("utf-8"), parser=_XML_PARSER)
		scene = root.findall(".//{*}g[@data-ferrum-space='scene']")
		# A connected graph with R independent rings has E - R + 1 atoms.
		atom_count = bond_count - rings + 1
		if max(int(group.attrib["data-ferrum-source-order"]) for group in scene) >= atom_count + bond_count:
			raise SugarProjectionE2eError(f"{name} has unexpected bond identities")
		front = [path for group in scene for path in group.findall("{*}path")]
		shoulders = [path for path in front if path.attrib.get("fill") not in (None, "none")]
		if len(front) != 3 * rings or len(shoulders) != 2 * rings:
			raise SugarProjectionE2eError(f"{name} lost the front stroke or its two tapered shoulders")
		drawings[name] = svg
	alpha = drawings["alpha_glucose"]
	beta = drawings["beta_glucose"]
	require_glucose_haworth_faces(alpha, beta)
	# In L-allose the back CH2OH and both front hydroxyls project into the ring.
	allose = aldohexose_positions(drawings["alpha_l_allose"])
	require_vertical_side(allose, 2, 1, True, "alpha-L-allopyranose C5-CH2OH")
	for center in (4, 6, 8, 10):
		require_vertical_side(allose, center, center + 1, False, "alpha-L-allopyranose OH")


def check_fischer(ferrum: Path, temp: Path) -> None:
	"""Cover aldose and ketose Fischer forms through the public CLI."""
	svg = invoke(ferrum, "fischer", OPEN_GLUCOSE, temp / "d_glucose_fischer.svg")
	positions = source_origins(svg)
	origins = positions.values()
	x_values = {round(origin[0], 3) for origin in origins}
	y_values = {round(origin[1], 3) for origin in origins}
	if len(x_values) < 3 or len(y_values) < 6:
		raise SugarProjectionE2eError("Fischer projection omitted horizontal stereochemical arms")
	if positions[0][1] >= positions[1][1] or positions[11][0] <= positions[10][0]:
		raise SugarProjectionE2eError("Fischer D-glucose lost CHO-to-CH2OH termini")
	for carbon, oxygen, expected_right in ((2, 3, True), (4, 5, False), (6, 7, True), (8, 9, True)):
		if (positions[oxygen][0] > positions[carbon][0]) != expected_right:
			raise SugarProjectionE2eError("Fischer D-glucose OH sides are not R/L/R/R")
	for name, smiles, sides in KETOSE_CASES:
		svg = invoke(ferrum, "fischer", smiles, temp / f"{name}_fischer.svg")
		require_ketose_fischer(svg, name, sides)
	dihydroxyacetone = invoke(
		ferrum, "fischer", DIHYDROXYACETONE, temp / "dihydroxyacetone_fischer.svg",
	)
	require_dihydroxyacetone_fischer(dihydroxyacetone)


def require_ketose_fischer(
		svg: str, name: str, expected_right: tuple[bool, bool, bool],
		) -> None:
	"""Require a C2 ketose chain and its C3-C5 Fischer hydroxyl sides."""
	positions = source_origins(svg)
	top_carbon, carbonyl, carbonyl_oxygen, top_oxygen = 2, 1, 0, 3
	if not (
		positions[top_carbon][1] < positions[carbonyl][1]
		and positions[carbonyl_oxygen][1] == positions[carbonyl][1]
		and positions[top_oxygen][1] == positions[top_carbon][1]
		and positions[carbonyl_oxygen][0] > positions[carbonyl][0]
		and positions[top_oxygen][0] > positions[top_carbon][0]
	):
		raise SugarProjectionE2eError(f"{name} lost its top CH2OH-C2=O Fischer geometry")
	for carbon, oxygen, right in zip((4, 6, 8), (5, 7, 9), expected_right, strict=True):
		if (positions[oxygen][0] > positions[carbon][0]) != right:
			raise SugarProjectionE2eError(f"{name} has an incorrect Fischer hydroxyl side")
	if not positions[8][1] < positions[10][1] == positions[11][1]:
		raise SugarProjectionE2eError(f"{name} lost its lower CH2OH terminus")
	require_visible_source_bonds(
		svg, 14, name, contiguous=False, allow_multiple_strokes=True,
	)


def require_dihydroxyacetone_fischer(svg: str) -> None:
	"""Require the achiral ketotriose to retain its central carbonyl geometry."""
	positions = source_origins(svg)
	if not (
		positions[2][1] < positions[1][1] < positions[4][1]
		and positions[0][1] == positions[1][1]
		and positions[3][1] == positions[2][1]
		and positions[5][1] == positions[4][1]
	):
		raise SugarProjectionE2eError("dihydroxyacetone lost its central ketone or termini")
	require_visible_source_bonds(
		svg, 5, "dihydroxyacetone", allow_multiple_strokes=True,
	)


def check_chair(ferrum: Path, temp: Path) -> None:
	"""Cover both configured glucopyranose chair forms through the public CLI."""
	alpha = invoke(ferrum, "chair", ALPHA_GLUCOSE, temp / "alpha_glucose_chair.svg")
	beta = invoke(ferrum, "chair", BETA_GLUCOSE, temp / "beta_glucose_chair.svg")
	for name, svg in (("alpha_glucose_chair", alpha), ("beta_glucose_chair", beta)):
		origins = source_origins(svg).values()
		x_values = {round(origin[0], 3) for origin in origins}
		y_values = {round(origin[1], 3) for origin in origins}
		if len(x_values) < 5 or len(y_values) < 4:
			raise SugarProjectionE2eError(
				f"{name} did not expose a non-planar six-membered chair"
			)
		require_visible_source_bonds(svg, 12, name)
	require_vertical_side(source_origins(alpha), 4, 5, True, "alpha chair C1-OH")
	require_vertical_side(source_origins(beta), 4, 5, False, "beta chair C1-OH")


def main() -> int:
	"""Run Fischer and chair checks. The Haworth audit runs check_haworth once."""
	args = parse_args()
	ferrum = args.ferrum.resolve()
	if not ferrum.is_file():
		raise SugarProjectionE2eError("--ferrum must name a staged Ferrum executable")
	with tempfile.TemporaryDirectory(prefix="ferrum-sugar-projection-e2e-") as temporary:
		temp = Path(temporary).resolve()
		check_fischer(ferrum, temp)
		check_chair(ferrum, temp)
	print(json.dumps({"schema": "ferrum-sugar-projection-e2e-v1", "status": "ok"}))
	return 0


if __name__ == "__main__":
	try:
		raise SystemExit(main())
	except (OSError, SugarProjectionE2eError, ValueError, lxml.etree.XMLSyntaxError) as error:
		print(f"sugar projection E2E error: {error}", file=sys.stderr)
		raise SystemExit(1)
