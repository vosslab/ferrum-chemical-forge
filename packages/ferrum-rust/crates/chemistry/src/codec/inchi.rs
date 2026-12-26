//! Explicit-adapter InChI import, export, and InChIKey observation.

use std::path::Path;

use serde::Serialize;
use thiserror::Error;

use crate::{
    ChemistryError, ExplicitAdapterError, InchiMode, MoleculeInspectionFactsV1,
    NativeTextOutputLimit, SmilesInspectionError, load_explicit_adapter, molecule_inspection_facts,
    validate_inchi_input,
};

/// Machine-readable schema emitted by InChI inspection.
pub const INCHI_INSPECTION_SCHEMA_V1: &str = "ferrum-inchi-inspection-v1";
const INCHI_CODEC_TEXT_LIMIT: NativeTextOutputLimit = NativeTextOutputLimit::ADAPTER_MAXIMUM;
/// Return an InChIKey and atom-ordered molecular facts from one InChI line.
///
/// Supply the path to a trusted adapter as described in [`load_explicit_adapter`].
///
/// # Errors
///
/// Rejects malformed or oversized InChI before loading. Returns errors for a
/// load failure, a refused InChI operation, or missing atom-aligned coordinates.
pub fn inspect_inchi(
    adapter_path: &Path,
    inchi: &str,
) -> Result<InchiInspectionV1, InchiInspectionError> {
    validate_inchi_input(inchi)?;
    let engine = load_explicit_adapter(adapter_path)?;
    let inchi_key = engine.inchi_to_inchi_key(inchi)?;
    let molecule = engine.inchi_to_molecule(inchi)?;
    Ok(InchiInspectionV1 {
        schema: INCHI_INSPECTION_SCHEMA_V1,
        adapter_abi: crate::ADAPTER_ABI_VERSION,
        inchi_key,
        molecule: molecule_inspection_facts(&molecule)?,
    })
}
/// Parse one SMILES and write the requested Standard or fixed-hydrogen InChI profile.
///
/// Supply the path to a trusted adapter as described in [`load_explicit_adapter`].
///
/// # Errors
///
/// Returns an error if the adapter cannot load or complete either the SMILES
/// import or the bounded InChI writer.
pub fn inchi_from_smiles(
    adapter_path: &Path,
    smiles: &str,
    mode: InchiMode,
) -> Result<String, InchiExportError> {
    let engine = load_explicit_adapter(adapter_path)?;
    let molecule = engine.smiles_to_molecule(smiles)?;
    engine
        .molecule_to_inchi(molecule.molecule(), mode, INCHI_CODEC_TEXT_LIMIT)
        .map_err(InchiExportError::Chemistry)
}
/// Versioned serialization of an InChIKey, graph, and atom-aligned coordinates.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct InchiInspectionV1 {
    schema: &'static str,
    adapter_abi: u32,
    inchi_key: String,
    molecule: MoleculeInspectionFactsV1,
}
/// An InChI input could not be converted to an InChIKey and inspected molecule.
#[derive(Debug, Error)]
pub enum InchiInspectionError {
    /// The selected adapter failed to load or establish ABI compatibility.
    #[error(transparent)]
    Adapter(#[from] ExplicitAdapterError),
    /// Input validation, InChIKey generation, or molecule import failed.
    #[error(transparent)]
    Chemistry(#[from] ChemistryError),
    /// The imported graph lacks the atom-aligned coordinates needed for inspection.
    #[error(transparent)]
    Molecule(#[from] SmilesInspectionError),
}
/// A SMILES input could not be converted to the requested InChI profile.
#[derive(Debug, Error)]
pub enum InchiExportError {
    /// The selected adapter failed to load or establish ABI compatibility.
    #[error(transparent)]
    Adapter(#[from] ExplicitAdapterError),
    /// The adapter refused the SMILES import or could not write the requested InChI.
    #[error(transparent)]
    Chemistry(#[from] ChemistryError),
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_inchi_is_rejected_before_adapter_loading() {
        assert!(matches!(
            inspect_inchi(Path::new("/not/a/loaded/adapter.dylib"), "methane"),
            Err(InchiInspectionError::Chemistry(
                ChemistryError::InvalidInchiInput { .. }
            ))
        ));
    }
}
