"""Protect visible stereochemistry and carbohydrate depictions in the staged CLI."""

from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
import subprocess
import sys
import tempfile

import lxml.etree


ALPHA = "OC[C@H]1O[C@H](O)[C@H](O)[C@@H](O)[C@@H]1O"
BETA = "OC[C@H]1O[C@@H](O)[C@H](O)[C@@H](O)[C@@H]1O"
R_ISOMER = "C[C@H](O)F"
S_ISOMER = "C[C@@H](O)F"
R_IBUPROFEN = "C[C@H](C1=CC=C(C=C1)CC(C)C)C(=O)O"
S_IBUPROFEN = "C[C@@H](C1=CC=C(C=C1)CC(C)C)C(=O)O"
ATP = (
	"C1=NC(=C2C(=N1)N(C=N2)[C@H]3[C@@H]([C@@H]([C@H](O3)COP(=O)"
	"([O-])OP(=O)([O-])OP(=O)([O-])[O-])O)O)N"
)
ATP_FIXTURE = Path(__file__).resolve().parents[2] / "examples/structures/atp_neutral_acid.cdml"
EMPTY_CDML = '<cdml xmlns="urn:ferrum:cdml"/>'
XML_PARSER = lxml.etree.XMLParser(
	load_dtd=False,
	resolve_entities=False,
	no_network=True,
	huge_tree=False,
)


#============================================
class StereoDepictionE2eError(RuntimeError):
	"""Report a lost public chemistry depiction contract."""


#============================================
def parse_arguments() -> argparse.Namespace:
	"""Parse the staged Ferrum executable path."""
	parser = argparse.ArgumentParser(description=__doc__)
	parser.add_argument("--ferrum", type=Path, required=True)
	return parser.parse_args()


#============================================
def run(
		ferrum: Path, *arguments: str, input_text: str = "",
		) -> subprocess.CompletedProcess[str]:
	"""Run one public CLI command with captured standard streams."""
	return subprocess.run(
		[str(ferrum), *arguments],
		input=input_text,
		text=True,
		stdout=subprocess.PIPE,
		stderr=subprocess.PIPE,
		check=False,
	)


#============================================
def require_success(result: subprocess.CompletedProcess[str], label: str) -> None:
	"""Require a quiet public command success."""
	if result.returncode != 0 or result.stderr:
		raise StereoDepictionE2eError(
			f"{label} failed: {result.returncode}: {result.stderr.strip()}"
		)


#============================================
def xml(text: str, label: str) -> lxml.etree._Element:
	"""Parse CLI XML while disabling external resolution."""
	try:
		return lxml.etree.fromstring(text.encode("utf-8"), parser=XML_PARSER)
	except lxml.etree.XMLSyntaxError as error:
		raise StereoDepictionE2eError(f"{label} emitted invalid XML: {error.msg}") from error


#============================================
def convert_cdml(ferrum: Path, directory: Path, name: str, smiles: str) -> Path:
	"""Convert one isomeric SMILES input into CDML through the public CLI."""
	source = directory / f"{name}.smi"
	destination = directory / f"{name}.cdml"
	source.write_text(smiles + "\n", encoding="utf-8")
	result = run(ferrum, "convert", str(source), "--to", "cdml", "-o", str(destination))
	require_success(result, f"convert {name} to CDML")
	if result.stdout or not destination.is_file():
		raise StereoDepictionE2eError(f"convert {name} did not publish CDML")
	return destination


#============================================
def molblock_bond_count(ferrum: Path, source: Path) -> int:
	"""Read the public V2000 graph edge count without freezing serialized output."""
	result = run(ferrum, "convert", str(source), "--to", "molblock_v2000", "-o", "-")
	require_success(result, f"convert {source.name} to V2000")
	lines = result.stdout.splitlines()
	if len(lines) < 4:
		raise StereoDepictionE2eError(f"V2000 {source.name} omitted its counts line")
	try:
		return int(lines[3][3:6])
	except ValueError as error:
		raise StereoDepictionE2eError(f"V2000 {source.name} has invalid bond count") from error


#============================================
def render_svg(ferrum: Path, document: Path, *options: str) -> str:
	"""Render one CDML document to SVG through the ordinary CLI."""
	result = run(ferrum, "render", str(document), *options, "--to", "svg")
	require_success(result, f"render {document.name}")
	if not result.stdout.startswith("<svg "):
		raise StereoDepictionE2eError(f"render {document.name} omitted SVG")
	return result.stdout


#============================================
def standard_inchi(ferrum: Path, source: Path, label: str) -> str:
	"""Return a public standard InChI for one interchangeable document."""
	result = run(ferrum, "convert", str(source), "--to", "inchi_standard", "-o", "-")
	require_success(result, f"convert {label} to standard InChI")
	inchi = result.stdout.strip()
	if not inchi.startswith("InChI=1S/"):
		raise StereoDepictionE2eError(f"{label} omitted a standard InChI")
	return inchi


#============================================
def write_and_open_v2000(ferrum: Path, directory: Path, name: str) -> Path:
	"""Write and reopen one V2000 record through the public CLI."""
	sdf = directory / f"{name}.sdf"
	result = run(
		ferrum, "convert", str(directory / f"{name}.smi"), "--to",
		"molblock_v2000", "-o", str(sdf),
	)
	require_success(result, f"write {name} SDF")
	opened = directory / f"{name}.open.cdml"
	result = run(ferrum, "open", str(sdf), "-o", str(opened))
	require_success(result, f"open {name} SDF")
	return opened


#============================================
def reverse_smiles_inchi(ferrum: Path, document: Path, label: str) -> str:
	"""Round-trip CDML through the public SMILES writer before comparing InChI."""
	result = run(ferrum, "convert", str(document), "--to", "smiles", "-o", "-")
	require_success(result, f"convert {label} CDML to SMILES")
	smiles = result.stdout.strip()
	if not smiles:
		raise StereoDepictionE2eError(f"{label} CDML conversion omitted SMILES")
	reversed_source = document.with_suffix(".reverse.smi")
	reversed_source.write_text(smiles + "\n", encoding="utf-8")
	return standard_inchi(ferrum, reversed_source, f"reverse SMILES {label}")


#============================================
def stereochemical_facts(document: str, expected: int, label: str) -> tuple[str, ...]:
	"""Require chemical stereo semantics and visible wedge or hash projection."""
	root = xml(document, label)
	centers = root.xpath("//*[local-name()='stereoSemantics']/*[local-name()='tetrahedral']")
	directed = root.xpath(
		"//*[local-name()='stereoDepictions']/*[local-name()='tetrahedralDirectedBond']"
	)
	if len(centers) != expected or len(directed) != expected:
		raise StereoDepictionE2eError(
			f"{label} has {len(centers)} centers and {len(directed)} directed bonds, "
			f"expected {expected}"
		)
	if any(item.attrib.get("presentation") not in {"w1", "h1"} for item in directed):
		raise StereoDepictionE2eError(f"{label} used a non-directed stereo presentation")
	return tuple(item.attrib.get("parity", "") for item in centers)


#============================================
def stereo_ink_signature(svg: str, label: str) -> tuple[tuple[str, str], ...]:
	"""Read wedge and hash primitives without freezing complete SVG bytes."""
	root = xml(svg, label)
	signature = []
	for group in root.xpath("//*[local-name()='g'][@data-ferrum-space='scene']"):
		source_order = group.attrib["data-ferrum-source-order"]
		filled_paths = group.xpath("./*[local-name()='path'][@fill-rule='evenodd']")
		lines = group.xpath("./*[local-name()='line']")
		if filled_paths:
			signature.append((source_order, "wedge"))
		elif len(lines) > 2:
			signature.append((source_order, "hash"))
	if not signature:
		raise StereoDepictionE2eError(f"{label} omitted visible wedge or hash ink")
	return tuple(signature)


#============================================
def scene_source_orders(svg: str, label: str) -> tuple[str, ...]:
	"""Read stable molecular source order without presentation overlays."""
	root = xml(svg, label)
	orders = tuple(
		group.attrib["data-ferrum-source-order"]
		for group in root.xpath("//*[local-name()='g'][@data-ferrum-space='scene']")
	)
	if not orders:
		raise StereoDepictionE2eError(f"{label} omitted molecular scene ink")
	return orders


#============================================
def require_single_anomeric_difference(
		first: tuple[str, ...], second: tuple[str, ...], label: str,
		) -> None:
	"""Require glucose forms to invert exactly their anomeric center."""
	if len(first) != len(second):
		raise StereoDepictionE2eError(f"{label} changed the stereo-center count")
	differences = sum(left != right for left, right in zip(first, second, strict=True))
	if differences != 1:
		raise StereoDepictionE2eError(
			f"{label} changed {differences} glucose centers instead of only C1"
		)


#============================================
def check_stereo_roundtrip(ferrum: Path, directory: Path) -> None:
	"""Keep direct and SDF routes chemically and visibly stereospecific."""
	ink = {}
	parities = {}
	for name, smiles, centers in (
		("alpha", ALPHA, 5),
		("beta", BETA, 5),
		("r", R_ISOMER, 1),
		("s", S_ISOMER, 1),
		("ibuprofen_r", R_IBUPROFEN, 1),
		("ibuprofen_s", S_IBUPROFEN, 1),
		("atp", ATP, 4),
	):
		document = convert_cdml(ferrum, directory, name, smiles)
		atoms, bonds = atoms_and_bonds(document.read_text(encoding="utf-8"))
		if len(bonds) != molblock_bond_count(ferrum, directory / f"{name}.smi"):
			raise StereoDepictionE2eError(f"convert {name} changed its molecular bond count")
		if not atoms:
			raise StereoDepictionE2eError(f"convert {name} omitted its molecular atoms")
		parities[name] = stereochemical_facts(
			document.read_text(encoding="utf-8"), centers, name,
		)
		ink[name] = stereo_ink_signature(render_svg(ferrum, document), name)
	if parities["alpha"] == parities["beta"] or parities["r"] == parities["s"]:
		raise StereoDepictionE2eError("configured anomer or enantiomer kept the same parity")
	if parities["ibuprofen_r"] == parities["ibuprofen_s"]:
		raise StereoDepictionE2eError("aromatic ibuprofen enantiomers kept the same parity")
	require_single_anomeric_difference(parities["alpha"], parities["beta"], "direct glucose")
	if ink["alpha"] == ink["beta"] or ink["r"] == ink["s"]:
		raise StereoDepictionE2eError("configured anomer or enantiomer kept identical stereo ink")
	if ink["ibuprofen_r"] == ink["ibuprofen_s"]:
		raise StereoDepictionE2eError("aromatic ibuprofen enantiomers rendered identically")

	opened = {
		name: write_and_open_v2000(ferrum, directory, name)
		for name in ("alpha", "beta", "r", "s")
	}
	opened_parities = {
		name: stereochemical_facts(
			document.read_text(encoding="utf-8"), 5 if name in {"alpha", "beta"} else 1,
			f"opened {name} SDF",
		)
		for name, document in opened.items()
	}
	require_single_anomeric_difference(
		opened_parities["alpha"], opened_parities["beta"], "SDF-open glucose",
	)
	if opened_parities["r"] == opened_parities["s"]:
		raise StereoDepictionE2eError("SDF-open R/S enantiomers kept the same parity")
	opened_ink = {
		name: stereo_ink_signature(render_svg(ferrum, document), f"opened {name} SDF")
		for name, document in opened.items()
	}
	if opened_ink["alpha"] == opened_ink["beta"]:
		raise StereoDepictionE2eError("SDF-open glucose anomers kept identical stereo ink")
	if opened_ink["r"] == opened_ink["s"]:
		raise StereoDepictionE2eError("SDF-open R/S enantiomers kept identical stereo ink")

	for name in ("alpha", "beta", "r", "s"):
		expected = standard_inchi(ferrum, directory / f"{name}.smi", f"source {name}")
		actual = reverse_smiles_inchi(ferrum, directory / f"{name}.cdml", name)
		if actual != expected:
			raise StereoDepictionE2eError(f"CDML reverse conversion changed {name} configuration")


#============================================
def atoms_and_bonds(document: str) -> tuple[dict[str, tuple[float, float]], list[tuple[str, str]]]:
	"""Read atom centers and graph edges from one public CDML artifact."""
	root = xml(document, "CDML")
	atoms = {}
	for atom in root.xpath("//*[local-name()='atom']"):
		point = atom.xpath("./*[local-name()='point']")[0]
		atoms[atom.attrib["id"]] = (float(point.attrib["x"]), float(point.attrib["y"]))
	bonds = []
	for bond in root.xpath("//*[local-name()='bond']"):
		bonds.append((bond.attrib["start"], bond.attrib["end"]))
	return atoms, bonds


#============================================
def check_coordinate_scale(
		ferrum: Path, document: Path, label: str,
		) -> tuple[tuple[str, ...], tuple[tuple[str, str], ...]]:
	"""Require scaled coordinates while retaining semantic and visible stereo."""
	coordinated = document.with_suffix(".coords.cdml")
	result = run(ferrum, "coords", str(document), "-o", str(coordinated))
	require_success(result, f"generate {label} coordinates")
	contents = coordinated.read_text(encoding="utf-8")
	atoms, bonds = atoms_and_bonds(contents)
	distances = sorted(math.dist(atoms[first], atoms[second]) for first, second in bonds)
	median = distances[len(distances) // 2]
	if not 25.0 <= median <= 75.0:
		raise StereoDepictionE2eError(f"{label} coordinate bond scale {median} is outside drawing scale")
	if any(x < 12.0 or x > 583.0 or y < 12.0 or y > 829.0 for x, y in atoms.values()):
		raise StereoDepictionE2eError(f"{label} coordinate generation left page margins")
	parity = stereochemical_facts(contents, 5, f"coordinated {label}")
	ink = stereo_ink_signature(render_svg(ferrum, coordinated), f"coordinated {label}")
	return parity, ink


#============================================
def check_coordinate_stereo(ferrum: Path, directory: Path) -> None:
	"""Preserve glucose stereo through direct and SDF coordinate regeneration."""
	direct = {
		name: convert_cdml(ferrum, directory, f"coordinate_{name}", smiles)
		for name, smiles in (("alpha", ALPHA), ("beta", BETA))
	}
	sdf = {name: directory / f"{name}.open.cdml" for name in ("alpha", "beta")}
	for route, documents in (("direct", direct), ("SDF-open", sdf)):
		alpha = check_coordinate_scale(ferrum, documents["alpha"], f"{route} alpha")
		beta = check_coordinate_scale(ferrum, documents["beta"], f"{route} beta")
		require_single_anomeric_difference(alpha[0], beta[0], f"{route} coordinates")
		if alpha[1] == beta[1]:
			raise StereoDepictionE2eError(f"{route} coordinates made alpha and beta stereo ink equal")


#============================================
def protocol(ferrum: Path, request_id: str, operation: dict[str, object]) -> dict[str, object]:
	"""Run one typed public operation-protocol request."""
	request = {
		"schema": "ferrum-operation-request-v1",
		"request_id": request_id,
		"operation": operation,
	}
	result = run(ferrum, "protocol", "run", "-", input_text=json.dumps(request))
	require_success(result, request_id)
	response = json.loads(result.stdout)
	if not isinstance(response, dict) or not isinstance(response.get("outcome"), dict):
		raise StereoDepictionE2eError(f"{request_id} omitted its typed successful outcome")
	return response["outcome"]


#============================================
def segments_cross(
		first: tuple[float, float], second: tuple[float, float],
		third: tuple[float, float], fourth: tuple[float, float],
		) -> bool:
	"""Return whether two nonadjacent open segments cross in the drawing plane."""
	def orientation(
			start: tuple[float, float], end: tuple[float, float], point: tuple[float, float],
			) -> float:
		return (end[0] - start[0]) * (point[1] - start[1]) - (end[1] - start[1]) * (point[0] - start[0])
	return (
		orientation(first, second, third) * orientation(first, second, fourth) < 0.0
		and orientation(third, fourth, first) * orientation(third, fourth, second) < 0.0
	)


#============================================
def check_glucose_catalog(ferrum: Path, directory: Path) -> None:
	"""Require distinct glucose catalog anomers without crossing bonds."""
	graphics = {}
	for name in ("alpha", "beta"):
		fence = protocol(ferrum, f"glucose-{name}-inspect", {
			"kind": "document.inspect", "document": EMPTY_CDML,
		})["document_fence"]
		if not isinstance(fence, dict):
			raise StereoDepictionE2eError("catalog inspection omitted its mutation fence")
		catalog_id = f"biomolecules/carbohydrates/d-glucose/{name}-d-glucopyranose"
		outcome = protocol(ferrum, f"glucose-{name}-insert", {
			"kind": "catalog.insert.v1",
			"document": EMPTY_CDML,
			"expected_revision": fence["expected_revision"],
			"expected_digest_hex": fence["expected_digest_hex"],
			"catalog_id": catalog_id,
			"anchor_x": 200.0,
			"anchor_y": 250.0,
		})
		document = outcome.get("document")
		if not isinstance(document, str):
			raise StereoDepictionE2eError(f"catalog {name} omitted CDML")
		atoms, bonds = atoms_and_bonds(document)
		for index, (first, second) in enumerate(bonds):
			for third, fourth in bonds[index + 1:]:
				if {first, second}.isdisjoint({third, fourth}) and segments_cross(
						atoms[first], atoms[second], atoms[third], atoms[fourth],
					):
					raise StereoDepictionE2eError(f"catalog {name} has crossing bonds")
		destination = directory / f"{name}.catalog.cdml"
		destination.write_text(document, encoding="utf-8")
		graphics[name] = render_svg(ferrum, destination)
	if graphics["alpha"] == graphics["beta"]:
		raise StereoDepictionE2eError("catalog glucose anomers rendered identically")


#============================================
def check_skeletal(ferrum: Path, directory: Path) -> None:
	"""Render native CCO[H] as a connected skeletal hydroxyl structure."""
	document = convert_cdml(ferrum, directory, "ethanol", "CCO[H]")
	svg = render_svg(ferrum, document, "--skeletal")
	if svg.count("<line ") < 2:
		raise StereoDepictionE2eError("skeletal rendering omitted hidden-carbon bonds")
	root = xml(svg, "skeletal ethanol")
	text_paths = root.xpath(
		"//*[local-name()='g'][@data-ferrum-space='atom-local']"
		"/*[@data-ferrum-operation='text']/*[local-name()='path']"
	)
	if len(text_paths) != 2 or sum(path.attrib["d"].count("M") for path in text_paths) < 3:
		raise StereoDepictionE2eError("skeletal CCO[H] did not render an OH glyph")


#============================================
def check_static_highlights(ferrum: Path) -> None:
	"""Render dynamic ATP targets with typed atom and bond CLI highlight flags."""
	document = ATP_FIXTURE
	if not document.is_file():
		raise StereoDepictionE2eError("configured ATP highlight fixture is missing")
	root = xml(document.read_text(encoding="utf-8"), "highlighted ATP")
	phosphorus = root.xpath("//*[local-name()='atom'][@name='P']")
	if len(phosphorus) != 3:
		raise StereoDepictionE2eError("ATP CDML did not expose three phosphorus atoms")
	phosphorus_ids = [atom.attrib["id"] for atom in phosphorus]
	bond = next(
		(
			candidate for candidate in root.xpath("//*[local-name()='bond']")
			if candidate.attrib["start"] in phosphorus_ids
			or candidate.attrib["end"] in phosphorus_ids
		),
		None,
	)
	if bond is None:
		raise StereoDepictionE2eError("ATP CDML did not expose a phosphorus bond")
	plain = render_svg(ferrum, document, "--skeletal")
	colors = ("F9B233", "7DCAB5", "EB7DA6")
	options = ["--skeletal"]
	for atom_id, color in zip(phosphorus_ids, colors, strict=True):
		options.extend(("--highlight-atom", f"{atom_id}={color}"))
	options.extend(("--highlight-bond", f"{bond.attrib['id']}={colors[0]}"))
	highlighted = render_svg(ferrum, document, *options)
	if scene_source_orders(plain, "plain ATP") != scene_source_orders(highlighted, "highlighted ATP"):
		raise StereoDepictionE2eError("static highlights changed unhighlighted molecular scene ink")
	for color in colors:
		if f"#{color.lower()}" not in highlighted:
			raise StereoDepictionE2eError(f"static ATP highlight omitted #{color.lower()}")


#============================================
def main() -> int:
	"""Exercise the public CLI stereo and depiction contract end to end."""
	arguments = parse_arguments()
	ferrum = arguments.ferrum.resolve()
	if not ferrum.is_file():
		raise StereoDepictionE2eError("--ferrum must name an existing executable")
	with tempfile.TemporaryDirectory(prefix="ferrum-stereo-e2e-") as temporary:
		directory = Path(temporary).resolve()
		check_stereo_roundtrip(ferrum, directory)
		check_coordinate_stereo(ferrum, directory)
		check_glucose_catalog(ferrum, directory)
		check_skeletal(ferrum, directory)
		check_static_highlights(ferrum)
	print('{"schema":"ferrum-stereo-depiction-e2e-v1","status":"ok"}')
	return 0


if __name__ == "__main__":
	try:
		raise SystemExit(main())
	except StereoDepictionE2eError as error:
		print(f"stereo depiction E2E error: {error}", file=sys.stderr)
		raise SystemExit(1)
