"""Protect PubChem-verified phosphoinositide configuration and reaction mapping."""

# PIP3 modules
import pytest

# Local modules
import ferrum_chem
from examples.structures.phosphoinositide import generate_matched_views as generator


#============================================
def test_sources_match_their_full_pubchem_identities() -> None:
	"""Reproduce the original four inverted ring centers against the neutral PubChem parent."""
	data = generator.source_data()
	for record in data["structures"].values():
		generator.assert_pubchem_identity(record)
	bad = dict(data["structures"]["pip2_18_0_20_4"])
	# The former PIP2 input reversed centers 30-33 while retaining 28 and 29.
	bad["smiles"] = bad["smiles"].replace(
		"O[C@@H]1[C@@H]([C@@H]([C@H]([C@@H]([C@H]1O)",
		"O[C@@H]1[C@@H]([C@H]([C@@H]([C@H]([C@@H]1O)",
	)
	with pytest.raises(ValueError, match="CNWINRVXAYPOMW-HCEOJQSMSA-N"):
		generator.assert_pubchem_identity(bad)


#============================================
def test_cleavage_products_share_only_the_bridging_oxygen() -> None:
	"""Both product views retain the parent oxygen at the cleavage site."""
	data = generator.source_data()
	maps = data["correspondences"]
	dag = dict(generator.expand_pairs(maps["dag_18_0_20_4"]["pairs"]))
	ip3 = dict(generator.expand_pairs(maps["ip3_145"]["pairs"]))
	assert set(dag.values()) & set(ip3.values()) == {23}
	assert dag[23] == ip3[10] == 23
	for key, index, charge in (("pip2_18_0_20_4", 23, 0), ("dag_18_0_20_4", 23, 0), ("ip3_145", 10, -1)):
		oxygen = ferrum_chem.parse_smiles(data["structures"][key]["smiles"]).atoms[index]
		assert (oxygen.atomic_number, oxygen.formal_charge) == (8, charge)
