"""Compare neutral fatty acids by length, alkene configuration and position."""

# Standard Library
import concurrent.futures
import dataclasses
import math
import pathlib

# Third-party modules
import lxml.etree

# Local modules
import fatty_acid_geometry as geometry
import gallery_artwork as art

# Ordered PubChem CIDs. Reuse each measured drawing wherever a comparison needs it.
PLATES = {
	"cis_trans": (5281, 445639, 637517),
	"saturated": (264, 8892, 379, 2969, 3893, 11005, 985, 5281, 10467),
	"monoenes": (445638, 5281127, 445639, 5281116, 5281120),
	"linolenic": (5280934, 5280933),
	"omega_6": (5280450, 5280933, 444899),
	"omega_3": (5280934, 5312508, 446284, 5497182, 445580),
}
SHORT_NAMES = {
	5280934: "ALA", 5280933: "GLA", 444899: "AA", 5312508: "SDA",
	446284: "EPA", 5497182: "DPA", 445580: "DHA",
}
WIDTH = 1824
# Leave room for the longest chain in the saturated ladder.
PIXELS_PER_POINT = 3.3


@dataclasses.dataclass(frozen=True)
class Acid:
	"""One verified rendering and its accessible caption."""

	name: str
	counts: str
	family: str
	positions: str
	svg: lxml.etree._Element
	top: float
	bottom: float


#============================================
def _acid(record: dict) -> Acid:
	"""Read chain notation from the imported graph and verify the edited document."""
	cid = record["CID"]
	doc = art.molecule(record)
	chain = geometry.lay_out(doc)
	carbon, double = chain.carbons, len(chain.delta)
	if record["Molecular formula"] != f"C{carbon}H{2 * (carbon - double)}O2":
		raise ValueError(f"Formula disagrees with the chain for CID {cid}")
	# Color the actual alkene strokes. A carbonyl remains part of the neutral COOH.
	for bond in doc.findall(".//{*}bond"):
		if bond.attrib["id"] in chain.alkene_ids:
			bond.set("color", art.TEAL)
	before = art.convert(record["SMILES"].encode("ascii"), "smiles", "inchi_standard")
	after = art.convert(lxml.etree.tostring(doc), "cdml", "inchi_standard")
	if before != after:
		raise ValueError(f"Placing the chain changed the identity of CID {cid}")
	name = record["Abbreviation"].capitalize()
	if cid == 5281127:
		name = "Trans-vaccenic acid"
	if cid in SHORT_NAMES:
		name += f" ({SHORT_NAMES[cid]})"
	family = ""
	positions = ""
	if chain.delta:
		family = f"n-{carbon - chain.delta[-1]}"
		descriptor = {"Z": "cis", "E": "trans"}
		configuration, = set(chain.geometry)
		stereo = descriptor[configuration]
		if double > 1:
			stereo = f"all-{stereo}"
		positions = f"{stereo} \u0394" + ",".join(map(str, chain.delta))
	ys = [float(point.attrib["y"]) for point in doc.findall(".//{*}point")]
	acid = Acid(name, f"{carbon}:{double}", family, positions, art.render(doc), min(ys), max(ys))
	return acid


#============================================
def _plate(path: pathlib.Path, rows: list[Acid], ladder: bool) -> None:
	"""Use one physical C-C scale and align the head groups within each plate."""
	parts = []
	top = 0
	frames = []
	for acid in rows:
		if top:
			parts.append(f'<path d="M44 {top} H1780" stroke="#cedbe3" stroke-width="3"/>')
		if ladder:
			# Place the nine saturated chains in one column, shortest first.
			parts.append(art.label(42, top + 86, acid.name, 44))
			parts.append(art.label(42, top + 145, acid.counts, 42, art.TEAL))
			bottom = top + 204
			dx, dy = 219, top + 102 - PIXELS_PER_POINT * (acid.top + acid.bottom) / 2
		else:
			parts.extend((
				art.label(48, top + 61, acid.name, 50),
				art.label(960, top + 61, acid.counts, 46, art.TEAL, "middle"),
				art.label(1100, top + 61, acid.family, 44, art.PURPLE),
				art.label(1776, top + 61, acid.positions, 44, art.TEAL, "end"),
			))
			dx, dy = -91, top + 116 - PIXELS_PER_POINT * acid.top
			bottom = round(dy + PIXELS_PER_POINT * acid.bottom + 46)
		parts.append(art.place(acid.svg, dx, dy, PIXELS_PER_POINT))
		frames.append((top, bottom))
		top = bottom
	ink = art.webp(path, WIDTH, top, parts)
	for top, bottom in frames:
		row = ink[top + 5:bottom - 5]
		caption, chain = (row[:, :347], row[:, 347:]) if ladder else (row[:80], row[80:])
		if not caption.any() or not chain.any() or row[[0, -1]].any():
			raise ValueError(f"Missing or clipped caption or chain in {path.name}")


#============================================
def _isomers(path: pathlib.Path, oleic: Acid, elaidic: Acid) -> None:
	"""Rotate each intact drawing to align the highlighted C9=C10 for a close comparison."""
	top, height = 103, 588
	parts = []
	captions = ("cis  /  same side", "trans  /  opposite sides")
	for center, acid, caption in zip(art.DETAIL_CENTERS, (oleic, elaidic), captions, strict=True):
		primary, _ = (line for line in acid.svg.findall(".//{*}line") if line.attrib["stroke"].lower() == art.TEAL)
		(x1, y1), (x2, y2) = sorted(
			(float(primary.attrib[f"x{i}"]), float(primary.attrib[f"y{i}"])) for i in (1, 2)
		)
		angle = math.degrees(math.atan2(y2 - y1, x2 - x1))
		draw = art.place(acid.svg, -(x1 + x2) / 2, -(y1 + y2) / 2, 1)
		aligned = f'<g transform="rotate({-angle})">{draw}</g>'
		parts.append(art.label(center, 68, acid.name, 56, anchor="middle"))
		parts.append(art.detail(center, top, height, "-36 -28 72 56", aligned))
		parts.append(art.label(center, 761, caption, 48, art.TEAL, "middle"))
	ink = art.webp(path, 1680, 808, parts)
	# Sample just inside the crop. Both chains enter from below on the left.
	for center, cis in zip(art.DETAIL_CENTERS, (True, False), strict=True):
		left = center - art.DETAIL_WIDTH // 2
		frame = ink[top:top + height, left:left + art.DETAIL_WIDTH]
		for x, below in ((2, True), (-3, cis)):
			if frame[:height // 2, x].any() == below or frame[height // 2:, x].any() != below:
				raise ValueError("The close-up does not show the expected cis/trans relationship")


#============================================
def capture(records: dict[int, dict], staging: pathlib.Path) -> list[str]:
	"""Render once per CID and return a text equivalent linked to each PubChem source."""
	unique = dict.fromkeys(cid for cids in PLATES.values() for cid in cids)
	for cid in unique:
		if records[cid]["CID"] != cid:
			raise ValueError(f"Mismatched PubChem CID {cid}")
	with concurrent.futures.ThreadPoolExecutor(max_workers=4) as executor:
		drawings = executor.map(_acid, (records[cid] for cid in unique))
		acids = dict(zip(unique, drawings, strict=True))
	for name, cids in PLATES.items():
		path = staging / f"fatty_acids_{name}.webp"
		_plate(path, [acids[cid] for cid in cids], name == "saturated")
	_isomers(staging / "fatty_acids_detail.webp", acids[445639], acids[637517])
	lines = []
	for cid, acid in sorted(acids.items(), key=lambda item: item[1].name):
		name = f"[{acid.name}](https://pubchem.ncbi.nlm.nih.gov/compound/{cid})"
		stereo = acid.positions.replace("\u0394", "&Delta;")
		lines.append(f"| {name} | {acid.counts} | {stereo} | {acid.family} |")
	return lines
