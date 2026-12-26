//! Explicit-adapter single-record SDF export and bounded inspection.

use crate::{
    ChemistryError, ExplicitAdapterError, MolblockVersion, MoleculeInspectionFactsV1,
    NativeTextOutputLimit, SdfError, SdfProperty, SdfRecord, SmilesInspectionError,
    load_explicit_adapter, molecule_inspection_facts, validate_sdf_input,
};
use serde::Serialize;
use std::path::Path;
use thiserror::Error;
/// Schema identifier serialized with SDF inspection results.
pub const SDF_INSPECTION_SCHEMA_V1: &str = "ferrum-sdf-inspection-v1";
const SDF_CODEC_TEXT_LIMIT: NativeTextOutputLimit = NativeTextOutputLimit::ADAPTER_MAXIMUM;
/// Write one SMILES as an SDF record with a title and ordered `NAME=VALUE` properties.
///
/// Supply the path to a trusted adapter as described in [`load_explicit_adapter`].
///
/// # Errors
///
/// Returns an error for malformed property arguments, invalid record text,
/// an unavailable adapter, or rejected SMILES import or SDF export.
pub fn sdf_from_smiles(
    adapter_path: &Path,
    smiles: &str,
    title: &str,
    property_arguments: &[String],
    version: MolblockVersion,
) -> Result<String, SdfExportError> {
    let properties = property_arguments
        .iter()
        .map(|argument| {
            let (name, value) = argument.split_once('=').ok_or_else(|| {
                SdfExportError::InvalidPropertyArgument {
                    argument: argument.clone(),
                }
            })?;
            SdfProperty::new(name, value).map_err(SdfExportError::Record)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let engine = load_explicit_adapter(adapter_path)?;
    let molecule = engine.smiles_to_molecule(smiles)?;
    let record = SdfRecord::new(molecule.molecule().clone(), title, properties)?;
    engine
        .records_to_sdf(&[record], version, SDF_CODEC_TEXT_LIMIT)
        .map_err(SdfExportError::Chemistry)
}
/// Inspect bounded SDF text, preserving source record order and ordered properties.
///
/// Supply the path to a trusted adapter as described in [`load_explicit_adapter`].
///
/// # Errors
///
/// Rejects invalid input before loading. Returns errors for a load failure,
/// SDF import refusal, or a record without atom-aligned coordinates.
pub fn inspect_sdf(
    adapter_path: &Path,
    input: &str,
) -> Result<SdfInspectionV1, SdfInspectionError> {
    validate_sdf_input(input)?;
    let engine = load_explicit_adapter(adapter_path)?;
    let records = engine
        .sdf_to_records(input)?
        .into_iter()
        .map(|record| {
            let molecule = molecule_inspection_facts(record.molecule())?;
            let properties = record
                .properties()
                .iter()
                .map(|property| SdfPropertyInspectionV1 {
                    name: property.name().to_owned(),
                    value: property.value().to_owned(),
                })
                .collect();
            Ok(SdfRecordInspectionV1 {
                title: record.title().to_owned(),
                properties,
                molecule,
            })
        })
        .collect::<Result<Vec<_>, SdfInspectionError>>()?;
    Ok(SdfInspectionV1 {
        schema: SDF_INSPECTION_SCHEMA_V1,
        adapter_abi: crate::ADAPTER_ABI_VERSION,
        records,
    })
}
/// Versioned serialization of the ordered records in an SDF input.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SdfInspectionV1 {
    schema: &'static str,
    adapter_abi: u32,
    records: Vec<SdfRecordInspectionV1>,
}
/// Title, ordered properties, and inspected molecule from one SDF record.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SdfRecordInspectionV1 {
    title: String,
    properties: Vec<SdfPropertyInspectionV1>,
    molecule: MoleculeInspectionFactsV1,
}
/// The name and text of one retained SDF property, kept as a record entry.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SdfPropertyInspectionV1 {
    name: String,
    value: String,
}
/// One SMILES could not be exported as an SDF record.
#[derive(Debug, Error)]
pub enum SdfExportError {
    /// The selected adapter failed to load or establish ABI compatibility.
    #[error(transparent)]
    Adapter(#[from] ExplicitAdapterError),
    /// A property argument omitted the equals separator.
    #[error("SDF property must use NAME=VALUE syntax: {argument}")]
    InvalidPropertyArgument {
        /// The property argument as supplied by the caller.
        argument: String,
    },
    /// Record title or properties violate SDF field constraints.
    #[error(transparent)]
    Record(#[from] SdfError),
    /// SMILES import or bounded native SDF writing failed.
    #[error(transparent)]
    Chemistry(#[from] ChemistryError),
}
/// An SDF document could not be inspected as an ordered sequence of records.
#[derive(Debug, Error)]
pub enum SdfInspectionError {
    /// The selected adapter failed to load or establish ABI compatibility.
    #[error(transparent)]
    Adapter(#[from] ExplicitAdapterError),
    /// Input validation or native SDF decoding failed.
    #[error(transparent)]
    Chemistry(#[from] ChemistryError),
    /// An imported molecule lacks the coordinates required for inspection.
    #[error(transparent)]
    Molecule(#[from] SmilesInspectionError),
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_input_is_rejected_before_adapter_loading() {
        assert!(matches!(
            inspect_sdf(Path::new("/not/a/loaded/adapter.dylib"), ""),
            Err(SdfInspectionError::Chemistry(
                ChemistryError::InvalidSdfInput { .. }
            ))
        ));
    }
}
