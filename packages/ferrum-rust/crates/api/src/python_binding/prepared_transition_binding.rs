//! Python transport for the generic prepared session-transition lifecycle.
//!
//! A prepared transition is an opaque, one-use document receipt. Python may
//! copy its presentation before redemption, then commit it only through the
//! owning document session's generic commit operation.

use super::binding::{
    PreparedOperationConsumedError, PreparedOperationForeignSessionError,
    PreparedOperationProvisionalCapabilityError, PreparedOperationRendererAdmissionError,
    PreparedOperationStaleSnapshotError, PyDocumentSession, PySessionOperationResult,
    document_result,
};
use super::render_binding::{PyRenderOperationV3, PyRenderPointV1, operation_from};
use ferrum_document::{
    AdmittedSessionTransitionRefusal, PreparedSessionTransition,
    PreparedSessionTransitionPresentation, PreparedSessionTransitionPresentationRefusal,
    SessionOperationTransitionRequest,
};
use ferrum_render::{
    BatchSpace, DocumentPrecommitOverlayV1, DocumentPrecommitPaintPrimitiveV1, RenderDisplayLayerV1,
};
use pyo3::prelude::*;
use pyo3::types::PyTuple;

/// Opaque one-use generic document transition prepared by the renderer.
#[pyclass(unsendable, module = "ferrum_chem", name = "PreparedSessionTransition")]
pub(crate) struct PyPreparedSessionTransition {
    pub(crate) transition: PreparedSessionTransition,
}

/// Opaque one-use generic input consumed by session-transition preparation.
#[pyclass(
    unsendable,
    module = "ferrum_chem",
    name = "SessionOperationTransitionRequest"
)]
pub(crate) struct PySessionOperationTransitionRequest {
    request: Option<SessionOperationTransitionRequest>,
}

impl PySessionOperationTransitionRequest {
    pub(crate) const fn from_request(request: SessionOperationTransitionRequest) -> Self {
        Self {
            request: Some(request),
        }
    }

    fn take_for_preparation(&mut self) -> PyResult<SessionOperationTransitionRequest> {
        self.request.take().ok_or_else(|| {
            PreparedOperationConsumedError::new_err(
                "session operation transition request was already transferred to preparation",
            )
        })
    }
}

impl PyPreparedSessionTransition {
    pub(crate) const fn from_transition(transition: PreparedSessionTransition) -> Self {
        Self { transition }
    }
}

#[pymethods]
impl PyPreparedSessionTransition {
    /// Copy immutable presentation facts without redeeming this receipt.
    fn presentation(&self, py: Python<'_>) -> PyResult<PyPreparedSessionTransitionPresentation> {
        self.transition
            .presentation()
            .map(|presentation| presentation_from(py, presentation))
            .map_err(presentation_refusal_error)?
    }
}

/// Immutable display facts copied from a live generic prepared transition.
#[pyclass(
    frozen,
    module = "ferrum_chem",
    name = "PreparedSessionTransitionPresentation"
)]
pub(crate) struct PyPreparedSessionTransitionPresentation {
    #[pyo3(get)]
    precommit_overlay: Option<PyDocumentPrecommitOverlayV1>,
}

/// Renderer-owned, identifier-free paint subset for one prepared transition.
#[pyclass(frozen, module = "ferrum_chem", name = "DocumentPrecommitOverlayV1")]
#[derive(Clone)]
pub(crate) struct PyDocumentPrecommitOverlayV1 {
    primitives: Vec<PyDocumentPrecommitPaintPrimitiveV1>,
}

#[pymethods]
impl PyDocumentPrecommitOverlayV1 {
    #[getter]
    fn primitives(&self, py: Python<'_>) -> PyResult<Py<PyTuple>> {
        Ok(PyTuple::new(py, self.primitives.iter().cloned())?.unbind())
    }
}

/// Coordinate context for one precommit paint primitive.
#[pyclass(
    frozen,
    module = "ferrum_chem",
    name = "DocumentPrecommitOverlayCoordinateSpaceV1"
)]
#[derive(Clone)]
pub(crate) struct PyDocumentPrecommitOverlayCoordinateSpaceV1 {
    #[pyo3(get)]
    kind: String,
    #[pyo3(get)]
    anchor: Option<PyRenderPointV1>,
}

/// One ordered, immutable renderer-owned precommit paint primitive.
#[pyclass(
    frozen,
    module = "ferrum_chem",
    name = "DocumentPrecommitPaintPrimitiveV1"
)]
#[derive(Clone)]
pub(crate) struct PyDocumentPrecommitPaintPrimitiveV1 {
    #[pyo3(get)]
    coordinate_space: PyDocumentPrecommitOverlayCoordinateSpaceV1,
    #[pyo3(get)]
    display_layer: String,
    #[pyo3(get)]
    operation: PyRenderOperationV3,
}

#[pymethods]
impl PyDocumentSession {
    /// Prepare one opaque generic transition request without changing the session.
    fn prepare_session_operation_transition(
        &mut self,
        py: Python<'_>,
        mut request: PyRefMut<'_, PySessionOperationTransitionRequest>,
    ) -> PyResult<PyPreparedSessionTransition> {
        let request = request.take_for_preparation()?;
        document_result(
            py,
            self.session.prepare_session_operation_transition(request),
        )
        .map(PyPreparedSessionTransition::from_transition)
    }

    /// Commit one renderer-admitted transition through the generic authority.
    fn commit_session_operation_transition(
        &mut self,
        mut prepared: PyRefMut<'_, PyPreparedSessionTransition>,
    ) -> PyResult<PySessionOperationResult> {
        self.session
            .commit_session_operation_transition(&mut prepared.transition)
            .map(Into::into)
            .map_err(commit_refusal_error)
    }
}

pub(crate) fn presentation_from(
    py: Python<'_>,
    presentation: PreparedSessionTransitionPresentation,
) -> PyResult<PyPreparedSessionTransitionPresentation> {
    let precommit_overlay = presentation
        .precommit_overlay()
        .map(|overlay| overlay_from(py, overlay))
        .transpose()?;
    Ok(PyPreparedSessionTransitionPresentation { precommit_overlay })
}

pub(crate) fn overlay_from(
    py: Python<'_>,
    overlay: &DocumentPrecommitOverlayV1,
) -> PyResult<PyDocumentPrecommitOverlayV1> {
    let primitives = overlay
        .primitives()
        .iter()
        .map(|primitive| paint_primitive_from(py, primitive))
        .collect::<PyResult<_>>()?;
    Ok(PyDocumentPrecommitOverlayV1 { primitives })
}

fn paint_primitive_from(
    py: Python<'_>,
    primitive: &DocumentPrecommitPaintPrimitiveV1,
) -> PyResult<PyDocumentPrecommitPaintPrimitiveV1> {
    let coordinate_space = match primitive.coordinate_space() {
        BatchSpace::AtomLocal { anchor } => PyDocumentPrecommitOverlayCoordinateSpaceV1 {
            kind: "atom_local".to_owned(),
            anchor: Some((*anchor).into()),
        },
        BatchSpace::Scene => PyDocumentPrecommitOverlayCoordinateSpaceV1 {
            kind: "scene".to_owned(),
            anchor: None,
        },
    };
    let display_layer = match primitive.display_layer() {
        RenderDisplayLayerV1::Ordinary => "ordinary".to_owned(),
        RenderDisplayLayerV1::HaworthFrontStroke => "haworth_front_stroke".to_owned(),
        RenderDisplayLayerV1::HaworthFrontWedge => "haworth_front_wedge".to_owned(),
    };
    Ok(PyDocumentPrecommitPaintPrimitiveV1 {
        coordinate_space,
        display_layer,
        operation: operation_from(py, primitive.operation())?,
    })
}

fn presentation_refusal_error(error: PreparedSessionTransitionPresentationRefusal) -> PyErr {
    match error {
        PreparedSessionTransitionPresentationRefusal::Consumed => {
            PreparedOperationConsumedError::new_err(
                "prepared session transition was already consumed",
            )
        }
    }
}

fn commit_refusal_error(error: AdmittedSessionTransitionRefusal) -> PyErr {
    match error {
        AdmittedSessionTransitionRefusal::ForeignSession => {
            PreparedOperationForeignSessionError::new_err(
                "prepared session transition belongs to another session",
            )
        }
        AdmittedSessionTransitionRefusal::Consumed => PreparedOperationConsumedError::new_err(
            "prepared session transition was already consumed",
        ),
        AdmittedSessionTransitionRefusal::StaleSnapshot => {
            PreparedOperationStaleSnapshotError::new_err(
                "prepared session transition no longer matches the current document",
            )
        }
        AdmittedSessionTransitionRefusal::RendererAdmission => {
            PreparedOperationRendererAdmissionError::new_err(
                "prepared session transition is no longer accepted by the renderer",
            )
        }
        AdmittedSessionTransitionRefusal::ProvisionalCapability => {
            PreparedOperationProvisionalCapabilityError::new_err(
                "prepared session transition no longer has its provisional authorization",
            )
        }
    }
}

pub(crate) fn initialize(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<PySessionOperationTransitionRequest>()?;
    module.add_class::<PyPreparedSessionTransition>()?;
    module.add_class::<PyPreparedSessionTransitionPresentation>()?;
    module.add_class::<PyDocumentPrecommitOverlayV1>()?;
    module.add_class::<PyDocumentPrecommitOverlayCoordinateSpaceV1>()?;
    module.add_class::<PyDocumentPrecommitPaintPrimitiveV1>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_closed_transition_refusal_maps_to_its_typed_python_exception() {
        Python::initialize();
        Python::attach(|py| {
            assert!(
                commit_refusal_error(AdmittedSessionTransitionRefusal::ForeignSession)
                    .is_instance_of::<PreparedOperationForeignSessionError>(py)
            );
            assert!(
                commit_refusal_error(AdmittedSessionTransitionRefusal::Consumed)
                    .is_instance_of::<PreparedOperationConsumedError>(py)
            );
            assert!(
                commit_refusal_error(AdmittedSessionTransitionRefusal::StaleSnapshot)
                    .is_instance_of::<PreparedOperationStaleSnapshotError>(py)
            );
            assert!(
                commit_refusal_error(AdmittedSessionTransitionRefusal::RendererAdmission)
                    .is_instance_of::<PreparedOperationRendererAdmissionError>(py)
            );
            assert!(
                commit_refusal_error(AdmittedSessionTransitionRefusal::ProvisionalCapability)
                    .is_instance_of::<PreparedOperationProvisionalCapabilityError>(py)
            );
        });
    }
}
