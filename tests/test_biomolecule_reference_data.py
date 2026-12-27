"""Protect corrected sugar and fatty acid identities in the shipped chemistry data."""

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
def test_named_fatty_acids_keep_their_alkene_configurations() -> None:
	"""Use independent PubChem keys to catch isomers with the same formula and chain length."""
	data = load_yaml(REPO_ROOT / "data/pubchem_molecules_data.yml")
	expected = {
		"eicosapentaenoic acid": (446284, "JAZBEHYOTPTENJ-JLNKQSITSA-N"),
		"oleic acid": (445639, "ZQPPMHVWECSIRJ-KTKRTIGZSA-N"),
		"elaidic acid": (637517, "ZQPPMHVWECSIRJ-MDZDMXLPSA-N"),
	}
	for name, (cid, key) in expected.items():
		assert data["name_to_cid"][name] == cid
		molecule = ferrum_chem.parse_smiles(data["cid_to_data"][cid]["SMILES"])
		standard = ferrum_chem.molecule_to_inchi(molecule, ferrum_chem.InchiModeV1.standard)
		assert ferrum_chem.inchi_to_inchi_key(standard) == key, name


# ============================================
def test_palmitate_and_palmitic_acid_keep_distinct_identities() -> None:
	"""Check the PubChem identities on both sides of carboxyl deprotonation."""
	acids = load_yaml(BIOMOLECULES_PATH)["lipids"]["fatty_acids"]
	for name, cid, key in (
		("palmitic_acid", 985, "IPCSVZSSVZVIGE-UHFFFAOYSA-N"),
		("palmitate_anion", 504166, "IPCSVZSSVZVIGE-UHFFFAOYSA-M"),
	):
		assert acids[name]["cid"] == cid
		molecule = ferrum_chem.parse_smiles(acids[name]["smiles"])
		standard = ferrum_chem.molecule_to_inchi(molecule, ferrum_chem.InchiModeV1.standard)
		assert ferrum_chem.inchi_to_inchi_key(standard) == key, name


# ============================================
def test_beta_d_fructofuranose_has_its_configured_c6_reference() -> None:
	"""Keep the named furanose separate from the old C5 pyranose record."""
	data = load_yaml(BIOMOLECULES_PATH)
	record = data["carbs"]["monosaccharides"]["beta-D-fructofuranose"]

	assert record["cid"] == 439709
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


# ============================================
def test_heptose_configuration_matches_its_hexose_descriptor() -> None:
	"""Recover the four-center prefix independently of the terminal series."""
	data = load_yaml(SUGAR_CODES_PATH)
	hexoses = data["D-aldohexoses"] | data["L-aldohexoses"]
	for series in "DL":
		for code, name in hexoses.items():
			centers = code[1:4] + ("R" if code[4] == "D" else "L")
			stem = name.removesuffix("ose") + "o"
			group = data[f"{series}{name[0]}-aldoheptoses"]
			assert group[f"A{centers}{series}M"] == f"{series}-glycero-{stem}-heptose"
			if name[0] == series:
				ketoses = data[f"{series}-ketoheptoses"]
				assert ketoses[f"MK{code[1:]}"] == f"{stem}-2-heptulose"


# ============================================
def test_three_ketoses_use_the_remaining_fischer_centers() -> None:
	"""Derive the prefix by reading the centers on either side of the ketone."""
	data = load_yaml(SUGAR_CODES_PATH)
	pentoses = data["D-aldopentoses"] | data["L-aldopentoses"]
	for code, name in pentoses.items():
		stem = name.removesuffix("ose") + "o"
		assert data["3-ketohexoses"][f"M{code[1]}K{code[2:]}"] == f"{stem}-3-hexulose"
	for code, name in data["natural 3-ketoheptoses"].items():
		hexose = data["D-aldohexoses"][f"A{code[1]}{code[3:]}"]
		assert name == hexose.removesuffix("ose") + "o-3-heptulose"
