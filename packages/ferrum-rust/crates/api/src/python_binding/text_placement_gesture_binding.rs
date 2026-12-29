//! PyO3 boundary for opaque standalone Text placement.

use super::binding::{PyDocumentSession, PySessionOperationResult};
use super::presentation_creation_gesture_binding::digest;
use super::presentation_text_render_binding::PyDocumentTextRenderV1;
use super::render_binding::{PyRenderPaintV3, paint_from};
use super::text_properties_binding::PyAuthoredTextRun;
use ferrum_document::{
    DocumentFenceV1, PendingTextPlacement, PresentationGesturePoint2V1, Rgb24V1,
    TextPlacementContent, TextPlacementError as NativeTextPlacementError, TextPlacementGesture,
};
use pyo3::create_exception;
use pyo3::prelude::*;
use pyo3::types::PyTuple;

create_exception!(
    ferrum_chem,
    TextPlacementError,
    super::binding::DocumentError
);
#[pyclass(
    frozen,
    eq,
    hash,
    module = "ferrum_chem",
    name = "TextPlacementErrorCategory",
    rename_all = "snake_case"
)]
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum PyTextPlacementErrorCategory {
    StaleSnapshot,
    ForeignSession,
    MismatchedPreview,
    Consumed,
    InvalidAnchor,
    BlankContent,
    UnsupportedStyle,
    InvalidFontOverride,
    UnrenderableStandard,
    RenderPreparation,
    SessionConflict,
}
#[pyclass(
    frozen,
    eq,
    hash,
    module = "ferrum_chem",
    name = "TextPlacementRecovery",
    rename_all = "snake_case"
)]
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum PyTextPlacementRecovery {
    RestartTool,
    ChooseAnotherLocation,
    CorrectText,
    RepairDrawingStandard,
    RecoverCanvas,
    RefreshThenRetry,
}
#[pyclass(unsendable, module = "ferrum_chem", name = "TextPlacementGesture")]
pub(crate) struct PyTextPlacementGesture {
    gesture: TextPlacementGesture,
}
#[pyclass(unsendable, module = "ferrum_chem", name = "TextPlacementPreviewV1")]
pub(crate) struct PyTextPlacementPreviewV1 {
    preview: PendingTextPlacement,
    #[pyo3(get)]
    overlay: PyDocumentTextRenderV1,
}
#[pyclass(frozen, module = "ferrum_chem", name = "TextPlacementDefaults")]
pub(crate) struct PyTextPlacementDefaults {
    runs: Vec<PyAuthoredTextRun>,
    #[pyo3(get)]
    font_size: f64,
    #[pyo3(get)]
    paint: PyRenderPaintV3,
    #[pyo3(get)]
    bold_supported: bool,
    #[pyo3(get)]
    italic_supported: bool,
    #[pyo3(get)]
    font_family_supported: bool,
}
#[pymethods]
impl PyTextPlacementDefaults {
    #[getter]
    fn runs(&self, py: Python<'_>) -> PyResult<Py<PyTuple>> {
        Ok(PyTuple::new(py, self.runs.iter().cloned())?.unbind())
    }
}
#[pyclass(frozen, module = "ferrum_chem", name = "TextPlacementCommitV1")]
pub(crate) struct PyTextPlacementCommitV1 {
    #[pyo3(get)]
    document_object_id: String,
    #[pyo3(get)]
    result: PySessionOperationResult,
}

#[pymethods]
impl PyDocumentSession {
    fn begin_text_placement_gesture(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        expected_digest_hex: String,
        x: f64,
        y: f64,
    ) -> PyResult<PyTextPlacementGesture> {
        let anchor = PresentationGesturePoint2V1::new(x, y)
            .map_err(|_| text_error(py, NativeTextPlacementError::InvalidAnchor))?;
        self.session
            .begin_text_placement_gesture(
                DocumentFenceV1::new(expected_revision, digest(&expected_digest_hex)?),
                anchor,
            )
            .map(|gesture| PyTextPlacementGesture { gesture })
            .map_err(|error| text_error(py, error))
    }
    fn preview_text_placement_gesture(
        &mut self,
        py: Python<'_>,
        gesture: PyRef<'_, PyTextPlacementGesture>,
        runs: &Bound<'_, PyAny>,
        font_size: Option<u16>,
        color: Option<String>,
    ) -> PyResult<PyTextPlacementPreviewV1> {
        let runs = runs
            .cast::<PyTuple>()?
            .iter()
            .map(|item| {
                item.extract::<PyRef<'_, PyAuthoredTextRun>>()
                    .map(|value| value.run.clone())
                    .map_err(Into::into)
            })
            .collect::<PyResult<Vec<_>>>()?;
        let color = color
            .map(|value| {
                Rgb24V1::new(value)
                    .ok_or_else(|| text_error(py, NativeTextPlacementError::InvalidFontOverride))
            })
            .transpose()?;
        let content = TextPlacementContent::new(runs, font_size, color)
            .map_err(|error| text_error(py, error))?;
        self.session
            .prepare_text_placement_gesture(&gesture.gesture, content)
            .map(|preview| PyTextPlacementPreviewV1 {
                overlay: preview.overlay().into(),
                preview,
            })
            .map_err(|error| text_error(py, error))
    }
    fn text_placement_defaults(
        &mut self,
        py: Python<'_>,
        gesture: PyRef<'_, PyTextPlacementGesture>,
    ) -> PyResult<PyTextPlacementDefaults> {
        let run =
            ferrum_document::AuthoredTextRun::new("Text", Vec::new()).expect("fixed default valid");
        let pending = self.session.prepare_text_placement_gesture(
            &gesture.gesture,
            TextPlacementContent::new(vec![run.clone()], None, None)
                .map_err(|error| text_error(py, error))?,
        );
        pending
            .map(|value| PyTextPlacementDefaults {
                runs: vec![PyAuthoredTextRun { run }],
                font_size: value.overlay().operation().size().get(),
                paint: paint_from(value.overlay().operation().paint()),
                bold_supported: false,
                italic_supported: false,
                font_family_supported: false,
            })
            .map_err(|error| text_error(py, error))
    }
    fn commit_text_placement_gesture(
        &mut self,
        py: Python<'_>,
        gesture: PyRef<'_, PyTextPlacementGesture>,
        mut preview: PyRefMut<'_, PyTextPlacementPreviewV1>,
    ) -> PyResult<PyTextPlacementCommitV1> {
        if !preview.preview.matches(&gesture.gesture) {
            return Err(text_error(py, NativeTextPlacementError::MismatchedPreview));
        }
        self.session
            .commit_text_placement_gesture(&mut preview.preview)
            .map(|value| PyTextPlacementCommitV1 {
                document_object_id: value.document_object_id().as_str().to_owned(),
                result: value.result().clone().into(),
            })
            .map_err(|error| text_error(py, error))
    }
}
fn text_error(py: Python<'_>, error: NativeTextPlacementError) -> PyErr {
    let category = match error.category() {
        ferrum_document::TextPlacementErrorCategory::StaleSnapshot => {
            PyTextPlacementErrorCategory::StaleSnapshot
        }
        ferrum_document::TextPlacementErrorCategory::ForeignSession => {
            PyTextPlacementErrorCategory::ForeignSession
        }
        ferrum_document::TextPlacementErrorCategory::MismatchedPreview => {
            PyTextPlacementErrorCategory::MismatchedPreview
        }
        ferrum_document::TextPlacementErrorCategory::Consumed => {
            PyTextPlacementErrorCategory::Consumed
        }
        ferrum_document::TextPlacementErrorCategory::InvalidAnchor => {
            PyTextPlacementErrorCategory::InvalidAnchor
        }
        ferrum_document::TextPlacementErrorCategory::BlankContent => {
            PyTextPlacementErrorCategory::BlankContent
        }
        ferrum_document::TextPlacementErrorCategory::UnsupportedStyle => {
            PyTextPlacementErrorCategory::UnsupportedStyle
        }
        ferrum_document::TextPlacementErrorCategory::InvalidFontOverride => {
            PyTextPlacementErrorCategory::InvalidFontOverride
        }
        ferrum_document::TextPlacementErrorCategory::UnrenderableStandard => {
            PyTextPlacementErrorCategory::UnrenderableStandard
        }
        ferrum_document::TextPlacementErrorCategory::RenderPreparation => {
            PyTextPlacementErrorCategory::RenderPreparation
        }
        ferrum_document::TextPlacementErrorCategory::SessionConflict => {
            PyTextPlacementErrorCategory::SessionConflict
        }
    };
    let recovery = match error.recovery() {
        ferrum_document::TextPlacementRecovery::RestartTool => PyTextPlacementRecovery::RestartTool,
        ferrum_document::TextPlacementRecovery::ChooseAnotherLocation => {
            PyTextPlacementRecovery::ChooseAnotherLocation
        }
        ferrum_document::TextPlacementRecovery::CorrectText => PyTextPlacementRecovery::CorrectText,
        ferrum_document::TextPlacementRecovery::RepairDrawingStandard => {
            PyTextPlacementRecovery::RepairDrawingStandard
        }
        ferrum_document::TextPlacementRecovery::RecoverCanvas => {
            PyTextPlacementRecovery::RecoverCanvas
        }
        ferrum_document::TextPlacementRecovery::RefreshThenRetry => {
            PyTextPlacementRecovery::RefreshThenRetry
        }
    };
    let exception = TextPlacementError::new_err(error.to_string());
    let value = exception.value(py);
    value
        .setattr("category", Py::new(py, category).expect("enum allocates"))
        .expect("category attaches");
    value
        .setattr("recovery", Py::new(py, recovery).expect("enum allocates"))
        .expect("recovery attaches");
    exception
}
pub(crate) fn initialize(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add(
        "TextPlacementError",
        module.py().get_type::<TextPlacementError>(),
    )?;
    module.add_class::<PyTextPlacementErrorCategory>()?;
    module.add_class::<PyTextPlacementRecovery>()?;
    module.add_class::<PyTextPlacementGesture>()?;
    module.add_class::<PyTextPlacementPreviewV1>()?;
    module.add_class::<PyTextPlacementDefaults>()?;
    module.add_class::<PyTextPlacementCommitV1>()
}
