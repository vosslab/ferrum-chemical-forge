"""Protect corrected carbohydrate records in the shipped chemistry data."""

# Standard Library
import pathlib

# PIP3 modules
import yaml

# Local modules
import ferrum_chem


REPO_ROOT = pathlib.Path(__file__).resolve().parents[1]
BIOMOLECULES_PATH = REPO_ROOT / "data" / "biomolecule_smiles.yaml"
SUGAR_CODES_PATH = REPO_ROOT / "data" / "sugar_codes.yaml"


# ============================================
def load_yaml(path: pathlib.Path) -> dict:
	"""Load one repository-owned chemistry data mapping."""
	loaded = yaml.safe_load(path.read_text(encoding="utf-8"))
	if type(loaded) is not dict:
		raise RuntimeError(f"expected a YAML mapping: {path}")
	return loaded


# ============================================
def test_beta_d_fructofuranose_has_its_configured_c6_reference() -> None:
	"""Keep the named furanose separate from the old C5 pyranose record."""
	data = load_yaml(BIOMOLECULES_PATH)
	record = data["carbs"]["monosaccharides"]["beta-D-fructofuranose"]

	assert record["cid"] == 439709
	assert record["smiles"] == "OC[C@H]1O[C@](O)(CO)[C@@H](O)[C@@H]1O"
	molecule = ferrum_chem.parse_smiles(record["smiles"])
	standard = ferrum_chem.molecule_to_inchi(molecule, ferrum_chem.InchiModeV1.standard)
	assert standard == "InChI=1S/C6H12O6/c7-1-3-4(9)5(10)6(11,2-8)12-3/h3-5,7-11H,1-2H2/t3-,4-,5+,6-/m1/s1"


# ============================================
def test_l_ketohexose_codes_keep_psicose_and_tagatose_distinct() -> None:
	"""Preserve the corrected L-ketohexose names used by projection inputs."""
	data = load_yaml(SUGAR_CODES_PATH)
	entries = data["L-ketohexoses"]

	assert entries["MKLLLM"] == "L-psicose"
	assert entries["MKRRLM"] == "L-tagatose"
