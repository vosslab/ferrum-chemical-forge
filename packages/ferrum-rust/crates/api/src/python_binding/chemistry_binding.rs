//! Direct, owned SMILES binding over Ferrum's ABI-4 chemistry engine.
//!
//! This module finds only the library shipped beside the extension, copies all
//! input and output at the call boundary, and never retains a native handle.

use ferrum_chemistry::{
    InchiMode, MolblockVersion, NativeTextOutputLimit, SdfRecord, SmilesMolecule,
};
use pyo3::create_exception;
use pyo3::prelude::*;
use pyo3::types::PyTuple;

use super::binding::FerrumError;

mod molecule_codecs;
mod runtime;
mod sdf_codecs;
mod sdf_values;
mod value_conversion;

use molecule_codecs::{
    inchi_to_inchi_key, molblock_to_molecule, molecule_to_inchi, molecule_to_molblock,
    molecule_to_smarts, parse_inchi, parse_smiles,
};
pub(super) use runtime::{
    map_chemistry_error, map_load_error, map_packaged_operation_error, packaged_library_path,
};
use sdf_codecs::{prepare_sdf_record, records_to_sdf, sdf_to_records};
use sdf_values::{PyImportedSdfRecordV1, PySdfPropertyV1};

const PYTHON_CHEMISTRY_TEXT_LIMIT: NativeTextOutputLimit = NativeTextOutputLimit::ADAPTER_MAXIMUM;

create_exception!(ferrum_chem, ChemistryError, FerrumError);
create_exception!(ferrum_chem, InvalidSmiles, ChemistryError);
create_exception!(ferrum_chem, InvalidSdf, ChemistryError);
create_exception!(ferrum_chem, InvalidMolblock, ChemistryError);
create_exception!(ferrum_chem, InvalidInchi, ChemistryError);
create_exception!(ferrum_chem, ChemistryUnavailable, ChemistryError);
create_exception!(ferrum_chem, ChemistryParse, ChemistryError);
create_exception!(ferrum_chem, ChemistryCodec, ChemistryError);
create_exception!(ferrum_chem, ChemistryBoundary, ChemistryError);

/// Closed ABI-4 atom chirality vocabulary.
#[pyclass(
    frozen,
    eq,
    hash,
    module = "ferrum_chem",
    name = "SmilesAtomChiralityV1",
    rename_all = "snake_case"
)]
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum PySmilesAtomChiralityV1 {
    Unspecified,
    TetrahedralCw,
    TetrahedralCcw,
    Other,
}

/// Closed ABI-4 bond order vocabulary.
#[pyclass(
    frozen,
    eq,
    hash,
    module = "ferrum_chem",
    name = "SmilesBondOrderV1",
    rename_all = "snake_case"
)]
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum PySmilesBondOrderV1 {
    Aromatic,
    Single,
    Double,
    Triple,
    Quadruple,
}

/// Closed ABI-4 bond stereo vocabulary.
#[pyclass(
    frozen,
    eq,
    hash,
    module = "ferrum_chem",
    name = "SmilesBondStereoV1",
    rename_all = "snake_case"
)]
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum PySmilesBondStereoV1 {
    None,
    Any,
    Z,
    E,
    Cis,
    Trans,
    Other,
}

/// Closed ABI-4 bond drawing-direction vocabulary.
#[pyclass(
    frozen,
    eq,
    hash,
    module = "ferrum_chem",
    name = "SmilesBondDirectionV1",
    rename_all = "snake_case"
)]
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum PySmilesBondDirectionV1 {
    None,
    BeginWedge,
    BeginDash,
    EndUpRight,
    EndDownRight,
    Other,
}

/// Closed molfile syntax vocabulary for explicit native export.
#[pyclass(
    frozen,
    eq,
    hash,
    module = "ferrum_chem",
    name = "MolblockVersionV1",
    rename_all = "snake_case"
)]
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(crate) enum PyMolblockVersionV1 {
    V2000,
    V3000,
}

impl PyMolblockVersionV1 {
    pub(crate) const fn into_rust(self) -> MolblockVersion {
        match self {
            Self::V2000 => MolblockVersion::V2000,
            Self::V3000 => MolblockVersion::V3000,
        }
    }

    pub(crate) const fn from_rust(version: MolblockVersion) -> Self {
        match version {
            MolblockVersion::V2000 => Self::V2000,
            MolblockVersion::V3000 => Self::V3000,
        }
    }
}

/// Closed InChI serialization vocabulary.
#[pyclass(
    frozen,
    eq,
    hash,
    module = "ferrum_chem",
    name = "InchiModeV1",
    rename_all = "snake_case"
)]
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(crate) enum PyInchiModeV1 {
    Standard,
    FixedHydrogen,
}

impl PyInchiModeV1 {
    pub(crate) const fn into_rust(self) -> InchiMode {
        match self {
            Self::Standard => InchiMode::Standard,
            Self::FixedHydrogen => InchiMode::FixedHydrogen,
        }
    }
}

/// Immutable two-dimensional coordinate copied from an ABI-4 molecule.
#[pyclass(frozen, module = "ferrum_chem", name = "SmilesPoint2V1")]
#[derive(Clone)]
struct PySmilesPoint2V1 {
    #[pyo3(get)]
    x: f64,
    #[pyo3(get)]
    y: f64,
}

/// Immutable complete atom vocabulary copied from an ABI-4 molecule.
#[pyclass(frozen, module = "ferrum_chem", name = "SmilesAtomV1")]
struct PySmilesAtomV1 {
    #[pyo3(get)]
    atomic_number: u8,
    #[pyo3(get)]
    formal_charge: Option<i32>,
    #[pyo3(get)]
    isotope: Option<u16>,
    #[pyo3(get)]
    explicit_hydrogens: Option<u16>,
    #[pyo3(get)]
    aromatic: bool,
    #[pyo3(get)]
    chirality: Py<PySmilesAtomChiralityV1>,
    #[pyo3(get)]
    radical_electrons: u8,
    #[pyo3(get)]
    no_implicit: bool,
    #[pyo3(get)]
    atom_map_number: Option<u32>,
}

/// Immutable complete bond vocabulary copied from an ABI-4 molecule.
#[pyclass(frozen, module = "ferrum_chem", name = "SmilesBondV1")]
struct PySmilesBondV1 {
    #[pyo3(get)]
    start: usize,
    #[pyo3(get)]
    end: usize,
    #[pyo3(get)]
    order: Py<PySmilesBondOrderV1>,
    #[pyo3(get)]
    aromatic: bool,
    #[pyo3(get)]
    stereo: Py<PySmilesBondStereoV1>,
    #[pyo3(get)]
    direction: Py<PySmilesBondDirectionV1>,
    #[pyo3(get)]
    stereo_atoms: Option<(usize, usize)>,
}

/// Frozen, native-handle-free molecule result from [`parse_smiles`].
#[pyclass(frozen, module = "ferrum_chem", name = "SmilesMoleculeV1")]
pub(crate) struct PySmilesMoleculeV1 {
    molecule: SmilesMolecule,
    #[pyo3(get)]
    canonical_smiles: String,
    #[pyo3(get)]
    atoms: Py<PyTuple>,
    #[pyo3(get)]
    bonds: Py<PyTuple>,
    #[pyo3(get)]
    coordinates: Py<PyTuple>,
}

/// Immutable coordinate-bearing molecule record prepared for SDF export.
#[pyclass(frozen, module = "ferrum_chem", name = "SdfRecordV1")]
struct PySdfRecordV1 {
    record: SdfRecord,
    #[pyo3(get)]
    molecule: Py<PySmilesMoleculeV1>,
    #[pyo3(get)]
    title: String,
    #[pyo3(get)]
    properties: Py<PyTuple>,
}

/// Register the direct ABI-4 SMILES boundary.
pub(crate) fn initialize(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("ChemistryError", module.py().get_type::<ChemistryError>())?;
    module.add("InvalidSmiles", module.py().get_type::<InvalidSmiles>())?;
    module.add("InvalidSdf", module.py().get_type::<InvalidSdf>())?;
    module.add("InvalidMolblock", module.py().get_type::<InvalidMolblock>())?;
    module.add("InvalidInchi", module.py().get_type::<InvalidInchi>())?;
    module.add(
        "ChemistryUnavailable",
        module.py().get_type::<ChemistryUnavailable>(),
    )?;
    module.add("ChemistryParse", module.py().get_type::<ChemistryParse>())?;
    module.add("ChemistryCodec", module.py().get_type::<ChemistryCodec>())?;
    module.add(
        "ChemistryBoundary",
        module.py().get_type::<ChemistryBoundary>(),
    )?;
    module.add_class::<PySmilesPoint2V1>()?;
    module.add_class::<PySmilesAtomChiralityV1>()?;
    module.add_class::<PySmilesBondOrderV1>()?;
    module.add_class::<PySmilesBondStereoV1>()?;
    module.add_class::<PySmilesBondDirectionV1>()?;
    module.add_class::<PyMolblockVersionV1>()?;
    module.add_class::<PyInchiModeV1>()?;
    module.add_class::<PySmilesAtomV1>()?;
    module.add_class::<PySmilesBondV1>()?;
    module.add_class::<PySmilesMoleculeV1>()?;
    module.add_class::<PySdfPropertyV1>()?;
    module.add_class::<PySdfRecordV1>()?;
    module.add_class::<PyImportedSdfRecordV1>()?;
    module.add_function(wrap_pyfunction!(parse_smiles, module)?)?;
    module.add_function(wrap_pyfunction!(molblock_to_molecule, module)?)?;
    module.add_function(wrap_pyfunction!(parse_inchi, module)?)?;
    module.add_function(wrap_pyfunction!(molecule_to_smarts, module)?)?;
    module.add_function(wrap_pyfunction!(molecule_to_molblock, module)?)?;
    module.add_function(wrap_pyfunction!(molecule_to_inchi, module)?)?;
    module.add_function(wrap_pyfunction!(inchi_to_inchi_key, module)?)?;
    module.add_function(wrap_pyfunction!(prepare_sdf_record, module)?)?;
    module.add_function(wrap_pyfunction!(records_to_sdf, module)?)?;
    module.add_function(wrap_pyfunction!(sdf_to_records, module)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ferrum_chemistry::ChemistryError as RustChemistryError;
    use std::path::Path;

    #[test]
    fn loader_failures_are_redacted_at_the_python_boundary() {
        Python::initialize();
        Python::attach(|py| {
            let hostile_detail =
                "/private/ferrum/.dylibs/libferrum_chem.dylib: native loader detail";
            let error = map_load_error(
                py,
                "parse_smiles",
                Path::new(hostile_detail),
                RustChemistryError::NativeBoundary {
                    reason: hostile_detail.to_owned(),
                },
            )
            .expect("loader error maps to a public exception");
            let value = error.value(py);
            let reason: String = value
                .getattr("reason")
                .expect("reason is public")
                .extract()
                .expect("reason is text");
            let category: String = value
                .getattr("category")
                .expect("category is public")
                .extract()
                .expect("category is text");
            let recovery: String = value
                .getattr("recovery")
                .expect("recovery is public")
                .extract()
                .expect("recovery is text");

            assert_eq!(reason, "Ferrum chemistry runtime is unavailable");
            assert_eq!(category, "chemistry_unavailable");
            assert_eq!(recovery, "verify_ferrum_installation");
            for public_text in [error.to_string(), reason] {
                assert!(!public_text.contains(hostile_detail));
                assert!(!public_text.contains(".dylibs"));
                assert!(!public_text.contains("libferrum_chem"));
            }
        });
    }

    #[test]
    fn packaged_native_boundary_failures_are_redacted_at_the_python_boundary() {
        Python::initialize();
        Python::attach(|py| {
            let hostile_detail =
                "/private/ferrum/.dylibs/libferrum_chem.dylib: adapter dlopen failed";
            let error = map_packaged_operation_error(
                py,
                "molecule_to_inchi",
                Path::new(hostile_detail),
                RustChemistryError::NativeBoundary {
                    reason: hostile_detail.to_owned(),
                },
            )
            .expect("packaged operation error maps to a public exception");
            let value = error.value(py);
            let reason: String = value
                .getattr("reason")
                .expect("reason is public")
                .extract()
                .expect("reason is text");
            let category: String = value
                .getattr("category")
                .expect("category is public")
                .extract()
                .expect("category is text");
            let recovery: String = value
                .getattr("recovery")
                .expect("recovery is public")
                .extract()
                .expect("recovery is text");
            let operation: String = value
                .getattr("operation")
                .expect("operation is public")
                .extract()
                .expect("operation is text");

            assert!(value.is_instance_of::<ChemistryUnavailable>());
            assert_eq!(reason, "Ferrum chemistry runtime is unavailable");
            assert_eq!(category, "chemistry_unavailable");
            assert_eq!(recovery, "verify_ferrum_installation");
            assert_eq!(operation, "molecule_to_inchi");
            for public_text in [error.to_string(), reason, category, recovery, operation] {
                for sensitive in [
                    hostile_detail,
                    ".dylibs",
                    "libferrum_chem",
                    "adapter",
                    "dlopen",
                ] {
                    assert!(!public_text.contains(sensitive));
                }
            }
        });
    }

    #[test]
    fn direct_chemistry_mapping_closes_every_native_adapter_failure_kind() {
        Python::initialize();
        Python::attach(|py| {
            let hostile_detail =
                "/private/ferrum/.dylibs/libferrum_chem.dylib: adapter dlopen failed";
            let failures = [
                RustChemistryError::NativeBoundary {
                    reason: hostile_detail.to_owned(),
                },
                RustChemistryError::MalformedNativeResponse {
                    reason: hostile_detail.to_owned(),
                },
                RustChemistryError::TruncatedNativeResponse,
                RustChemistryError::TrailingNativeResponse,
                RustChemistryError::NativeRejected {
                    status: 17,
                    reason: hostile_detail.to_owned(),
                },
                RustChemistryError::UnsupportedNativeRequest {
                    reason: hostile_detail.to_owned(),
                },
            ];

            for failure in failures {
                let error = map_chemistry_error(py, failure)
                    .expect("native adapter error maps to a closed public exception");
                let value = error.value(py);
                let reason: String = value
                    .getattr("reason")
                    .expect("reason is public")
                    .extract()
                    .expect("reason is text");
                let category: String = value
                    .getattr("category")
                    .expect("category is public")
                    .extract()
                    .expect("category is text");
                let recovery: String = value
                    .getattr("recovery")
                    .expect("recovery is public")
                    .extract()
                    .expect("recovery is text");

                assert!(value.is_instance_of::<ChemistryUnavailable>());
                assert_eq!(reason, "Ferrum chemistry runtime is unavailable");
                assert_eq!(category, "chemistry_unavailable");
                assert_eq!(recovery, "verify_ferrum_installation");
                for public_text in [error.to_string(), reason, category, recovery] {
                    for sensitive in [
                        hostile_detail,
                        ".dylibs",
                        "libferrum_chem",
                        "adapter",
                        "dlopen",
                    ] {
                        assert!(!public_text.contains(sensitive));
                    }
                }
            }
        });
    }
}
