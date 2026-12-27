"""Protect complete public CLI depictions of complex real structures."""

from __future__ import annotations

# Standard Library
import argparse
import math
from pathlib import Path
import subprocess
import tempfile

# Third-party modules
import lxml.etree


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
MORPHINE = "CN1CC[C@]23[C@H]4[C@H]1CC5=C2C(=C(C=C5)O)O[C@H]3[C@@H]4O"
FIXTURES = (
	("alpha_amanitin", ALPHA_AMANITIN, 64, 68, True),
	("rifampicin", RIFAMPICIN, 59, 63, False),
)
XML_PARSER = lxml.etree.XMLParser(
	load_dtd=False,
	resolve_entities=False,
	no_network=True,
	huge_tree=False,
)


#============================================
class ComplexDepictionsE2eError(RuntimeError):
	"""Report a lost complete complex-molecule CLI depiction."""


#============================================
def parse_arguments() -> argparse.Namespace:
	"""Read the staged Ferrum command path."""
	parser = argparse.ArgumentParser(description=__doc__)
	parser.add_argument("--ferrum", type=Path, required=True)
	arguments = parser.parse_args()
	return arguments


#============================================
def invoke(ferrum: Path, *arguments: str) -> subprocess.CompletedProcess[str]:
	"""Run one ordinary CLI command with captured streams."""
	result = subprocess.run(
		[str(ferrum), *arguments],
		text=True,
		stdout=subprocess.PIPE,
		stderr=subprocess.PIPE,
		check=False,
	)
	return result


#============================================
def require_success(result: subprocess.CompletedProcess[str], label: str) -> None:
	"""Require a quiet complete CLI result."""
	if result.returncode != 0 or result.stdout or result.stderr:
		raise ComplexDepictionsE2eError(
			f"{label} failed: {result.returncode}: {result.stderr.strip()}"
		)


#============================================
def parse_xml(text: str, label: str) -> lxml.etree._Element:
	"""Read trusted generated XML with external resolution disabled."""
	try:
		root = lxml.etree.fromstring(text.encode("utf-8"), parser=XML_PARSER)
	except lxml.etree.XMLSyntaxError as error:
		raise ComplexDepictionsE2eError(f"{label} emitted invalid XML: {error.msg}") from error
	return root


#============================================
def require_complete_cdml(
	cdml: str, label: str, expected_atoms: int, expected_bonds: int, sulfoxide: bool,
) -> None:
	"""Require the native graph and its stereochemical records before rendering."""
	root = parse_xml(cdml, label)
	atoms = root.xpath("//*[local-name()='atom']")
	bonds = root.xpath("//*[local-name()='bond']")
	if len(atoms) != expected_atoms or len(bonds) != expected_bonds:
		raise ComplexDepictionsE2eError(
			f"{label} changed topology to {len(atoms)} atoms and {len(bonds)} bonds"
		)
	tetrahedral = root.xpath("//*[local-name()='stereoSemantics']/*[local-name()='tetrahedral']")
	if not tetrahedral:
		raise ComplexDepictionsE2eError(f"{label} omitted tetrahedral semantics")
	if sulfoxide and not any("LP" in item.attrib["ligands"].split(",") for item in tetrahedral):
		raise ComplexDepictionsE2eError(f"{label} omitted its sulfoxide lone-pair ligand")


#============================================
def require_complete_scene(svg: str, label: str, atom_count: int, bond_count: int) -> None:
	"""Require every accepted source bond to issue visible, unclipped scene ink."""
	root = parse_xml(svg, label)
	view_box = tuple(float(value) for value in root.attrib["viewBox"].split())
	if len(view_box) != 4 or not all(math.isfinite(value) for value in view_box):
		raise ComplexDepictionsE2eError(f"{label} emitted no finite SVG viewport")
	expected_orders = set(range(atom_count, atom_count + bond_count))
	groups = {
		int(group.attrib["data-ferrum-source-order"]): group
		for group in root.xpath("//*[local-name()='g'][@data-ferrum-space='scene']")
	}
	if set(groups) != expected_orders:
		raise ComplexDepictionsE2eError(
			f"{label} published {len(groups)} bond groups, expected {bond_count}"
		)
	for source_order, group in groups.items():
		if "clip-path" in group.attrib:
			raise ComplexDepictionsE2eError(
				f"{label} source bond {source_order} is clipped by its scene group"
			)
		visible = group.xpath(
			".//*[local-name()='line'][number(@stroke-width) > 0] | "
			".//*[local-name()='path'][@fill and @fill != 'none']"
		)
		if not visible:
			raise ComplexDepictionsE2eError(
				f"{label} source bond {source_order} lacks visible vector ink"
			)


#============================================
def require_morphine_stereobonds(cdml: str) -> None:
	"""Require skeletal morphine to retain ring closures and directed bond ink."""
	root = parse_xml(cdml, "morphine")
	bonds = root.xpath("//*[local-name()='bond']")
	if len(bonds) != 23:
		raise ComplexDepictionsE2eError("morphine changed its bridged-ring topology")
	directed = [bond.attrib.get("type") for bond in bonds if bond.attrib.get("type") in {"h1", "w1"}]
	if sorted(directed) != ["h1", "h1", "h1", "w1", "w1"]:
		raise ComplexDepictionsE2eError("morphine lost its three hashes or two wedges")
	semantics = root.xpath("//*[local-name()='stereoSemantics']/*[local-name()='tetrahedral']")
	if len(semantics) != 5:
		raise ComplexDepictionsE2eError("morphine lost configured tetrahedral centers")


#============================================
def render_morphine(ferrum: Path, directory: Path) -> None:
	"""Exercise bridged morphine rings through the public skeletal CLI route."""
	source = directory / "morphine.smi"
	cdml = directory / "morphine.cdml"
	source.write_text(MORPHINE + "\n", encoding="utf-8")
	require_success(
		invoke(ferrum, "convert", str(source), "--to", "cdml", "-o", str(cdml)),
		"convert morphine",
	)
	regenerated = directory / "morphine_regenerated.cdml"
	require_success(
		invoke(ferrum, "coords", str(cdml), "-o", str(regenerated)),
		"regenerate morphine coordinates",
	)
	for document in (cdml, regenerated):
		content = document.read_text(encoding="utf-8")
		require_complete_cdml(content, document.stem, 19, 23, False)
		require_morphine_stereobonds(content)
		svg = document.with_suffix(".svg")
		require_success(
			invoke(ferrum, "render", str(document), "--skeletal", "--to", "svg", "-o", str(svg)),
			f"render {document.stem}",
		)
		require_complete_scene(svg.read_text(encoding="utf-8"), document.stem, 19, 23)


#============================================
def render_fixture(
		ferrum: Path, directory: Path, name: str, smiles: str, atom_count: int,
		bond_count: int, sulfoxide: bool,
		) -> None:
	"""Convert and render one real source molecule through public CLI routes."""
	source = directory / f"{name}.smi"
	cdml = directory / f"{name}.cdml"
	svg = directory / f"{name}.svg"
	source.write_text(smiles + "\n", encoding="utf-8")
	require_success(
		invoke(ferrum, "convert", str(source), "--to", "cdml", "-o", str(cdml)),
		f"convert {name}",
	)
	require_complete_cdml(cdml.read_text(encoding="utf-8"), name, atom_count, bond_count, sulfoxide)
	require_success(
		invoke(ferrum, "render", str(cdml), "--skeletal", "--to", "svg", "-o", str(svg)),
		f"render {name}",
	)
	require_complete_scene(svg.read_text(encoding="utf-8"), name, atom_count, bond_count)


#============================================
def main() -> None:
	"""Exercise complete complex-structure conversion and skeletal rendering."""
	arguments = parse_arguments()
	ferrum = arguments.ferrum.resolve()
	if not ferrum.is_file():
		raise ComplexDepictionsE2eError("--ferrum must name an existing executable")
	with tempfile.TemporaryDirectory(
		prefix="ferrum-complex-depictions-", dir="/private/tmp",
	) as temporary:
		directory = Path(temporary)
		for fixture in FIXTURES:
			render_fixture(ferrum, directory, *fixture)
		render_morphine(ferrum, directory)


if __name__ == "__main__":
	main()
