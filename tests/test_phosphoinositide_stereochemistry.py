"""Protect PubChem-verified phosphoinositide configuration and reaction mapping."""

# PIP3 modules
import lxml.etree
import pytest

# Local modules
from e2e import stereo_geometry
from examples.structures.phosphoinositide import generate_matched_views as generator


#============================================
def test_sources_match_their_full_pubchem_identities() -> None:
	"""Reproduce the original four inverted ring centers against the neutral PubChem parent."""
	data = generator.source_data()
	for identifier in ("pip2_18_0_20_4", "dag_18_0_20_4", "ip3_145"):
		record = data["structures"][identifier]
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
def test_cleavage_views_preserve_mapped_configuration_and_charge() -> None:
	"""Read the bond scale, directed marks, cis bonds and shared oxygen from the matched views."""
	data = generator.source_data()
	ip3 = data["structures"]["ip3_145"]
	pairs = generator.expand_pairs(data["correspondences"]["ip3_145"]["pairs"])
	assert {child for child, _parent in pairs} == set(range(ip3["expected"]["atoms"]))
	documents = generator.generate_documents(data)
	roots = {key: lxml.etree.fromstring(value.encode()) for key, value in documents.items()}
	points = {key: stereo_geometry.document_atoms(root) for key, root in roots.items()}
	for key, root in roots.items():
		stereo_geometry.require_static_bond_to_label_ratio(root, key)
	for key, mapping in data["correspondences"].items():
		for child, parent in generator.expand_pairs(mapping["pairs"]):
			assert points[key][child] == pytest.approx(points["pip2_18_0_20_4"][parent], abs=1e-6)
	stereo_geometry.require_tetrahedral_page_parity(roots["ip3_145"], set(range(6)), "IP3")
	for key, start in (("pip2_18_0_20_4", 53), ("dag_18_0_20_4", 30)):
		cis = {start + 3 * index: "Z" for index in range(4)}
		stereo_geometry.require_double_bond_geometry(roots[key], cis, key)
		centers = {21} if key == "dag_18_0_20_4" else {21, *range(28, 34)}
		stereo_geometry.require_tetrahedral_page_parity(roots[key], centers, key)
	dag = generator.expand_pairs(data["correspondences"]["dag_18_0_20_4"]["pairs"])
	assert {child for child, _parent in dag} == set(range(46))
	assert {parent for _child, parent in dag} & {parent for _child, parent in pairs} == {23}
	charges = {
		key: sum(int(atom.get("charge", "0")) for atom in root.xpath("//*[local-name()='atom']"))
		for key, root in roots.items()
	}
	assert charges == {"pip2_18_0_20_4": -5, "dag_18_0_20_4": 0, "ip3_145": -6}
	for key, index, charge in (("pip2_18_0_20_4", 23, 0), ("dag_18_0_20_4", 23, 0), ("ip3_145", 10, -1)):
		oxygen = roots[key].xpath("//*[local-name()='atom']")[index]
		assert oxygen.attrib["name"] == "O" and int(oxygen.get("charge", "0")) == charge
