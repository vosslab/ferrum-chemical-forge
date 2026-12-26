//! Explicit-adapter molblock import, inspection, and export.

use crate::{
    ChemistryError, ExplicitAdapterError, MolblockVersion, MoleculeInspectionFactsV1,
    NativeTextOutputLimit, SmilesInspectionError, load_explicit_adapter, molecule_inspection_facts,
    validate_molblock_input,
};
use serde::Serialize;
use std::path::Path;
use thiserror::Error;
/// Schema identifier serialized with molblock inspection results.
pub const MOLBLOCK_INSPECTION_SCHEMA_V1: &str = "ferrum-molblock-inspection-v1";
const MOLBLOCK_CODEC_TEXT_LIMIT: NativeTextOutputLimit = NativeTextOutputLimit::ADAPTER_MAXIMUM;
/// Inspect one V2000 or V3000 molblock and return an atom-ordered graph and coordinates.
///
/// Supply the path to a trusted adapter as described in [`load_explicit_adapter`].
///
/// # Errors
///
/// Rejects invalid input before loading. Returns errors for a load failure,
/// adapter import refusal, or missing atom-aligned coordinates.
pub fn inspect_molblock(
    adapter_path: &Path,
    input: &str,
) -> Result<MolblockInspectionV1, MolblockInspectionError> {
    validate_molblock_input(input)?;
    let engine = load_explicit_adapter(adapter_path)?;
    let molecule = engine.molblock_to_molecule(input)?;
    Ok(MolblockInspectionV1 {
        schema: MOLBLOCK_INSPECTION_SCHEMA_V1,
        adapter_abi: crate::ADAPTER_ABI_VERSION,
        molecule: molecule_inspection_facts(&molecule)?,
    })
}
/// Write one SMILES as a coordinate-bearing molblock in the selected MDL version.
///
/// Supply the path to a trusted adapter as described in [`load_explicit_adapter`].
///
/// # Errors
///
/// Returns an error if the adapter cannot load, import the SMILES, or represent
/// the molecule within the selected format and output limits.
pub fn molblock_from_smiles(
    adapter_path: &Path,
    smiles: &str,
    version: MolblockVersion,
) -> Result<String, MolblockExportError> {
    let engine = load_explicit_adapter(adapter_path)?;
    let molecule = engine.smiles_to_molecule(smiles)?;
    engine
        .molecule_to_molblock(molecule.molecule(), version, MOLBLOCK_CODEC_TEXT_LIMIT)
        .map_err(MolblockExportError::Chemistry)
}
/// Versioned serialization of the complete graph extracted from one molblock.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MolblockInspectionV1 {
    schema: &'static str,
    adapter_abi: u32,
    molecule: MoleculeInspectionFactsV1,
}
/// A molblock input could not be inspected.
#[derive(Debug, Error)]
pub enum MolblockInspectionError {
    /// The selected adapter failed to load or establish ABI compatibility.
    #[error(transparent)]
    Adapter(#[from] ExplicitAdapterError),
    /// Input validation or native molblock decoding failed.
    #[error(transparent)]
    Chemistry(#[from] ChemistryError),
    /// The decoded molecule lacks the coordinates required for inspection.
    #[error(transparent)]
    Molecule(#[from] SmilesInspectionError),
}
/// A SMILES input could not be converted to the selected molblock syntax.
#[derive(Debug, Error)]
pub enum MolblockExportError {
    /// The selected adapter failed to load or establish ABI compatibility.
    #[error(transparent)]
    Adapter(#[from] ExplicitAdapterError),
    /// The SMILES was refused or the graph could not be represented as a molblock.
    #[error(transparent)]
    Chemistry(#[from] ChemistryError),
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_input_is_rejected_before_adapter_loading() {
        assert!(matches!(
            inspect_molblock(Path::new("/not/a/loaded/adapter.dylib"), ""),
            Err(MolblockInspectionError::Chemistry(
                ChemistryError::InvalidMolblockInput { .. }
            ))
        ));
    }
}
