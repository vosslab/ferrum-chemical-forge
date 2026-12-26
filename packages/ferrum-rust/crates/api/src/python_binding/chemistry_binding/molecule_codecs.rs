//! SMILES, molblock, InChI, and SMARTS adapters for frozen molecules.

use ferrum_chemistry::{
    SmilesMolecule, validate_inchi_input, validate_molblock_input, validate_smiles_input,
};
use pyo3::prelude::*;
use pyo3::types::PyTuple;

use super::runtime::{map_chemistry_error, map_packaged_operation_error, packaged_native_engine};
use super::value_conversion::{atom_chirality, bond_direction, bond_order, bond_stereo};
use super::{
    PYTHON_CHEMISTRY_TEXT_LIMIT, PyInchiModeV1, PyMolblockVersionV1, PySmilesAtomV1,
    PySmilesBondV1, PySmilesMoleculeV1, PySmilesPoint2V1,
};

/// Parse SMILES through exactly the ABI-4 library shipped beside this extension.
///
/// The GIL remains held throughout the call. The adapter is not thread-safe,
/// and this direct boundary intentionally has no cache or alternative lookup.
#[pyfunction]
pub(super) fn parse_smiles(py: Python<'_>, smiles: String) -> PyResult<PySmilesMoleculeV1> {
    if let Err(error) = validate_smiles_input(&smiles) {
        return Err(map_chemistry_error(py, error)?);
    }
    let (engine, library_path) = packaged_native_engine(py, "parse_smiles")?;
    let molecule = match engine.smiles_to_molecule(&smiles) {
        Ok(molecule) => molecule,
        Err(error) => {
            return Err(map_packaged_operation_error(
                py,
                "parse_smiles",
                &library_path,
                error,
            )?);
        }
    };
    molecule_to_python(py, molecule)
}

/// Import one bounded V2000 or V3000 molblock through the packaged adapter.
#[pyfunction]
pub(super) fn molblock_to_molecule(
    py: Python<'_>,
    molblock: String,
) -> PyResult<PySmilesMoleculeV1> {
    if let Err(error) = validate_molblock_input(&molblock) {
        return Err(map_chemistry_error(py, error)?);
    }
    let (engine, library_path) = packaged_native_engine(py, "molblock_to_molecule")?;
    let molecule = match engine.molblock_to_molecule(&molblock) {
        Ok(molecule) => molecule,
        Err(error) => {
            return Err(map_packaged_operation_error(
                py,
                "molblock_to_molecule",
                &library_path,
                error,
            )?);
        }
    };
    molecule_to_python(py, molecule)
}

/// Import one bounded standard or non-standard InChI through the packaged adapter.
#[pyfunction]
pub(super) fn parse_inchi(py: Python<'_>, inchi: String) -> PyResult<PySmilesMoleculeV1> {
    if let Err(error) = validate_inchi_input(&inchi) {
        return Err(map_chemistry_error(py, error)?);
    }
    let (engine, library_path) = packaged_native_engine(py, "parse_inchi")?;
    let molecule = match engine.inchi_to_molecule(&inchi) {
        Ok(molecule) => molecule,
        Err(error) => {
            return Err(map_packaged_operation_error(
                py,
                "parse_inchi",
                &library_path,
                error,
            )?);
        }
    };
    molecule_to_python(py, molecule)
}

/// Export one frozen native molecule as SMARTS through its packaged ABI-4 adapter.
#[pyfunction]
pub(super) fn molecule_to_smarts(
    py: Python<'_>,
    molecule: PyRef<'_, PySmilesMoleculeV1>,
) -> PyResult<String> {
    let (engine, library_path) = packaged_native_engine(py, "molecule_to_smarts")?;
    match engine.molecule_to_smarts(molecule.molecule.molecule()) {
        Ok(smarts) => Ok(smarts),
        Err(error) => Err(map_packaged_operation_error(
            py,
            "molecule_to_smarts",
            &library_path,
            error,
        )?),
    }
}

/// Export one frozen native molecule with its exact coordinates as a molblock.
#[pyfunction]
pub(super) fn molecule_to_molblock(
    py: Python<'_>,
    molecule: PyRef<'_, PySmilesMoleculeV1>,
    version: PyRef<'_, PyMolblockVersionV1>,
) -> PyResult<String> {
    let (engine, library_path) = packaged_native_engine(py, "molecule_to_molblock")?;
    match engine.molecule_to_molblock(
        molecule.molecule.molecule(),
        version.into_rust(),
        PYTHON_CHEMISTRY_TEXT_LIMIT,
    ) {
        Ok(molblock) => Ok(molblock),
        Err(error) => Err(map_packaged_operation_error(
            py,
            "molecule_to_molblock",
            &library_path,
            error,
        )?),
    }
}

/// Export one frozen molecule through an explicit closed InChI mode.
#[pyfunction]
pub(super) fn molecule_to_inchi(
    py: Python<'_>,
    molecule: PyRef<'_, PySmilesMoleculeV1>,
    mode: PyRef<'_, PyInchiModeV1>,
) -> PyResult<String> {
    let (engine, library_path) = packaged_native_engine(py, "molecule_to_inchi")?;
    match engine.molecule_to_inchi(
        molecule.molecule.molecule(),
        (*mode).into_rust(),
        PYTHON_CHEMISTRY_TEXT_LIMIT,
    ) {
        Ok(inchi) => Ok(inchi),
        Err(error) => Err(map_packaged_operation_error(
            py,
            "molecule_to_inchi",
            &library_path,
            error,
        )?),
    }
}

/// Derive the official InChIKey for one bounded InChI line.
#[pyfunction]
pub(super) fn inchi_to_inchi_key(py: Python<'_>, inchi: String) -> PyResult<String> {
    if let Err(error) = validate_inchi_input(&inchi) {
        return Err(map_chemistry_error(py, error)?);
    }
    let (engine, library_path) = packaged_native_engine(py, "inchi_to_inchi_key")?;
    match engine.inchi_to_inchi_key(&inchi) {
        Ok(key) => Ok(key),
        Err(error) => Err(map_packaged_operation_error(
            py,
            "inchi_to_inchi_key",
            &library_path,
            error,
        )?),
    }
}

pub(super) fn molecule_to_python(
    py: Python<'_>,
    molecule: SmilesMolecule,
) -> PyResult<PySmilesMoleculeV1> {
    let graph = molecule.molecule();
    let atoms = graph
        .atoms()
        .iter()
        .map(|atom| {
            Ok(PySmilesAtomV1 {
                atomic_number: atom.atomic_number().get(),
                formal_charge: atom.formal_charge(),
                isotope: atom.isotope(),
                explicit_hydrogens: atom.explicit_hydrogens(),
                aromatic: atom.is_aromatic(),
                chirality: Py::new(py, atom_chirality(atom.chirality()))?,
                radical_electrons: atom.radical_electrons(),
                no_implicit: atom.no_implicit(),
                atom_map_number: atom.atom_map_number(),
            })
        })
        .collect::<PyResult<Vec<_>>>()?;
    let bonds = graph
        .bonds()
        .iter()
        .map(|bond| {
            Ok(PySmilesBondV1 {
                start: bond.start(),
                end: bond.end(),
                order: Py::new(py, bond_order(bond.order()))?,
                aromatic: bond.is_aromatic(),
                stereo: Py::new(py, bond_stereo(bond.stereo()))?,
                direction: Py::new(py, bond_direction(bond.direction()))?,
                stereo_atoms: bond.stereo_atoms(),
            })
        })
        .collect::<PyResult<Vec<_>>>()?;
    let coordinates = graph
        .coordinates()
        .ok_or_else(|| {
            super::ChemistryBoundary::new_err("ABI-4 molecule omitted atom coordinates")
        })?
        .points()
        .iter()
        .map(|point| PySmilesPoint2V1 {
            x: point.x(),
            y: point.y(),
        })
        .collect::<Vec<_>>();
    let canonical_smiles = molecule.canonical_smiles().to_owned();
    Ok(PySmilesMoleculeV1 {
        canonical_smiles,
        atoms: PyTuple::new(py, atoms)?.unbind(),
        bonds: PyTuple::new(py, bonds)?.unbind(),
        coordinates: PyTuple::new(py, coordinates)?.unbind(),
        molecule,
    })
}
