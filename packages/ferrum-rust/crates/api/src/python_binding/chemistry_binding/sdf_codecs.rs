//! SDF record construction, import, export, and conversion.

use ferrum_chemistry::{ImportedSdfRecord, SdfProperty, SdfRecord, validate_sdf_input};
use pyo3::prelude::*;
use pyo3::types::PyTuple;

use super::molecule_codecs::molecule_to_python;
use super::runtime::{map_chemistry_error, map_packaged_operation_error, packaged_native_engine};
use super::sdf_values::{PyImportedSdfRecordV1, PySdfPropertyV1};
use super::{
    ChemistryBoundary, PYTHON_CHEMISTRY_TEXT_LIMIT, PyMolblockVersionV1, PySdfRecordV1,
    PySmilesMoleculeV1,
};

/// Prepare one exact frozen SDF record without silently omitting properties.
#[pyfunction]
pub(super) fn prepare_sdf_record(
    py: Python<'_>,
    molecule: PyRef<'_, PySmilesMoleculeV1>,
    title: String,
    properties: &Bound<'_, PyTuple>,
) -> PyResult<PySdfRecordV1> {
    let mut rust_properties = Vec::with_capacity(properties.len());
    let mut python_properties = Vec::with_capacity(properties.len());
    for item in properties.iter() {
        if !item.is_exact_instance_of::<PyTuple>() {
            return Err(ChemistryBoundary::new_err(
                "each SDF property must be an exact (name, value) tuple",
            ));
        }
        let (name, value) = item.extract::<(String, String)>()?;
        let property = SdfProperty::new(name.clone(), value.clone())
            .map_err(|error| ChemistryBoundary::new_err(error.to_string()))?;
        rust_properties.push(property);
        python_properties.push(Py::new(py, PySdfPropertyV1 { name, value })?);
    }
    let rust_molecule = molecule.molecule.clone();
    let record = SdfRecord::new(
        rust_molecule.molecule().clone(),
        title.clone(),
        rust_properties,
    )
    .map_err(|error| ChemistryBoundary::new_err(error.to_string()))?;
    let python_molecule = Py::new(py, molecule_to_python(py, rust_molecule)?)?;
    Ok(PySdfRecordV1 {
        record,
        molecule: python_molecule,
        title,
        properties: PyTuple::new(py, python_properties)?.unbind(),
    })
}

/// Export exact frozen records through the packaged native RDKit SD writer.
#[pyfunction]
pub(super) fn records_to_sdf(
    py: Python<'_>,
    records: &Bound<'_, PyTuple>,
    version: PyRef<'_, PyMolblockVersionV1>,
) -> PyResult<String> {
    let mut rust_records = Vec::with_capacity(records.len());
    for item in records.iter() {
        if !item.is_exact_instance_of::<PySdfRecordV1>() {
            return Err(ChemistryBoundary::new_err(
                "SDF records must be exact ferrum_chem.SdfRecordV1 values",
            ));
        }
        rust_records.push(item.extract::<PyRef<'_, PySdfRecordV1>>()?.record.clone());
    }
    let (engine, library_path) = packaged_native_engine(py, "records_to_sdf")?;
    match engine.records_to_sdf(
        &rust_records,
        version.into_rust(),
        PYTHON_CHEMISTRY_TEXT_LIMIT,
    ) {
        Ok(sdf) => Ok(sdf),
        Err(error) => Err(map_packaged_operation_error(
            py,
            "records_to_sdf",
            &library_path,
            error,
        )?),
    }
}

/// Import bounded UTF-8 SDF through the packaged native RDKit supplier.
///
/// All molecule, title, and property values are copied before the foreign
/// response buffer is released. Repeated property names remain separate
/// ordered entries.
#[pyfunction]
pub(super) fn sdf_to_records(py: Python<'_>, input: String) -> PyResult<Py<PyTuple>> {
    if let Err(error) = validate_sdf_input(&input) {
        return Err(map_chemistry_error(py, error)?);
    }
    let (engine, library_path) = packaged_native_engine(py, "sdf_to_records")?;
    let records = match engine.sdf_to_records(&input) {
        Ok(records) => records,
        Err(error) => {
            return Err(map_packaged_operation_error(
                py,
                "sdf_to_records",
                &library_path,
                error,
            )?);
        }
    };
    let records = records
        .into_iter()
        .map(|record| imported_sdf_record_to_python(py, record))
        .collect::<PyResult<Vec<_>>>()?;
    Ok(PyTuple::new(py, records)?.unbind())
}

fn imported_sdf_record_to_python(
    py: Python<'_>,
    record: ImportedSdfRecord,
) -> PyResult<PyImportedSdfRecordV1> {
    let molecule = Py::new(py, molecule_to_python(py, record.molecule().clone())?)?;
    let properties = record
        .properties()
        .iter()
        .map(|property| {
            Py::new(
                py,
                PySdfPropertyV1 {
                    name: property.name().to_owned(),
                    value: property.value().to_owned(),
                },
            )
        })
        .collect::<PyResult<Vec<_>>>()?;
    Ok(PyImportedSdfRecordV1 {
        molecule,
        title: record.title().to_owned(),
        properties: PyTuple::new(py, properties)?.unbind(),
    })
}
