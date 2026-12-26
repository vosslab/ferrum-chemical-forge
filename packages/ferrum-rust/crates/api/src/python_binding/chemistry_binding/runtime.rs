//! Packaged native-runtime lookup and Python error translation.

use std::path::{Path, PathBuf};

use ferrum_chemistry::{ChemistryError as RustChemistryError, NativeChemEngine};
use pyo3::prelude::*;

use super::{
    ChemistryBoundary, ChemistryCodec, ChemistryParse, ChemistryUnavailable, InvalidInchi,
    InvalidMolblock, InvalidSdf, InvalidSmiles,
};

pub(in super::super) fn packaged_native_engine(
    py: Python<'_>,
    operation: &'static str,
) -> PyResult<(NativeChemEngine, PathBuf)> {
    let library_path = packaged_library_path(py, operation)?;
    match super::super::super::staged_extension_native_engine_v1() {
        Ok(engine) => Ok((engine, library_path)),
        Err(error) => Err(map_load_error(py, operation, &library_path, error)?),
    }
}

pub(in super::super) fn packaged_library_path(
    py: Python<'_>,
    operation: &'static str,
) -> PyResult<PathBuf> {
    match super::super::super::staged_extension_library_path_v1() {
        Some(library_path) => Ok(library_path),
        None => Err(unavailable_error(
            py,
            operation,
            "Ferrum-Chem extension origin was not initialized".to_owned(),
        )?),
    }
}

pub(in super::super) fn map_load_error(
    py: Python<'_>,
    operation: &'static str,
    _library_path: &Path,
    _error: RustChemistryError,
) -> PyResult<PyErr> {
    unavailable_error(
        py,
        operation,
        "Ferrum chemistry runtime is unavailable".to_owned(),
    )
}

pub(in super::super) fn map_packaged_operation_error(
    py: Python<'_>,
    operation: &'static str,
    _library_path: &Path,
    error: RustChemistryError,
) -> PyResult<PyErr> {
    if is_packaged_runtime_failure(&error) {
        return unavailable_error(
            py,
            operation,
            "Ferrum chemistry runtime is unavailable".to_owned(),
        );
    }
    match error {
        RustChemistryError::OperationUnavailable { operation } => unavailable_error(
            py,
            operation,
            format!("chemistry operation is unavailable: {operation}"),
        ),
        error => {
            let mapped = map_chemistry_error(py, error)?;
            mapped.value(py).setattr("operation", operation)?;
            apply_packaged_error_metadata(
                py,
                &mapped,
                operation,
                "chemistry_operation_refused",
                "inspect_input_or_choose_a_supported_operation",
            )?;
            Ok(mapped)
        }
    }
}

pub(in super::super) fn map_chemistry_error(
    py: Python<'_>,
    error: RustChemistryError,
) -> PyResult<PyErr> {
    if is_packaged_runtime_failure(&error) {
        return unavailable_error(
            py,
            "chemistry",
            "Ferrum chemistry runtime is unavailable".to_owned(),
        );
    }
    match error {
        RustChemistryError::InvalidSmilesInput { reason } => {
            structured_error(py, InvalidSmiles::new_err, reason, None, None)
        }
        RustChemistryError::InvalidSdfInput { reason } => {
            structured_error(py, InvalidSdf::new_err, reason, None, None)
        }
        RustChemistryError::InvalidMolblockInput { reason } => {
            structured_error(py, InvalidMolblock::new_err, reason, None, None)
        }
        RustChemistryError::InvalidInchiInput { reason } => {
            structured_error(py, InvalidInchi::new_err, reason, None, None)
        }
        RustChemistryError::OperationUnavailable { operation } => structured_error(
            py,
            ChemistryUnavailable::new_err,
            format!("chemistry operation is unavailable: {operation}"),
            Some(operation),
            None,
        ),
        RustChemistryError::ResourceExhausted { operation } => structured_error(
            py,
            ChemistryBoundary::new_err,
            format!("chemistry operation exhausted memory while producing {operation}"),
            Some(operation),
            None,
        ),
        RustChemistryError::NativeRejected { status, reason } => {
            structured_error(py, ChemistryParse::new_err, reason, None, Some(status))
        }
        RustChemistryError::CodecFailed { codec, reason } => {
            let error = ChemistryCodec::new_err(reason.clone());
            let value = error.value(py);
            value.setattr("reason", reason)?;
            value.setattr("codec", codec)?;
            Ok(error)
        }
        RustChemistryError::KekulizationFailed { reason }
        | RustChemistryError::CoordinateGenerationFailed { reason } => {
            structured_error(py, ChemistryBoundary::new_err, reason, None, None)
        }
        error => unreachable!("native boundary errors are closed before Python mapping: {error:?}"),
    }
}

fn is_packaged_runtime_failure(error: &RustChemistryError) -> bool {
    matches!(
        error,
        RustChemistryError::NativeBoundary { .. }
            | RustChemistryError::MalformedNativeResponse { .. }
            | RustChemistryError::TruncatedNativeResponse
            | RustChemistryError::TrailingNativeResponse
            | RustChemistryError::NativeRejected { .. }
            | RustChemistryError::UnsupportedNativeRequest { .. }
    )
}

fn unavailable_error(py: Python<'_>, operation: &str, reason: String) -> PyResult<PyErr> {
    let error = ChemistryUnavailable::new_err(reason.clone());
    let value = error.value(py);
    value.setattr("reason", reason)?;
    value.setattr("operation", operation)?;
    value.setattr("category", "chemistry_unavailable")?;
    value.setattr("recovery", "verify_ferrum_installation")?;
    Ok(error)
}

fn apply_packaged_error_metadata(
    py: Python<'_>,
    error: &PyErr,
    operation: &str,
    category: &str,
    recovery: &str,
) -> PyResult<()> {
    let value = error.value(py);
    value.setattr("operation", operation)?;
    value.setattr("category", category)?;
    value.setattr("recovery", recovery)
}

fn structured_error(
    py: Python<'_>,
    constructor: impl FnOnce(String) -> PyErr,
    reason: String,
    operation: Option<&str>,
    status: Option<u32>,
) -> PyResult<PyErr> {
    let error = constructor(reason.clone());
    let value = error.value(py);
    value.setattr("reason", reason)?;
    if let Some(operation) = operation {
        value.setattr("operation", operation)?;
    }
    if let Some(status) = status {
        value.setattr("status", status)?;
    }
    Ok(error)
}
