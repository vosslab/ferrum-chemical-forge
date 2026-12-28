"""Exercise conversion, coordinate regeneration and rendering through the same public CLI."""

# Standard Library
import argparse
import dataclasses
import pathlib
import subprocess
import tempfile

# PIP3 modules
import lxml.etree

# Local modules
from e2e import stereo_geometry


@dataclasses.dataclass(frozen=True)
class Molecule:
	"""Expected topology and configuration in the source atom order."""

	name: str
	source: str
	atoms: int
	bonds: int
	centers: set[int]
	double_bonds: dict[int, str]


#============================================
def executable(description: str) -> pathlib.Path:
	"""Select the same Ferrum executable for every step of a CLI check."""
	parser = argparse.ArgumentParser(description=description)
	parser.add_argument("--ferrum", type=pathlib.Path, required=True)
	ferrum = parser.parse_args().ferrum.resolve()
	if not ferrum.is_file():
		raise ValueError(f"Missing executable at {ferrum}")
	return ferrum


#============================================
def run(ferrum: pathlib.Path, *arguments: str, source: str | None = None) -> str:
	"""Keep failure messages tied to the public command that produced them."""
	result = subprocess.run(
		[str(ferrum), *arguments], input=source, text=True,
		stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False,
	)
	if result.returncode or result.stderr:
		raise ValueError(f"{' '.join(arguments)} failed ({result.returncode}): {result.stderr.strip()}")
	return result.stdout


#============================================
def check_exports(
		ferrum: pathlib.Path, document: pathlib.Path, expected: str, molecule_id: str | None = None,
		) -> None:
	"""Reparse each exported graph. Canonical atom order and slash spelling may change."""
	for kind in ("smiles", "sdf_v2000"):
		if molecule_id is None:
			encoded = run(ferrum, "convert", str(document), "--to", kind, "-o", "-")
		else:
			name = "canonical_smiles" if kind == "smiles" else kind
			encoded = run(
				ferrum, "document", "export", "--input", str(document),
				"--molecule-id", molecule_id, "--format", name,
			)
		identity = run(
			ferrum, "convert", "-", "--from", kind, "--to", "inchi_standard", "-o", "-", source=encoded,
		)
		if identity.strip() != expected:
			raise ValueError(f"{document.stem} changed {kind} identity from {expected} to {identity.strip()}")


#============================================
def _check_scene(
		ferrum: pathlib.Path, case: Molecule, document: pathlib.Path, expected: str, mapped: bool = False,
		) -> lxml.etree._Element:
	"""Compare one complete document and its published viewport with the configured graph."""
	label = f"{case.name}.mapped" if mapped else document.stem
	parser = lxml.etree.XMLParser(resolve_entities=False, no_network=True)
	root = lxml.etree.fromstring(document.read_bytes(), parser=parser)
	atoms = len(stereo_geometry.document_atoms(root))
	bonds = len(stereo_geometry.document_bonds(root))
	if (atoms, bonds) != (case.atoms, case.bonds):
		raise ValueError(f"{label} changed topology to {atoms} atoms and {bonds} bonds")
	stereo_geometry.require_page_fit(root, label)
	stereo_geometry.require_clear_chains(root, label)
	stereo_geometry.require_double_bond_geometry(root, case.double_bonds, label)
	stereo_geometry.require_tetrahedral_page_parity(root, case.centers, label)
	svg = run(ferrum, "render", str(document), "--skeletal", "--to", "svg", "-o", "-")
	stereo_geometry.require_skeletal_scene(root, svg, label)
	molecule_id = None
	if mapped:
		stereo_geometry.require_static_bond_to_label_ratio(root, label)
		molecule, = root.findall("{*}molecule")
		molecule_id = molecule.attrib["{urn:ferrum:document-object:v1}id"]
	check_exports(ferrum, document, expected, molecule_id)
	return root


#============================================
def checked_drawings(
		ferrum: pathlib.Path, case: Molecule, matched: pathlib.Path | None = None,
		) -> tuple[lxml.etree._Element, lxml.etree._Element, str]:
	"""Return the checked direct and fitted drawings and their source InChI."""
	with tempfile.TemporaryDirectory(prefix=f"ferrum-{case.name}-", dir="/private/tmp") as temporary:
		directory = pathlib.Path(temporary)
		suffix = ".inchi" if case.source.startswith("InChI=") else ".smi"
		source = directory / f"{case.name}{suffix}"
		source.write_text(case.source, encoding="utf-8")
		expected = case.source
		if suffix == ".smi":
			expected = run(ferrum, "convert", str(source), "--to", "inchi_standard", "-o", "-").strip()
		if not expected.startswith("InChI=1S/"):
			raise ValueError(f"{case.name} did not yield a standard InChI")
		direct = directory / f"{case.name}.cdml"
		fitted = directory / f"{case.name}.coords.cdml"
		run(ferrum, "convert", str(source), "--to", "cdml", "-o", str(direct))
		run(ferrum, "coords", str(direct), "-o", str(fitted))
		direct_root = _check_scene(ferrum, case, direct, expected)
		fitted_root = _check_scene(ferrum, case, fitted, expected)
		if matched is not None:
			_check_scene(ferrum, case, matched, expected, mapped=True)
		routes = "direct, fitted and mapped" if matched is not None else "direct and fitted"
		print(f"{case.name} passed {routes} CDML, SVG, SMILES and V2000")
	return direct_root, fitted_root, expected
