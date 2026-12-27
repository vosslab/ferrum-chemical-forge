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
RIFAMPICIN_REORDERED = (
	"CN1CCN(CC1)/N=C/c1c2c(O)c3c(c1O)c1c(c(C)c3O)O[C@@](C1=O)(O/C=C/[C@H](OC)[C@H]"
	"([C@@H](OC(C)=O)[C@@H]([C@H](O)[C@H](C)[C@H]([C@H](/C=C/C=C(/C)C(N2)=O)C)O)C)C)C"
)
ALPHA_AMANITIN_CANONICAL = (
	"CC[C@H](C)[C@@H]1NC(=O)CNC(=O)[C@@H]2Cc3c([nH]c4cc(O)ccc34)[S@](=O)C[C@H](NC(=O)"
	"CNC1=O)C(=O)N[C@@H](CC(N)=O)C(=O)N1C[C@H](O)C[C@H]1C(=O)N[C@@H]([C@@H](C)[C@@H](O)"
	"CO)C(=O)N2"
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
def check_amanitin(ferrum: pathlib.Path, case: stereo_cli.Molecule) -> str:
	"""Keep the neutral sulfoxide ligand explicit in each generated document."""
	direct, fitted, identity = stereo_cli.checked_drawings(ferrum, case)
	for drawing in (direct, fitted):
		center, = (i for i, atom in enumerate(drawing.findall(".//{*}atom")) if atom.attrib["name"] == "S")
		sulfur = drawing.find(f".//{{*}}tetrahedral[@center='{center}']")
		if sulfur is None or "LP" not in sulfur.attrib["ligands"].split(","):
			raise ValueError(f"{case.name} lost the sulfoxide lone pair")
	return identity


#============================================
def main() -> None:
	"""Exercise both layout routes for bridged rings, a sulfoxide and mixed stereo."""
	ferrum = stereo_cli.executable(__doc__)
	amanitin = stereo_cli.Molecule(
		"alpha_amanitin", ALPHA_AMANITIN, 64, 68, {2, 4, 12, 14, 19, 30, 34, 36, 41, 50, 52}, {},
	)
	# The N-containing bridge (6 to 0) passes the aromatic bridge (8 to 20).
	morphine = stereo_cli.Molecule(
		"morphine", MORPHINE, 21, 25, {3, 4, 5, 15, 16}, {}, bridges=frozenset({(19, 20)}),
	)
	rifampicin = stereo_cli.Molecule(
		"rifampicin", RIFAMPICIN, 59, 63, {1, 22, *range(27, 34)}, {2: "E", 4: "Z", 25: "E", 49: "E"},
	)
	rifampicin_reordered = stereo_cli.Molecule(
		"rifampicin_reordered", RIFAMPICIN_REORDERED, 59, 63, {24, 30, 33, 34, 39, 40, 42, 44, 45},
		{7: "E", 28: "E", 46: "E", 48: "Z"},
	)
	amanitin_canonical = stereo_cli.Molecule(
		"alpha_amanitin_canonical", ALPHA_AMANITIN_CANONICAL, 64, 68, {2, 4, 12, 24, 27, 38, 47, 50, 54, 55, 57},
		{},
	)
	_, _, original = stereo_cli.checked_drawings(ferrum, rifampicin)
	_, _, reordered = stereo_cli.checked_drawings(ferrum, rifampicin_reordered)
	if original != reordered:
		raise ValueError(f"Rifampicin traversal changed identity from {original} to {reordered}")
	inchi = check_amanitin(ferrum, amanitin)
	canonical = check_amanitin(ferrum, amanitin_canonical)
	if inchi != canonical:
		raise ValueError(f"Alpha-amanitin traversal changed identity from {inchi} to {canonical}")
	amanitin_inchi = stereo_cli.Molecule(
		"alpha_amanitin_inchi", inchi, 64, 68, {15, 16, 18, 22, 23, 24, 25, 26, 30, 31, 63}, {},
	)
	check_amanitin(ferrum, amanitin_inchi)
	for case in (morphine, *EICOSANOIDS):
		stereo_cli.checked_drawings(ferrum, case)


if __name__ == "__main__":
	main()
