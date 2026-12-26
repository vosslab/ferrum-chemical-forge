//! Safe explicit-path loading for native chemistry operations.

use std::fs;
use std::path::Path;

use crate::{ChemistryError, NativeChemEngine};
use thiserror::Error;

/// Load exactly one caller-selected native adapter without discovery.
///
/// Supply an absolute path to a trusted Ferrum adapter build from a directory
/// controlled by the caller or system administrator. Loading runs native code
/// with the process's permissions. See [`NativeChemEngine::load`] for the ABI
/// contract. The file metadata check is a path validation step.
///
/// # Errors
///
/// Returns [`ExplicitAdapterError`] if the path is relative, metadata cannot
/// be read, the final path component is a symlink or non-file, or the adapter
/// fails to load or pass compatibility checks.
pub fn load_explicit_adapter(
    adapter_path: &Path,
) -> Result<NativeChemEngine, ExplicitAdapterError> {
    if !adapter_path.is_absolute() {
        return Err(ExplicitAdapterError::RelativePath {
            path: adapter_path.display().to_string(),
        });
    }
    let metadata =
        fs::symlink_metadata(adapter_path).map_err(|source| ExplicitAdapterError::Metadata {
            path: adapter_path.display().to_string(),
            source,
        })?;
    if metadata.file_type().is_symlink() || !metadata.file_type().is_file() {
        return Err(ExplicitAdapterError::UnsafePath {
            path: adapter_path.display().to_string(),
        });
    }
    NativeChemEngine::load(adapter_path).map_err(ExplicitAdapterError::Chemistry)
}

/// A caller-selected adapter path that cannot be loaded without discovery.
#[derive(Debug, Error)]
pub enum ExplicitAdapterError {
    /// The explicit loader requires an absolute path.
    #[error("adapter path must be absolute: {path}")]
    RelativePath {
        /// The rejected path as displayed by the host platform.
        path: String,
    },
    /// Adapter metadata could not be read before dynamic loading.
    #[error("could not inspect adapter path {path}: {source}")]
    Metadata {
        /// The path whose metadata could not be read.
        path: String,
        /// The metadata lookup error from the host filesystem.
        #[source]
        source: std::io::Error,
    },
    /// The path is symbolic or does not identify a regular file.
    #[error("adapter path must name a regular non-symbolic-link file: {path}")]
    UnsafePath {
        /// The path rejected by the file-type check.
        path: String,
    },
    /// The loader could not open the library or validate its ABI contract.
    #[error(transparent)]
    Chemistry(#[from] ChemistryError),
}
