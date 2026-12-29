//! Opaque PyO3 transport for renderer-preflighted quadratic terminal arrows.

use ferrum_document::{CurvedTerminalArrowKind, DocumentFenceV1, PresentationGesturePoint2V1};
use ferrum_document_render::{
    CurvedTerminalArrowGesture, CurvedTerminalArrowGestureCategory,
    CurvedTerminalArrowGestureError as NativeGestureError, CurvedTerminalArrowGestureRecovery,
    CurvedTerminalArrowPreview, begin_curved_terminal_arrow_gesture,
    preview_curved_terminal_arrow_gesture, resolve_curved_terminal_arrow_gesture,
};
use pyo3::create_exception;
use pyo3::prelude::*;

use super::binding::PyDocumentSession;
use super::presentation_creation_gesture_binding::{PyPresentationPreviewRenderPlanV1, digest};

#[pyclass(
    frozen,
    eq,
    hash,
    module = "ferrum_chem",
    name = "CurvedTerminalArrowKind",
    rename_all = "snake_case"
)]
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum PyCurvedTerminalArrowKind {
    Electron,
    Retro,
    Normal,
}

create_exception!(
    ferrum_chem,
    CurvedTerminalArrowGestureError,
    super::binding::DocumentError
);

#[pyclass(
    frozen,
    eq,
    hash,
    module = "ferrum_chem",
    name = "CurvedTerminalArrowGestureCategory",
    rename_all = "snake_case"
)]
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum PyCurvedTerminalArrowGestureCategory {
    ForeignSession,
    StaleSnapshot,
    MismatchedPreview,
    Consumed,
    InvalidPoint,
    CollapsedSpan,
    ControlTooNearChord,
    ExceedsGeometryLimit,
    RenderPreparation,
    SessionConflict,
}

#[pyclass(
    frozen,
    eq,
    hash,
    module = "ferrum_chem",
    name = "CurvedTerminalArrowGestureRecovery",
    rename_all = "snake_case"
)]
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum PyCurvedTerminalArrowGestureRecovery {
    RefreshAndRestart,
    ChangeGeometry,
    DocumentUnchanged,
}

#[pyclass(
    unsendable,
    module = "ferrum_chem",
    name = "CurvedTerminalArrowGesture"
)]
pub(crate) struct PyCurvedTerminalArrowGesture {
    gesture: Option<CurvedTerminalArrowGesture>,
}

#[pyclass(
    unsendable,
    module = "ferrum_chem",
    name = "CurvedTerminalArrowPreview"
)]
pub(crate) struct PyCurvedTerminalArrowPreview {
    preview: CurvedTerminalArrowPreview,
    #[pyo3(get)]
    plan: PyPresentationPreviewRenderPlanV1,
}

#[pymethods]
impl PyDocumentSession {
    #[allow(clippy::too_many_arguments)]
    fn begin_curved_terminal_arrow_gesture(
        &self,
        py: Python<'_>,
        expected_revision: u64,
        expected_digest_hex: String,
        start_x: f64,
        start_y: f64,
        control_x: f64,
        control_y: f64,
        kind: PyRef<'_, PyCurvedTerminalArrowKind>,
    ) -> PyResult<PyCurvedTerminalArrowGesture> {
        let fence = DocumentFenceV1::new(expected_revision, digest(&expected_digest_hex)?);
        let start = point(start_x, start_y, py)?;
        let control = point(control_x, control_y, py)?;
        let kind = match *kind {
            PyCurvedTerminalArrowKind::Electron => CurvedTerminalArrowKind::Electron,
            PyCurvedTerminalArrowKind::Retro => CurvedTerminalArrowKind::Retro,
            PyCurvedTerminalArrowKind::Normal => CurvedTerminalArrowKind::Normal,
        };
        begin_curved_terminal_arrow_gesture(&self.session, fence, start, control, kind)
            .map(|gesture| PyCurvedTerminalArrowGesture {
                gesture: Some(gesture),
            })
            .map_err(|error| terminal_error(py, error))
    }

    fn preview_curved_terminal_arrow_gesture(
        &self,
        py: Python<'_>,
        gesture: PyRef<'_, PyCurvedTerminalArrowGesture>,
        end_x: f64,
        end_y: f64,
    ) -> PyResult<PyCurvedTerminalArrowPreview> {
        preview_curved_terminal_arrow_gesture(
            &self.session,
            gesture
                .gesture
                .as_ref()
                .ok_or_else(|| terminal_error(py, NativeGestureError::Consumed))?,
            point(end_x, end_y, py)?,
        )
        .map(|preview| PyCurvedTerminalArrowPreview {
            plan: preview.plan().into(),
            preview,
        })
        .map_err(|error| terminal_error(py, error))
    }

    fn resolve_curved_terminal_arrow_gesture(
        &self,
        py: Python<'_>,
        mut gesture: PyRefMut<'_, PyCurvedTerminalArrowGesture>,
        preview: PyRef<'_, PyCurvedTerminalArrowPreview>,
    ) -> PyResult<super::prepared_transition_binding::PySessionOperationTransitionRequest> {
        resolve_curved_terminal_arrow_gesture(
            &self.session,
            gesture
                .gesture
                .take()
                .ok_or_else(|| terminal_error(py, NativeGestureError::Consumed))?,
            preview.preview.clone(),
        )
        .map(super::prepared_transition_binding::PySessionOperationTransitionRequest::from_request)
        .map_err(|error| terminal_error(py, error))
    }
}

fn point(x: f64, y: f64, py: Python<'_>) -> PyResult<PresentationGesturePoint2V1> {
    PresentationGesturePoint2V1::new(x, y)
        .map_err(|_| terminal_error(py, NativeGestureError::InvalidPoint))
}

fn terminal_error(py: Python<'_>, error: NativeGestureError) -> PyErr {
    let category = match error.category() {
        CurvedTerminalArrowGestureCategory::ForeignSession => {
            PyCurvedTerminalArrowGestureCategory::ForeignSession
        }
        CurvedTerminalArrowGestureCategory::StaleSnapshot => {
            PyCurvedTerminalArrowGestureCategory::StaleSnapshot
        }
        CurvedTerminalArrowGestureCategory::MismatchedPreview => {
            PyCurvedTerminalArrowGestureCategory::MismatchedPreview
        }
        CurvedTerminalArrowGestureCategory::Consumed => {
            PyCurvedTerminalArrowGestureCategory::Consumed
        }
        CurvedTerminalArrowGestureCategory::InvalidPoint => {
            PyCurvedTerminalArrowGestureCategory::InvalidPoint
        }
        CurvedTerminalArrowGestureCategory::CollapsedSpan => {
            PyCurvedTerminalArrowGestureCategory::CollapsedSpan
        }
        CurvedTerminalArrowGestureCategory::ControlTooNearChord => {
            PyCurvedTerminalArrowGestureCategory::ControlTooNearChord
        }
        CurvedTerminalArrowGestureCategory::ExceedsGeometryLimit => {
            PyCurvedTerminalArrowGestureCategory::ExceedsGeometryLimit
        }
        CurvedTerminalArrowGestureCategory::RenderPreparation => {
            PyCurvedTerminalArrowGestureCategory::RenderPreparation
        }
        CurvedTerminalArrowGestureCategory::SessionConflict => {
            PyCurvedTerminalArrowGestureCategory::SessionConflict
        }
    };
    let recovery = match error.recovery() {
        CurvedTerminalArrowGestureRecovery::RefreshAndRestart => {
            PyCurvedTerminalArrowGestureRecovery::RefreshAndRestart
        }
        CurvedTerminalArrowGestureRecovery::ChangeGeometry => {
            PyCurvedTerminalArrowGestureRecovery::ChangeGeometry
        }
        CurvedTerminalArrowGestureRecovery::DocumentUnchanged => {
            PyCurvedTerminalArrowGestureRecovery::DocumentUnchanged
        }
    };
    let exception = CurvedTerminalArrowGestureError::new_err(error.to_string());
    let value = exception.value(py);
    value
        .setattr(
            "category",
            Py::new(py, category).expect("category allocates"),
        )
        .expect("category attaches");
    value
        .setattr(
            "recovery",
            Py::new(py, recovery).expect("recovery allocates"),
        )
        .expect("recovery attaches");
    exception
}

pub(crate) fn initialize(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add(
        "CurvedTerminalArrowGestureError",
        module.py().get_type::<CurvedTerminalArrowGestureError>(),
    )?;
    module.add_class::<PyCurvedTerminalArrowKind>()?;
    module.add_class::<PyCurvedTerminalArrowGestureCategory>()?;
    module.add_class::<PyCurvedTerminalArrowGestureRecovery>()?;
    module.add_class::<PyCurvedTerminalArrowGesture>()?;
    module.add_class::<PyCurvedTerminalArrowPreview>()?;
    Ok(())
}
