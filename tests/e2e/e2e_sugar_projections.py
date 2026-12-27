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


ALPHA_GLUCOSE = "OC[C@H]1O[C@H](O)[C@H](O)[C@@H](O)[C@@H]1O"
BETA_GLUCOSE = "OC[C@H]1O[C@@H](O)[C@H](O)[C@@H](O)[C@@H]1O"
RIBOSE = "OC[C@H]1O[C@@H](O)[C@H](O)[C@@H]1O"
DEOXYRIBOSE = "OC[C@H]1O[C@@H](O)C[C@@H]1O"
SUCROSE = "OC[C@H]1O[C@@](CO)(O[C@H]2O[C@H](CO)[C@@H](O)[C@H](O)[C@H]2O)[C@@H](O)[C@@H]1O"
MALTOSE = "OC[C@H]1O[C@H](O[C@H]2[C@H](O)[C@@H](O)[C@H](O)O[C@@H]2CO)[C@H](O)[C@@H](O)[C@@H]1O"
LACTOSE = "OC[C@H]1O[C@@H](O[C@H]2[C@H](O)[C@@H](O)[C@H](O)O[C@@H]2CO)[C@H](O)[C@@H](O)[C@H]1O"
ISOMALTOSE = (
	"OC[C@H]1O[C@H](OC[C@H]2O[C@@H](O)[C@H](O)[C@@H](O)[C@@H]2O)"
	"[C@H](O)[C@@H](O)[C@@H]1O"
)
OPEN_GLUCOSE = "O=C[C@H](O)[C@@H](O)[C@H](O)[C@H](O)CO"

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


def atom_origins(svg: str) -> tuple[tuple[float, float], ...]:
	"""Read public atom-local SVG origins and reject malformed drawing geometry."""
	root = lxml.etree.fromstring(svg.encode("utf-8"), parser=_XML_PARSER)
	if root.tag != _SVG:
		raise SugarProjectionE2eError("projection output is not an SVG document")
	view_box = root.attrib.get("viewBox", "").split()
	if len(view_box) != 4 or not all(math.isfinite(float(value)) for value in view_box):
		raise SugarProjectionE2eError("projection SVG has no finite viewport")
	origins = []
	for group in root.findall(".//{http://www.w3.org/2000/svg}g"):
		if group.attrib.get("data-ferrum-space") != "atom-local":
			continue
		match = _TRANSLATE.fullmatch(group.attrib.get("transform", ""))
		if match is None:
			raise SugarProjectionE2eError("atom-local SVG group lacks a finite translation")
		origin = tuple(float(value) for value in match.groups())
		if not all(math.isfinite(value) for value in origin):
			raise SugarProjectionE2eError("projection SVG emitted a non-finite atom origin")
		origins.append(origin)
	if len(origins) < 5:
		raise SugarProjectionE2eError("projection SVG lacks its expected labeled structure")
	if not root.findall(".//{http://www.w3.org/2000/svg}path"):
		raise SugarProjectionE2eError("projection SVG lacks vector molecular ink")
	return tuple(origins)


def source_origins(svg: str) -> dict[int, tuple[float, float]]:
	"""Read the public source-order to atom-origin mapping from one SVG."""
	root = lxml.etree.fromstring(svg.encode("utf-8"), parser=_XML_PARSER)
	origins = {}
	for group in root.findall(".//{http://www.w3.org/2000/svg}g"):
		if group.attrib.get("data-ferrum-space") != "atom-local":
			continue
		match = _TRANSLATE.fullmatch(group.attrib.get("transform", ""))
		if match is None:
			raise SugarProjectionE2eError("atom-local SVG group lacks a source translation")
		source_order = int(group.attrib["data-ferrum-source-order"])
		origins[source_order] = tuple(float(value) for value in match.groups())
	return origins


def scene_stroke_widths(svg: str) -> tuple[float, ...]:
	"""Read the visible scene-bond widths without inspecting projection internals."""
	root = lxml.etree.fromstring(svg.encode("utf-8"), parser=_XML_PARSER)
	widths = []
	for group in root.findall(".//{http://www.w3.org/2000/svg}g"):
		if group.attrib.get("data-ferrum-space") != "scene":
			continue
		for element in group:
			width = float(element.attrib.get("stroke-width", "0"))
			if width > 0.0:
				widths.append(width)
	return tuple(widths)


def require_haworth_front_bonds(svg: str) -> None:
	"""Require three front strokes visibly wider than ordinary ring strokes."""
	widths = scene_stroke_widths(svg)
	ordinary = min(widths, default=0.0)
	heavy = [width for width in widths if width >= ordinary * 4.0]
	if ordinary <= 0.0 or len(heavy) != 3:
		raise SugarProjectionE2eError("Haworth glucose omitted its three visible front bonds")


def require_distinct(first: str, second: str, label: str) -> None:
	"""Require an anomer or deoxy pair to remain visually distinguishable."""
	if first == second:
		raise SugarProjectionE2eError(f"{label} produced identical SVG output")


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


def require_visible_source_bonds(svg: str, expected: int, label: str) -> None:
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
	if set(groups) != expected_orders:
		raise SugarProjectionE2eError(
			f"{label} published {len(groups)} source bond groups, expected {expected}"
		)
	for source_order, group in groups.items():
		ink = [
			element for element in group
			if lxml.etree.QName(element).localname in {"line", "path"}
			and float(element.attrib.get("stroke-width", "0")) > 0.0
		]
		if len(ink) != 1:
			raise SugarProjectionE2eError(
				f"{label} source bond {source_order} lacks one visible stroke"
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


def check_haworth(ferrum: Path, temp: Path) -> None:
	"""Cover configured mono-, linked-, and branched carbohydrate structures."""
	alpha = invoke(ferrum, "haworth", ALPHA_GLUCOSE, temp / "alpha_glucose.svg")
	beta = invoke(ferrum, "haworth", BETA_GLUCOSE, temp / "beta_glucose.svg")
	require_distinct(alpha, beta, "alpha and beta glucopyranose Haworth projections")
	require_haworth_front_bonds(alpha)
	require_haworth_front_bonds(beta)
	for name, smiles, bond_count in (
		("alpha_glucose", ALPHA_GLUCOSE, 12),
		("beta_glucose", BETA_GLUCOSE, 12),
		("ribose", RIBOSE, 10),
		("deoxyribose", DEOXYRIBOSE, 9),
		("sucrose", SUCROSE, 24),
		("maltose", MALTOSE, 24),
		("lactose", LACTOSE, 24),
		("isomaltose_alpha_1_6", ISOMALTOSE, 24),
	):
		if name == "alpha_glucose":
			svg = alpha
		elif name == "beta_glucose":
			svg = beta
		else:
			svg = invoke(ferrum, "haworth", smiles, temp / f"{name}.svg")
		atom_origins(svg)
		require_visible_source_bonds(svg, bond_count, name)


def check_fischer(ferrum: Path, temp: Path) -> None:
	"""Cover the full D-glucose open-chain public workflow."""
	svg = invoke(ferrum, "fischer", OPEN_GLUCOSE, temp / "d_glucose_fischer.svg")
	origins = atom_origins(svg)
	x_values = {round(origin[0], 3) for origin in origins}
	y_values = {round(origin[1], 3) for origin in origins}
	if len(x_values) < 3 or len(y_values) < 6:
		raise SugarProjectionE2eError("Fischer projection omitted horizontal stereochemical arms")
	positions = source_origins(svg)
	for carbon, oxygen, expected_right in ((2, 3, True), (4, 5, False), (6, 7, True), (8, 9, True)):
		if (positions[oxygen][0] > positions[carbon][0]) != expected_right:
			raise SugarProjectionE2eError("Fischer D-glucose OH sides are not R/L/R/R")


def check_chair(ferrum: Path, temp: Path) -> None:
	"""Cover both configured glucopyranose chair forms through the public CLI."""
	alpha = invoke(ferrum, "chair", ALPHA_GLUCOSE, temp / "alpha_glucose_chair.svg")
	beta = invoke(ferrum, "chair", BETA_GLUCOSE, temp / "beta_glucose_chair.svg")
	require_distinct(alpha, beta, "alpha and beta glucopyranose chair projections")
	for name, svg in (("alpha_glucose_chair", alpha), ("beta_glucose_chair", beta)):
		origins = atom_origins(svg)
		x_values = {round(origin[0], 3) for origin in origins}
		y_values = {round(origin[1], 3) for origin in origins}
		if len(x_values) < 5 or len(y_values) < 4:
			raise SugarProjectionE2eError(
				f"{name} did not expose a non-planar six-membered chair"
			)
		require_visible_source_bonds(svg, 12, name)


def main() -> int:
	"""Run the stable public CLI carbohydrate-projection corpus."""
	args = parse_args()
	ferrum = args.ferrum.resolve()
	if not ferrum.is_file():
		raise SugarProjectionE2eError("--ferrum must name a staged Ferrum executable")
	with tempfile.TemporaryDirectory(prefix="ferrum-sugar-projection-e2e-") as temporary:
		temp = Path(temporary).resolve()
		check_haworth(ferrum, temp)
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
