//! Explicit-adapter canonical SMILES and SMARTS export.

use crate::{ChemistryError, ExplicitAdapterError, NativeTextOutputLimit, load_explicit_adapter};
use std::path::Path;
use thiserror::Error;
const SMARTS_CODEC_SMILES_TEXT_LIMIT: NativeTextOutputLimit =
    NativeTextOutputLimit::ADAPTER_MAXIMUM;
/// Import and rewrite SMILES as canonical isomeric SMILES using one adapter build.
///
/// Supply the path to a trusted adapter as described in [`load_explicit_adapter`].
///
/// # Errors
///
/// Returns an error when the adapter cannot load, the SMILES is refused, or the
/// canonical writer fails or exceeds the output budget.
pub fn canonical_smiles_from_smiles(
    adapter_path: &Path,
    smiles: &str,
) -> Result<String, CanonicalSmilesError> {
    let engine = load_explicit_adapter(adapter_path)?;
    let molecule = engine.smiles_to_molecule(smiles)?;
    engine
        .molecule_to_smiles(molecule.molecule(), SMARTS_CODEC_SMILES_TEXT_LIMIT)
        .map_err(CanonicalSmilesError::Chemistry)
}
/// Import one SMILES and export its molecule as SMARTS using the loaded adapter.
///
/// Supply the path to a trusted adapter as described in [`load_explicit_adapter`].
///
/// # Errors
///
/// Returns an error when the adapter cannot load or refuses the import or
/// SMARTS export.
pub fn smarts_from_smiles(adapter_path: &Path, smiles: &str) -> Result<String, SmartsExportError> {
    let engine = load_explicit_adapter(adapter_path)?;
    let molecule = engine.smiles_to_molecule(smiles)?;
    engine
        .molecule_to_smarts(molecule.molecule())
        .map_err(SmartsExportError::Chemistry)
}
/// A SMILES input could not be imported and rewritten canonically.
#[derive(Debug, Error)]
pub enum CanonicalSmilesError {
    /// The selected adapter failed to load or establish ABI compatibility.
    #[error(transparent)]
    Adapter(#[from] ExplicitAdapterError),
    /// The adapter refused the input or failed to write bounded canonical SMILES.
    #[error(transparent)]
    Chemistry(#[from] ChemistryError),
}
/// A molecule imported from SMILES could not be exported as SMARTS.
#[derive(Debug, Error)]
pub enum SmartsExportError {
    /// The selected adapter failed to load or establish ABI compatibility.
    #[error(transparent)]
    Adapter(#[from] ExplicitAdapterError),
    /// The SMILES import or SMARTS writer failed.
    #[error(transparent)]
    Chemistry(#[from] ChemistryError),
}
