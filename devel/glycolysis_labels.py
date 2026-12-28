"""Name the molecules visible in each committed glycolysis state."""

# Standard Library
import json
import pathlib

# Third-party modules
import cv2
import numpy
import resvg_py

# Local modules
import gallery_artwork as art


# Horizontal centers in the cropped drawing. Keep each caption still while
# atoms move, with a separate column for each side of a transfer or split.
GAP = "Glyceraldehyde 3-phosphate (GAP)"
DHAP = "Dihydroxyacetone phosphate (DHAP)"
FBP = "Fructose 1,6-bisphosphate"
BPG = "1,3-Bisphosphoglycerate"
PEP = "Phosphoenolpyruvate (PEP)"
NAMES = {
	"01_hexokinase": [
		[(0.18, "Glucose"), (0.80, "ATP")],
		[(0.18, "Glucose 6-phosphate"), (0.80, "ADP")],
	],
	"02_isomerase": [
		[(0.5, "Glucose 6-phosphate (open chain)")],
		[(0.5, "Fructose 6-phosphate (open chain)")],
	],
	"03_pfk": [
		[(0.32, "Fructose 6-phosphate"), (0.83, "ATP")],
		[(0.32, FBP), (0.83, "ADP")],
	],
	"04_aldolase": [
		[(0.5, FBP + " (ring)")],
		[(0.5, FBP + " (open chain)")],
		[(0.25, GAP), (0.75, DHAP)],
	],
	"05_triose_isomerase": [[(0.5, DHAP)], [(0.5, GAP)]],
	"06_gapdh": [
		[(0.16, "GAP"), (0.46, "Inorganic phosphate"), (0.78, "NAD\u207a")],
		[(0.26, BPG), (0.78, "NADH")],
	],
	"07_pgk": [
		[(0.26, BPG), (0.78, "ADP")],
		[(0.26, "3-Phosphoglycerate"), (0.78, "ATP")],
	],
	"08_mutase": [[(0.5, "3-Phosphoglycerate")], [(0.5, "2-Phosphoglycerate")]],
	"09_enolase": [[(0.5, "2-Phosphoglycerate")], [(0.5, PEP + " + water")]],
	"10_pyruvate_kinase": [
		[(0.24, PEP), (0.77, "ADP")],
		[(0.24, "Pyruvate"), (0.77, "ATP")],
	],
}


#============================================
def _caption(width: int, size: int, names: list[tuple[float, str]]) -> numpy.ndarray:
	"""Use the gallery typeface and keep names outside the molecular ink."""
	baseline = round(size * 1.25)
	height = baseline + round(size * 0.35)
	text = "".join(art.label(width * x, baseline, name, size, art.TEAL, "middle") for x, name in names)
	# The bundled bold face lacks the superscript plus in NAD+.
	text = text.replace("\u207a", '<tspan dy="-0.45em" font-size="70%">+</tspan>')
	svg = f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">{text}</svg>'
	png = resvg_py.svg_to_bytes(
		svg_string=svg, background="white", skip_system_fonts=True,
		font_files=[str(art.FONT / "atkinson_hyperlegible_next_bold.ttf")],
	)
	image = cv2.imdecode(numpy.frombuffer(png, numpy.uint8), cv2.IMREAD_UNCHANGED)
	if image[:, [0, -1], :].min() != 255 or image[[0, -1]].min() != 255:
		raise ValueError(f"Molecule name outside the frame: {names}")
	return image


#============================================
def captions(capture: pathlib.Path, width: int, durations: numpy.ndarray) -> list[numpy.ndarray]:
	"""Switch names exactly when the public frame's molecular graph changes."""
	states = NAMES[capture.name]
	size = max(32, min(46, round(width * 0.035)))
	rows = [_caption(width, size, names) for names in states]
	changes = []
	previous = None
	for path in sorted(capture.glob("*ms.json")):
		frame = json.loads(path.read_text(encoding="utf-8"))
		bonds = frozenset(
			(frozenset(edge["bond"].values()), edge["order"]) for edge in frame["bonds"]
		)
		if bonds != previous:
			changes.append(frame["at_ms"])
			previous = bonds
	starts = numpy.cumsum([0, *durations[:-1]])
	if len(changes) != len(states) or changes[0] != 0 or not set(changes) <= set(starts):
		raise ValueError(f"Check molecule names and chemistry commits for {capture.name}: {changes}")
	indices = numpy.searchsorted(changes, starts, side="right") - 1
	return [rows[index] for index in indices]
