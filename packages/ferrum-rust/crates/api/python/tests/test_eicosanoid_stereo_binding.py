"""Public mixed-stereochemistry coverage for eicosanoid preparation."""

from __future__ import annotations

import json

import pytest

import ferrum_chem


EICOSANOIDS = (
    (
        "prostaglandin_e1",
        "CCCCC[C@@H](/C=C/[C@H]1[C@@H](CC(=O)[C@@H]1CCCCCCC(=O)O)O)O",
    ),
    (
        "thromboxane_a2",
        "CCCCC[C@@H](/C=C/[C@@H]1[C@H]([C@@H]2C[C@@H](O2)O1)C/C=C\\CCCC(=O)O)O",
    ),
    (
        "prostacyclin",
        "CCCCC[C@@H](/C=C/[C@H]1[C@@H](C[C@H]2[C@@H]1C/C(=C/CCCC(=O)O)/O2)O)O",
    ),
)
PGE1_TETRAHEDRAL_PARITY_VARIANT = (
    "CCCCC[C@@H](/C=C/[C@@H]1[C@@H](CC(=O)[C@@H]1CCCCCCC(=O)O)O)O"
)


def molecule_report(smiles: str) -> tuple[str, dict[str, object]]:
    """Commit one native SMILES molecule and return its durable stereo report."""
    placement = ferrum_chem.validate_insertion_placement_v1(40.0, 200.0, 150.0)
    molecule = ferrum_chem.prepare_smiles_molecule_v1(smiles, placement)
    session = ferrum_chem.DocumentSession.load("<cdml xmlns='urn:ferrum:cdml'/>")
    operation = ferrum_chem.DocumentOperationV1.insert_molecule_v1(molecule)
    pending = session.prepare_session_operation_transition_v1(
        operation.transition_request_v1(0))
    committed = session.commit_session_operation_transition_v1(pending)
    snapshot = committed.observation.snapshot
    molecule_id = committed.observation.projection.molecules[0].document_object_id
    response = json.loads(ferrum_chem.execute_operation_v1(json.dumps({
        "schema": "ferrum-operation-request-v1",
        "request_id": "eicosanoid-mixed-stereo",
        "operation": {
            "kind": "document.molecule.report.v1",
            "snapshot": {
                "cdml": snapshot.cdml,
                "revision": snapshot.revision,
                "digest_hex": snapshot.digest,
            },
            "molecule_ids": [molecule_id],
        },
    })))
    record = response["outcome"]["report"]["records"][0]
    return snapshot.cdml, record["stereo_semantics"]


def native_stereo_facts(smiles: str) -> tuple[set[int], dict[int, str]]:
    """Read source-indexed configured centers and E/Z facts from Ferrum's native parser."""
    molecule = ferrum_chem.parse_smiles(smiles)
    centers = {
        index
        for index, atom in enumerate(molecule.atoms)
        if atom.chirality in (
            ferrum_chem.SmilesAtomChiralityV1.tetrahedral_cw,
            ferrum_chem.SmilesAtomChiralityV1.tetrahedral_ccw,
        )
    }
    configurations = {}
    for index, bond in enumerate(molecule.bonds):
        if bond.stereo in (
            ferrum_chem.SmilesBondStereoV1.e,
            ferrum_chem.SmilesBondStereoV1.trans,
        ):
            configurations[index] = "e"
        if bond.stereo in (
            ferrum_chem.SmilesBondStereoV1.z,
            ferrum_chem.SmilesBondStereoV1.cis,
        ):
            configurations[index] = "z"
    return centers, configurations


@pytest.mark.parametrize(("name", "smiles"), EICOSANOIDS)
def test_eicosanoid_preparation_retains_native_stereo(
        name: str, smiles: str) -> None:
    """Each named lipid retains every native configured center and E/Z bond."""
    cdml, semantics = molecule_report(smiles)
    native_centers, native_configurations = native_stereo_facts(smiles)
    report_centers = {entry["center"] for entry in semantics["tetrahedral"]}
    report_configurations = {
        entry["bond_index"]: entry["configuration"]
        for entry in semantics["double_bonds"]
    }

    assert report_centers == native_centers, name
    assert report_configurations == native_configurations, name
    assert len(semantics["tetrahedral"]) == len(native_centers), name
    assert len(semantics["double_bonds"]) == len(native_configurations), name
    assert 'type="w1"' in cdml or 'type="h1"' in cdml, name


def test_eicosanoid_tetrahedral_parity_does_not_change_alkene_configuration() -> None:
    """Changing one tetrahedral center leaves the independent E/Z fact intact."""
    _, original = molecule_report(EICOSANOIDS[0][1])
    _, inverted = molecule_report(PGE1_TETRAHEDRAL_PARITY_VARIANT)

    assert original["tetrahedral"] != inverted["tetrahedral"]
    assert original["double_bonds"] == inverted["double_bonds"]
