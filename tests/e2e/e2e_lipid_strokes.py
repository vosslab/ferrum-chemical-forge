"""Measure slide-scale POPC bond ink through the public Ferrum CLI."""

# Standard Library
import math
import pathlib
import sys

# PIP3 modules
import lxml.etree
import yaml

# Local modules
if __package__ is None:
	sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))

from e2e import stereo_cli
from e2e import stereo_geometry


POPC = (
	"CCCCCCCCCCCCCCCC(=O)OC[C@H](COP(=O)([O-])OCC[N+](C)(C)C)OC(=O)"
	"CCCCCCC/C=C\\CCCCCCCC"
)
CDML_NAMESPACE = "urn:ferrum:cdml"
SLIDE_PANEL_WIDTH = 680.0
LINE_WIDTH = 2.0
LANE_GAP = 8.0
CATALOG = pathlib.Path(__file__).resolve().parents[2] / "data/pubchem_molecules_data.yml"


#============================================
def reject_reflected_carrier(document: lxml.etree._Element, scene: lxml.etree._Element) -> None:
	"""Keep every Z record and both lanes, but draw the outgoing chain on the wrong side."""
	points = stereo_geometry.document_atoms(document)
	(x, y), (u, v) = points[42:44]
	angle = math.degrees(math.atan2(v - y, u - x))
	order = len(points) + 43
	group, = scene.findall(f".//{{*}}g[@data-ferrum-space='scene'][@data-ferrum-source-order='{order}']")
	group.set("transform", (
		f"translate({u} {v}) rotate({angle}) scale(1 -1) rotate({-angle}) translate({-u} {-v}) "
		+ group.get("transform", "")
	))
	try:
		stereo_geometry.require_skeletal_scene(document, lxml.etree.tostring(scene, encoding="unicode"), "POPC")
	except ValueError as error:
		if "bond 43" in str(error) or "bond 42" in str(error):
			return
		raise
	raise ValueError("The cis check accepted POPC with a reflected ligand stroke")


#============================================
def check_popc(ferrum: pathlib.Path) -> None:
	"""Check the two ordinary layouts first, then the slide-weight rendering of the fitted lipid."""
	case = stereo_cli.Molecule("popc", POPC, 52, 51, {19}, {42: "Z"})
	direct, fitted, _ = stereo_cli.checked_drawings(ferrum, case)
	for root in (direct, fitted):
		alkene, = root.findall(".//{*}doubleBond")
		carriers = root.findall(".//{*}doubleBondCarrierMark")
		if (alkene.attrib["startLigand"], alkene.attrib["endLigand"]) != ("41", "44") or len(carriers) != 2:
			raise ValueError("POPC did not retain the two cis ligands and their carrier marks")

	standard = lxml.etree.Element(f"{{{CDML_NAMESPACE}}}standard")
	standard.set("line_width", str(LINE_WIDTH))
	standard.set("bond_width", str(LANE_GAP))
	standard.set("wedge_width", "12")
	fitted.insert(0, standard)
	source = lxml.etree.tostring(fitted, encoding="unicode")
	stereo_cli.run(ferrum, "validate", "-", source=source)
	svg = stereo_cli.run(ferrum, "render", "-", "--skeletal", "--to", "svg", "-o", "-", source=source)
	gaps = stereo_geometry.require_skeletal_scene(fitted, svg, "slide POPC")
	scene = lxml.etree.fromstring(svg.encode("utf-8"))
	lines = scene.findall(".//{*}g[@data-ferrum-space='scene']/{*}line")
	if not lines or any(float(line.attrib["stroke-width"]) != LINE_WIDTH for line in lines):
		raise ValueError("Slide POPC did not retain the requested two-unit stroke width")
	page_width = float(scene.attrib["viewBox"].split()[2])
	physical_stroke = LINE_WIDTH * SLIDE_PANEL_WIDTH / page_width
	if physical_stroke < 2.0:
		raise ValueError("Slide POPC single-bond ink is below two physical pixels")
	if gaps[42] < LANE_GAP - 0.01:
		raise ValueError("Slide POPC did not keep its requested cis lane gap")
	reject_reflected_carrier(fitted, scene)


#============================================
def main() -> None:
	"""Include methylene-interrupted polyenes that can fold back on themselves during layout."""
	ferrum = stereo_cli.executable(__doc__)
	check_popc(ferrum)
	catalog = yaml.safe_load(CATALOG.read_text(encoding="utf-8"))["cid_to_data"]
	for name, cid, atoms, count in (("epa", 446284, 22, 5), ("dha", 445580, 24, 6)):
		cis = {2 + 3 * index: "Z" for index in range(count)}
		case = stereo_cli.Molecule(name, catalog[cid]["SMILES"], atoms, atoms - 1, set(), cis)
		stereo_cli.checked_drawings(ferrum, case)


if __name__ == "__main__":
	main()
