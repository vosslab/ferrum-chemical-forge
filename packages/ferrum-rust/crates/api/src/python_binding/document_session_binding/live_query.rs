use pyo3::prelude::*;

use super::super::document_error_binding::document_result;
use super::PyDocumentSession;

pub(super) fn publish_render_plan(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
) -> PyResult<ferrum_document::DocumentRenderObservationV2> {
    let accepted = document_result(py, session.session.observe(expected_revision))?;
    let observation = session.live_smarts.publish_from_observation(accepted)?;
    let plan =
        match super::super::presentation_render_plan_binding::plan_from_observation(&observation) {
            Ok(plan) => plan,
            Err(error) => {
                session.live_smarts.clear_published_plan();
                session.published_presentation_plan = None;
                return Err(error);
            }
        };
    session.published_presentation_plan = Some(plan);
    Ok(observation)
}

pub(super) fn run(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    query: &Bound<'_, PyAny>,
    max_matches_per_molecule: u32,
    max_total_matches: u32,
) -> PyResult<Py<PyAny>> {
    if let Ok(value) = query.extract::<String>() {
        session.live_smarts.validate_raw_request(
            &session.session,
            &value,
            max_matches_per_molecule,
            max_total_matches,
        )?;
        let engine = super::super::super::staged_extension_native_engine_v1().map_err(|_| {
            super::super::live_document_smarts_query_v1::LiveFailure::Unavailable(
                super::super::live_document_smarts_query_v1::PyLiveDocumentSmartsReasonV1::NativeRuntimeUnavailable,
            )
            .into_pyerr()
        })?;
        return session
            .live_smarts
            .run(
                py,
                &session.session,
                &engine,
                value,
                max_matches_per_molecule,
                max_total_matches,
            )
            .map(|value| value.into_any());
    }
    let selection = query
        .extract::<PyRef<'_, super::super::live_document_smarts_query_v1::PyLiveDocumentSmartsSelectedQuery>>()
        .map_err(|_| {
            super::super::live_document_smarts_query_v1::LiveFailure::Refused(
                super::super::live_document_smarts_query_v1::PyLiveDocumentSmartsReasonV1::SelectedRootEmpty,
            )
            .into_pyerr()
        })?;
    session.live_smarts.prepare_selected_request(
        &session.session,
        &selection,
        max_matches_per_molecule,
        max_total_matches,
    )?;
    let engine = super::super::super::staged_extension_native_engine_v1().map_err(|_| {
        super::super::live_document_smarts_query_v1::LiveFailure::Unavailable(
            super::super::live_document_smarts_query_v1::PyLiveDocumentSmartsReasonV1::NativeRuntimeUnavailable,
        )
        .into_pyerr()
    })?;
    session
        .live_smarts
        .run_selected(
            py,
            &session.session,
            &engine,
            &selection,
            max_matches_per_molecule,
            max_total_matches,
        )
        .map(|value| value.into_any())
}

pub(super) fn capture_selected_query(
    session: &PyDocumentSession,
    py: Python<'_>,
    selection: PyRef<'_, super::super::direct_root_interaction_binding::PySelection>,
) -> PyResult<Py<super::super::live_document_smarts_query_v1::PyLiveDocumentSmartsSelectedQuery>> {
    session
        .live_smarts
        .capture_selected_query(py, &session.session, &selection)
}

pub(super) fn selected_readiness(
    session: &PyDocumentSession,
    py: Python<'_>,
    selection: PyRef<
        '_,
        super::super::live_document_smarts_query_v1::PyLiveDocumentSmartsSelectedQuery,
    >,
) -> PyResult<Py<super::super::live_document_smarts_query_v1::PyLiveDocumentSmartsSelectedReadiness>>
{
    Py::new(
        py,
        session
            .live_smarts
            .selected_readiness(&session.session, &selection),
    )
}

pub(super) fn show(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    receipt: PyRef<'_, super::super::live_document_smarts_query_v1::PyLiveDocumentSmartsReceipt>,
    row_index: usize,
) -> PyResult<Py<super::super::live_document_smarts_query_v1::PyLiveDocumentSmartsPaint>> {
    session
        .live_smarts
        .show(py, &session.session, receipt, row_index)
}

pub(super) fn clear_query(session: &mut PyDocumentSession) {
    session.live_smarts.clear_published_plan();
    session.published_presentation_plan = None;
}

pub(super) fn clear_receipts(session: &mut PyDocumentSession) {
    session.live_smarts.clear_receipts();
}
