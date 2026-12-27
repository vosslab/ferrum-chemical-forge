"""Measure slide-scale POPC bond ink through the public Ferrum CLI."""

# Standard Library
import argparse
import math
from pathlib import Path
import subprocess
import tempfile

# Third-party modules
import lxml.etree


POPC = (
	"CCCCCCCCCCCCCCCC(=O)OC[C@H](COP(=O)([O-])OCC[N+](C)(C)C)OC(=O)"
	"CCCCCCC/C=C\\CCCCCCCC"
)
CDML_NAMESPACE = "urn:ferrum:cdml"
PAGE_WIDTH = 595.2755905511812
SLIDE_PANEL_WIDTH = 680.0
LINE_WIDTH = 2.0
LANE_GAP = 8.0
XML_PARSER = lxml.etree.XMLParser(
	load_dtd=False,
	resolve_entities=False,
	no_network=True,
	huge_tree=False,
)


#============================================
class LipidStrokeE2eError(RuntimeError):
	"""Report one lost slide-scale POPC depiction contract."""


#============================================
def parse_arguments() -> argparse.Namespace:
	"""Read the staged Ferrum executable path."""
	parser = argparse.ArgumentParser(description=__doc__)
	parser.add_argument("--ferrum", type=Path, required=True)
	return parser.parse_args()


#============================================
def run(ferrum: Path, *arguments: str) -> subprocess.CompletedProcess[str]:
	"""Run one public CLI command with captured standard streams."""
	return subprocess.run(
		[str(ferrum), *arguments],
		text=True,
		stdout=subprocess.PIPE,
		stderr=subprocess.PIPE,
		check=False,
	)


#============================================
def require_success(result: subprocess.CompletedProcess[str], label: str) -> None:
	"""Require one public command to succeed."""
	if result.returncode != 0:
		raise LipidStrokeE2eError(
			f"{label} failed: {result.returncode}: {result.stderr.strip()}"
		)


#============================================
def parse_xml(text: str, label: str) -> lxml.etree._Element:
	"""Parse trusted CLI XML without external entity resolution."""
	try:
		return lxml.etree.fromstring(text.encode("utf-8"), parser=XML_PARSER)
	except lxml.etree.XMLSyntaxError as error:
		raise LipidStrokeE2eError(f"{label} emitted invalid XML: {error.msg}") from error


#============================================
def prepared_cdml(ferrum: Path, directory: Path) -> Path:
	"""Create a fitted POPC drawing with Ferrum-owned slide stroke settings."""
	smiles = directory / "popc.smi"
	cdml = directory / "popc.cdml"
	fitted = directory / "popc.fitted.cdml"
	styled = directory / "popc.slide.cdml"
	smiles.write_text(POPC + "\n", encoding="utf-8")
	require_success(run(ferrum, "convert", str(smiles), "--to", "cdml", "-o", str(cdml)), "convert POPC")
	require_success(run(ferrum, "coords", str(cdml), "-o", str(fitted)), "fit POPC coordinates")
	root = parse_xml(fitted.read_text(encoding="utf-8"), "fitted POPC CDML")
	standard = lxml.etree.Element(f"{{{CDML_NAMESPACE}}}standard")
	standard.set("line_width", str(LINE_WIDTH))
	standard.set("bond_width", str(LANE_GAP))
	standard.set("wedge_width", "12")
	root.insert(0, standard)
	styled.write_bytes(lxml.etree.tostring(root, encoding="utf-8"))
	require_success(run(ferrum, "validate", str(styled)), "validate slide POPC")
	return styled


#============================================
def segment_length(line: lxml.etree._Element) -> float:
	"""Return one SVG line length in scene units."""
	return math.hypot(
		float(line.attrib["x2"]) - float(line.attrib["x1"]),
		float(line.attrib["y2"]) - float(line.attrib["y1"]),
	)


#============================================
def parallel_gap(first: lxml.etree._Element, second: lxml.etree._Element) -> float:
	"""Measure perpendicular midpoint spacing between two parallel bond lanes."""
	first_x1, first_y1 = float(first.attrib["x1"]), float(first.attrib["y1"])
	first_x2, first_y2 = float(first.attrib["x2"]), float(first.attrib["y2"])
	dx, dy = first_x2 - first_x1, first_y2 - first_y1
	length = math.hypot(dx, dy)
	if length <= 0.0:
		raise LipidStrokeE2eError("POPC emitted a zero-length double-bond lane")
	normal_x, normal_y = -dy / length, dx / length
	first_mid_x, first_mid_y = (first_x1 + first_x2) / 2.0, (first_y1 + first_y2) / 2.0
	second_mid_x = (float(second.attrib["x1"]) + float(second.attrib["x2"])) / 2.0
	second_mid_y = (float(second.attrib["y1"]) + float(second.attrib["y2"])) / 2.0
	return abs((second_mid_x - first_mid_x) * normal_x + (second_mid_y - first_mid_y) * normal_y)


#============================================
def require_cis_semantics(document: Path) -> None:
	"""Require the fitted CDML to retain the POPC Z bond and its carrier marks."""
	root = parse_xml(document.read_text(encoding="utf-8"), "slide POPC CDML")
	semantics = root.xpath("//*[local-name()='stereoSemantics']/*[local-name()='doubleBond']")
	carriers = root.xpath("//*[local-name()='stereoDepictions']/*[local-name()='doubleBondCarrierMark']")
	if len(semantics) != 1 or semantics[0].attrib.get("configuration") != "Z" or len(carriers) != 2:
		raise LipidStrokeE2eError("slide POPC did not retain its cis double-bond semantics and marks")


#============================================
def require_slide_ink(svg: str) -> None:
	"""Require thick, separated, stereospecific ink at the actual panel scale."""
	root = parse_xml(svg, "slide POPC SVG")
	groups = root.xpath("//*[local-name()='g'][@data-ferrum-space='scene']")
	if len(groups) < 51:
		raise LipidStrokeE2eError("slide POPC omitted molecular bond scene groups")
	lines = root.xpath("//*[local-name()='g'][@data-ferrum-space='scene']/*[local-name()='line']")
	if not lines or any(float(line.attrib["stroke-width"]) != LINE_WIDTH for line in lines):
		raise LipidStrokeE2eError("slide POPC did not retain the requested two-unit stroke width")
	physical_stroke = LINE_WIDTH * SLIDE_PANEL_WIDTH / PAGE_WIDTH
	if physical_stroke < 2.0:
		raise LipidStrokeE2eError("slide POPC single-bond ink is below two physical pixels")
	hashed_groups = []
	double_gaps = []
	for group in groups:
		group_lines = group.xpath("./*[local-name()='line']")
		if len(group_lines) >= 8:
			hashed_groups.append(group_lines)
		if len(group_lines) == 2 and min(map(segment_length, group_lines)) > 10.0:
			double_gaps.append(parallel_gap(group_lines[0], group_lines[1]))
	if not hashed_groups or max(map(len, hashed_groups)) < 8:
		raise LipidStrokeE2eError("slide POPC omitted the glycerol hashed stereobond")
	if not any(gap >= LANE_GAP - 0.01 for gap in double_gaps):
		raise LipidStrokeE2eError("slide POPC did not keep double-bond lanes visibly separated")
def main() -> None:
	"""Exercise POPC conversion, fitting, styling, and ordinary CLI rendering."""
	arguments = parse_arguments()
	ferrum = arguments.ferrum.resolve()
	if not ferrum.is_file():
		raise LipidStrokeE2eError("--ferrum must name an executable file")
	with tempfile.TemporaryDirectory(
		dir="/private/tmp", prefix="ferrum-lipid-strokes-",
	) as temporary_directory:
		directory = Path(temporary_directory)
		styled = prepared_cdml(ferrum, directory)
		require_cis_semantics(styled)
		result = run(ferrum, "render", str(styled), "--skeletal", "--to", "svg")
		require_success(result, "render slide POPC")
		require_slide_ink(result.stdout)


if __name__ == "__main__":
	main()
