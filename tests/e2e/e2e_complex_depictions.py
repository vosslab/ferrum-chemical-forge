"""Protect complete skeletal drawings and configured exports of complex molecules."""

# Standard Library
import pathlib
import sys

# Local modules
if __package__ is None:
	sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))

from e2e import stereo_cli


ALPHA_AMANITIN = (
	"CC[C@H](C)[C@H]1C(=O)NCC(=O)N[C@H]2C[S@@](=O)C3=C(C[C@@H](C(=O)NCC(=O)"
	"N1)NC(=O)[C@@H](NC(=O)[C@@H]4C[C@H](CN4C(=O)[C@@H](NC2=O)CC(=O)N)O)"
	"[C@@H](C)[C@H](CO)O)C5=C(N3)C=C(C=C5)O"
)
RIFAMPICIN = (
	"C[C@H]1/C=C/C=C(\\C(=O)NC2=C(C(=C3C(=C2O)C(=C(C4=C3C(=O)[C@](O4)(O/C=C/"
	"[C@@H]([C@H]([C@H]([C@@H]([C@@H]([C@@H]([C@H]1O)C)O)C)OC(=O)C)C)OC)C)C)O)O)"
	"/C=N/N5CCN(CC5)C)/C"
)
# PubChem CID 5288826, aromatic traversal with the complete six-membered alkene ring.
MORPHINE = "C1N(C)[C@H]2[C@H]3[C@@]4(C1)c1c(ccc(O)c1O[C@H]4[C@@H](O)C=C3)C2"
EICOSANOIDS = (
	stereo_cli.Molecule(
		"prostaglandin_e1", "CCCCC[C@@H](/C=C/[C@H]1[C@@H](CC(=O)[C@@H]1CCCCCCC(=O)O)O)O",
		25, 25, {5, 8, 9, 13}, {6: "E"},
	),
	stereo_cli.Molecule(
		"thromboxane_a2", "CCCCC[C@@H](/C=C/[C@@H]1[C@H]([C@@H]2C[C@@H](O2)O1)C/C=C\\CCCC(=O)O)O",
		25, 26, {5, 8, 9, 10, 12}, {6: "E", 16: "Z"},
	),
	stereo_cli.Molecule(
		"prostacyclin", "CCCCC[C@@H](/C=C/[C@H]1[C@@H](C[C@H]2[C@@H]1C/C(=C/CCCC(=O)O)/O2)O)O",
		25, 26, {5, 8, 9, 11, 12}, {6: "E", 14: "Z"},
	),
)


#============================================
def main() -> None:
	"""Exercise both layout routes for bridged rings, a sulfoxide and mixed stereo."""
	ferrum = stereo_cli.executable(__doc__)
	amanitin = stereo_cli.Molecule(
		"alpha_amanitin", ALPHA_AMANITIN, 64, 68, {2, 4, 12, 14, 19, 30, 34, 36, 41, 50, 52}, {},
	)
	for drawing in stereo_cli.checked_drawings(ferrum, amanitin):
		sulfur = drawing.find(".//{*}tetrahedral[@center='14']")
		if sulfur is None or "LP" not in sulfur.attrib["ligands"].split(","):
			raise ValueError("Alpha-amanitin lost the sulfoxide lone pair")
	# The N-containing bridge (6 to 0) passes the aromatic bridge (8 to 20).
	morphine = stereo_cli.Molecule(
		"morphine", MORPHINE, 21, 25, {3, 4, 5, 15, 16}, {}, bridges=frozenset({(19, 20)}),
	)
	rifampicin = stereo_cli.Molecule(
		"rifampicin", RIFAMPICIN, 59, 63, {1, 22, *range(27, 34)}, {2: "E", 4: "Z", 25: "E", 49: "E"},
	)
	for case in (morphine, rifampicin, *EICOSANOIDS):
		stereo_cli.checked_drawings(ferrum, case)


if __name__ == "__main__":
	main()
