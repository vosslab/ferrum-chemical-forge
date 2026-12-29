use ferrum_document::{
    AtomCreatedOutcome, BondCreatedOutcome, CreatedPresentationRootKind,
    CreatedPresentationRootOutcome, DirectBondOperationOutcome,
    DocumentCompactGroupMaterializationResultV1, DocumentMoleculeHydrogenMaterializationResultV1,
    InterchangeRecordBatchInsertedOutcome, MoleculeInsertedOutcome, ReactionCreatedOutcome,
    ReactionDefinitionDeletedOutcome, ReactionMembershipReplacedOutcome, SessionOperationOutcome,
    SessionOperationResult,
};
use pyo3::prelude::*;
use pyo3::types::PyTuple;

use super::projection_binding::PySessionDocumentObservationV1;

/// Immutable result of one accepted document mutation or history transition.
///
/// `observation` owns the one authoritative post-operation snapshot and projection.
#[pyclass(frozen, name = "SessionOperationResult")]
#[derive(Clone)]
pub(crate) struct PySessionOperationResult {
    #[pyo3(get)]
    observation: PySessionDocumentObservationV1,
    outcome: SessionOperationOutcome,
}

impl From<SessionOperationResult> for PySessionOperationResult {
    fn from(result: SessionOperationResult) -> Self {
        Self {
            observation: result.observation().clone().into(),
            outcome: result.outcome().clone(),
        }
    }
}

#[pymethods]
impl PySessionOperationResult {
    /// The operation-specific result, or None for an ordinary edit or history transition.
    #[getter]
    fn outcome(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        Ok(match &self.outcome {
            SessionOperationOutcome::Standard => py.None(),
            SessionOperationOutcome::DirectBond(value) => {
                Py::new(py, PyDirectBondOperationOutcome::from(value))?.into_any()
            }
            SessionOperationOutcome::AtomCreated(value) => {
                Py::new(py, PyAtomCreatedOutcome::from(value))?.into_any()
            }
            SessionOperationOutcome::BondCreated(value) => {
                Py::new(py, PyBondCreatedOutcome::from(value))?.into_any()
            }
            SessionOperationOutcome::MoleculeHydrogensMaterialized(value) => {
                Py::new(py, PyMoleculeHydrogensMaterializedOutcome::from(value))?.into_any()
            }
            SessionOperationOutcome::CompactGroupMaterialized(value) => {
                Py::new(py, PyCompactGroupMaterializedOutcome::from(value))?.into_any()
            }
            SessionOperationOutcome::CatalogMoleculePlacement(value) => {
                Py::new(py, PyCatalogMoleculePlacementOutcome::from(value))?.into_any()
            }
            SessionOperationOutcome::CreatedPresentationRoot(value) => {
                Py::new(py, PyCreatedPresentationRootOutcome::from(value))?.into_any()
            }
            SessionOperationOutcome::ReactionCreated(value) => {
                Py::new(py, PyReactionCreatedOutcome::from(value))?.into_any()
            }
            SessionOperationOutcome::ReactionMembershipReplaced(value) => {
                Py::new(py, PyReactionMembershipReplacedOutcome::from(value))?.into_any()
            }
            SessionOperationOutcome::ReactionDefinitionDeleted(value) => {
                Py::new(py, PyReactionDefinitionDeletedOutcome::from(value))?.into_any()
            }
            SessionOperationOutcome::MoleculeInserted(value) => {
                Py::new(py, PyMoleculeInsertedOutcome::from(value))?.into_any()
            }
            SessionOperationOutcome::InterchangeRecordBatchInserted(value) => {
                Py::new(py, PyInterchangeRecordBatchInsertedOutcome::from(value))?.into_any()
            }
        })
    }
}

/// Durable molecule identity after a catalog placement.
#[pyclass(
    frozen,
    module = "ferrum_chem",
    name = "CatalogMoleculePlacementOutcome"
)]
pub(crate) struct PyCatalogMoleculePlacementOutcome {
    #[pyo3(get)]
    root_identifier: String,
}

impl From<&ferrum_document::CatalogMoleculePlacementOutcome> for PyCatalogMoleculePlacementOutcome {
    fn from(outcome: &ferrum_document::CatalogMoleculePlacementOutcome) -> Self {
        Self {
            root_identifier: outcome.root_identifier().as_str().to_owned(),
        }
    }
}

/// Durable atom identity issued only after generic transition redemption.
#[pyclass(frozen, name = "AtomCreatedOutcome")]
#[derive(Clone)]
pub(crate) struct PyAtomCreatedOutcome {
    #[pyo3(get)]
    atom_identifier: String,
}

impl From<&AtomCreatedOutcome> for PyAtomCreatedOutcome {
    fn from(outcome: &AtomCreatedOutcome) -> Self {
        Self {
            atom_identifier: outcome.atom_identifier().as_str().to_owned(),
        }
    }
}

/// Durable bond identity issued only after generic transition redemption.
#[pyclass(frozen, name = "BondCreatedOutcome")]
#[derive(Clone)]
pub(crate) struct PyBondCreatedOutcome {
    #[pyo3(get)]
    bond_identifier: String,
}

impl From<&BondCreatedOutcome> for PyBondCreatedOutcome {
    fn from(outcome: &BondCreatedOutcome) -> Self {
        Self {
            bond_identifier: outcome.bond_identifier().as_str().to_owned(),
        }
    }
}

/// Durable facts from one committed generic explicit-hydrogen materialization.
#[pyclass(
    frozen,
    module = "ferrum_chem",
    name = "MoleculeHydrogensMaterializedOutcome"
)]
#[derive(Clone)]
pub(crate) struct PyMoleculeHydrogensMaterializedOutcome {
    #[pyo3(get)]
    anchor_atom_identifier: String,
    #[pyo3(get)]
    added_hydrogen_count: usize,
    #[pyo3(get)]
    changed: bool,
}

impl From<&DocumentMoleculeHydrogenMaterializationResultV1>
    for PyMoleculeHydrogensMaterializedOutcome
{
    fn from(outcome: &DocumentMoleculeHydrogenMaterializationResultV1) -> Self {
        Self {
            anchor_atom_identifier: outcome.anchor_atom_id().as_str().to_owned(),
            added_hydrogen_count: outcome.added_hydrogen_count(),
            changed: outcome.changed(),
        }
    }
}

/// Durable identities from one committed compact-group materialization.
#[pyclass(
    frozen,
    module = "ferrum_chem",
    name = "CompactGroupMaterializedOutcome"
)]
#[derive(Clone)]
pub(crate) struct PyCompactGroupMaterializedOutcome {
    #[pyo3(get)]
    molecule_identifier: String,
    #[pyo3(get)]
    compact_group_identifier: String,
    #[pyo3(get)]
    replacement_focus_atom_identifier: String,
}

impl From<&DocumentCompactGroupMaterializationResultV1> for PyCompactGroupMaterializedOutcome {
    fn from(outcome: &DocumentCompactGroupMaterializationResultV1) -> Self {
        Self {
            molecule_identifier: outcome.molecule_id().as_str().to_owned(),
            compact_group_identifier: outcome.compact_group_id().as_str().to_owned(),
            replacement_focus_atom_identifier: outcome.focus_atom_id().as_str().to_owned(),
        }
    }
}

/// Closed semantic class of a committed presentation root.
#[pyclass(
    frozen,
    eq,
    hash,
    module = "ferrum_chem",
    name = "CreatedPresentationRootKind",
    rename_all = "snake_case"
)]
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(crate) enum PyCreatedPresentationRootKind {
    StraightNormalArrow,
    StraightEquilibriumArrow,
    Plus,
    CurvedTerminalArrow,
    CurvedEquilibriumArrow,
    Path,
    Vector,
}

impl From<CreatedPresentationRootKind> for PyCreatedPresentationRootKind {
    fn from(kind: CreatedPresentationRootKind) -> Self {
        match kind {
            CreatedPresentationRootKind::StraightNormalArrow => Self::StraightNormalArrow,
            CreatedPresentationRootKind::StraightEquilibriumArrow => Self::StraightEquilibriumArrow,
            CreatedPresentationRootKind::Plus => Self::Plus,
            CreatedPresentationRootKind::CurvedTerminalArrow => Self::CurvedTerminalArrow,
            CreatedPresentationRootKind::CurvedEquilibriumArrow => Self::CurvedEquilibriumArrow,
            CreatedPresentationRootKind::Path => Self::Path,
            CreatedPresentationRootKind::Vector => Self::Vector,
        }
    }
}

/// Durable root facts issued by one committed generic visual operation.
#[pyclass(
    frozen,
    module = "ferrum_chem",
    name = "CreatedPresentationRootOutcome"
)]
#[derive(Clone)]
pub(crate) struct PyCreatedPresentationRootOutcome {
    #[pyo3(get)]
    document_object_id: String,
    #[pyo3(get)]
    kind: PyCreatedPresentationRootKind,
}

impl From<&CreatedPresentationRootOutcome> for PyCreatedPresentationRootOutcome {
    fn from(outcome: &CreatedPresentationRootOutcome) -> Self {
        Self {
            document_object_id: outcome.root().document_object_id().as_str().to_owned(),
            kind: outcome.kind().into(),
        }
    }
}

/// Durable IDs created only by one committed complete molecule insertion.
#[pyclass(frozen, name = "MoleculeInsertedOutcome")]
#[derive(Clone)]
pub(crate) struct PyMoleculeInsertedOutcome {
    molecule_identifier: String,
    atom_identifiers: Vec<String>,
    bond_identifiers: Vec<String>,
}

impl From<&MoleculeInsertedOutcome> for PyMoleculeInsertedOutcome {
    fn from(outcome: &MoleculeInsertedOutcome) -> Self {
        Self {
            molecule_identifier: outcome.molecule_identifier().as_str().to_owned(),
            atom_identifiers: outcome
                .atom_identifiers()
                .iter()
                .map(|identifier| identifier.as_str().to_owned())
                .collect(),
            bond_identifiers: outcome
                .bond_identifiers()
                .iter()
                .map(|identifier| identifier.as_str().to_owned())
                .collect(),
        }
    }
}

#[pymethods]
impl PyMoleculeInsertedOutcome {
    #[getter]
    fn molecule_identifier(&self) -> String {
        self.molecule_identifier.clone()
    }

    #[getter]
    fn atom_identifiers(&self, py: Python<'_>) -> PyResult<Py<PyTuple>> {
        Ok(PyTuple::new(py, &self.atom_identifiers)?.unbind())
    }

    #[getter]
    fn bond_identifiers(&self, py: Python<'_>) -> PyResult<Py<PyTuple>> {
        Ok(PyTuple::new(py, &self.bond_identifiers)?.unbind())
    }
}

/// Source-ordered committed identity facts for one interchange batch.
#[pyclass(frozen, name = "InterchangeRecordBatchInsertedOutcome")]
#[derive(Clone)]
pub(crate) struct PyInterchangeRecordBatchInsertedOutcome {
    records: Vec<PyMoleculeInsertedOutcome>,
}

impl From<&InterchangeRecordBatchInsertedOutcome> for PyInterchangeRecordBatchInsertedOutcome {
    fn from(outcome: &InterchangeRecordBatchInsertedOutcome) -> Self {
        Self {
            records: outcome.records().iter().map(Into::into).collect(),
        }
    }
}

#[pymethods]
impl PyInterchangeRecordBatchInsertedOutcome {
    #[getter]
    fn records(&self, py: Python<'_>) -> PyResult<Py<PyTuple>> {
        Ok(PyTuple::new(py, self.records.iter().cloned())?.unbind())
    }
}

/// Durable reaction identifier issued only after generic transition redemption.
#[pyclass(frozen, name = "ReactionCreatedOutcome")]
#[derive(Clone)]
pub(crate) struct PyReactionCreatedOutcome {
    #[pyo3(get)]
    reaction_document_object_id: String,
}

impl From<&ReactionCreatedOutcome> for PyReactionCreatedOutcome {
    fn from(outcome: &ReactionCreatedOutcome) -> Self {
        Self {
            reaction_document_object_id: outcome.reaction_document_object_id().as_str().to_owned(),
        }
    }
}

/// Durable reaction identifier after generic membership replacement.
#[pyclass(frozen, name = "ReactionMembershipReplacedOutcome")]
#[derive(Clone)]
pub(crate) struct PyReactionMembershipReplacedOutcome {
    #[pyo3(get)]
    reaction_document_object_id: String,
}

impl From<&ReactionMembershipReplacedOutcome> for PyReactionMembershipReplacedOutcome {
    fn from(outcome: &ReactionMembershipReplacedOutcome) -> Self {
        Self {
            reaction_document_object_id: outcome.reaction_document_object_id().as_str().to_owned(),
        }
    }
}

/// Durable reaction identifier after generic definition deletion.
#[pyclass(frozen, name = "ReactionDefinitionDeletedOutcome")]
#[derive(Clone)]
pub(crate) struct PyReactionDefinitionDeletedOutcome {
    #[pyo3(get)]
    reaction_document_object_id: String,
}

impl From<&ReactionDefinitionDeletedOutcome> for PyReactionDefinitionDeletedOutcome {
    fn from(outcome: &ReactionDefinitionDeletedOutcome) -> Self {
        Self {
            reaction_document_object_id: outcome.reaction_document_object_id().as_str().to_owned(),
        }
    }
}

/// Authoritative post-commit facts for a generic direct-bond outcome.
#[pyclass(frozen, name = "DirectBondOperationOutcome")]
#[derive(Clone)]
pub(crate) struct PyDirectBondOperationOutcome {
    #[pyo3(get)]
    bond_document_object_id: String,
    #[pyo3(get)]
    end_atom_document_object_id: String,
    #[pyo3(get)]
    second_created_atom_document_object_id: Option<String>,
    #[pyo3(get)]
    created_new_atom: bool,
    #[pyo3(get)]
    created_new_molecule: bool,
}

impl From<&DirectBondOperationOutcome> for PyDirectBondOperationOutcome {
    fn from(outcome: &DirectBondOperationOutcome) -> Self {
        Self {
            bond_document_object_id: outcome.bond_document_object_id().as_str().to_owned(),
            end_atom_document_object_id: outcome.end_atom_document_object_id().as_str().to_owned(),
            second_created_atom_document_object_id: outcome
                .second_created_atom_document_object_id()
                .map(|identifier| identifier.as_str().to_owned()),
            created_new_atom: outcome.created_new_atom(),
            created_new_molecule: outcome.created_new_molecule(),
        }
    }
}
