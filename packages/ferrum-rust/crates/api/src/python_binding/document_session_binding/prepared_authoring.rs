use ferrum_document::{
    CreateAtomV1, CreateBondV1, Point3V1, SessionOperation, SessionOperationTransitionRequestV1,
    SessionOperationV1, TransitionAuthorizationV1,
};
use pyo3::prelude::*;

use super::super::bracket_binding::{
    PyDocumentBracketBoundsV1, PyDocumentBracketStyleV1, PyPreparedBracketInsertion,
};
use super::super::document_error_binding::{document_object_id, document_result, projection_error};
use super::super::prepared_transition_binding::PySessionOperationTransitionRequestV1;
use super::super::session_operation_result_binding::PySessionOperationResultV1;
use super::{PyDocumentBondPresentationV1, PyDocumentSession, PyPreparedWavyInsertion};

pub(super) fn prepare_create_wavy(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    start_x: f64,
    start_y: f64,
    end_x: f64,
    end_y: f64,
) -> PyResult<PyPreparedWavyInsertion> {
    let start = Point3V1::new(start_x, start_y, 0.0)
        .map_err(|error| projection_error(py, error).expect("projection error construction"))?;
    let end = Point3V1::new(end_x, end_y, 0.0)
        .map_err(|error| projection_error(py, error).expect("projection error construction"))?;
    document_result(
        py,
        session
            .session
            .prepare_create_wavy_v1(expected_revision, start, end),
    )
    .map(|pending| PyPreparedWavyInsertion {
        identifier: pending.identifier().as_str().to_owned(),
        pending,
    })
}

pub(super) fn commit_create_wavy(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    mut prepared: PyRefMut<'_, PyPreparedWavyInsertion>,
) -> PyResult<PySessionOperationResultV1> {
    document_result(
        py,
        session
            .session
            .commit_create_wavy(expected_revision, &mut prepared.pending),
    )
    .map(Into::into)
}

pub(super) fn prepare_create_bracket(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    style: PyRef<'_, PyDocumentBracketStyleV1>,
    bounds: PyRef<'_, PyDocumentBracketBoundsV1>,
) -> PyResult<PyPreparedBracketInsertion> {
    document_result(
        py,
        session.session.prepare_create_bracket_v1(
            expected_revision,
            (*style).into(),
            bounds.left,
            bounds.top,
            bounds.right,
            bounds.bottom,
        ),
    )
    .map(|pending| PyPreparedBracketInsertion {
        pair_identifier: pending.pair_identifier().as_str().to_owned(),
        left_identifier: pending.left_identifier().as_str().to_owned(),
        right_identifier: pending.right_identifier().as_str().to_owned(),
        pending,
    })
}

pub(super) fn commit_create_bracket(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    mut prepared: PyRefMut<'_, PyPreparedBracketInsertion>,
) -> PyResult<PySessionOperationResultV1> {
    document_result(
        py,
        session
            .session
            .commit_create_bracket(expected_revision, &mut prepared.pending),
    )
    .map(Into::into)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn resolve_create_atom(
    session: &PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    molecule_object_id: String,
    element: String,
    x: f64,
    y: f64,
    z: f64,
) -> PyResult<PySessionOperationTransitionRequestV1> {
    let molecule = document_object_id(py, molecule_object_id)?;
    let position = match Point3V1::new(x, y, z) {
        Ok(position) => position,
        Err(error) => return Err(projection_error(py, error)?),
    };
    let request = SessionOperationTransitionRequestV1::new(
        expected_revision,
        SessionOperation::V1(SessionOperationV1::CreateAtomV1(CreateAtomV1::new(
            molecule, element, position,
        ))),
        TransitionAuthorizationV1::authoring_capability(
            session.session.issue_authoring_capability_v1(),
        ),
    );
    Ok(PySessionOperationTransitionRequestV1::from_request(request))
}

pub(super) fn resolve_create_bond(
    session: &PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    start_atom_object_id: String,
    end_atom_object_id: String,
    presentation: PyRef<'_, PyDocumentBondPresentationV1>,
) -> PyResult<PySessionOperationTransitionRequestV1> {
    let start = document_object_id(py, start_atom_object_id)?;
    let end = document_object_id(py, end_atom_object_id)?;
    let request = SessionOperationTransitionRequestV1::new(
        expected_revision,
        SessionOperation::V1(SessionOperationV1::CreateBondV1(CreateBondV1::new(
            start,
            end,
            (*presentation).into(),
        ))),
        TransitionAuthorizationV1::authoring_capability(
            session.session.issue_authoring_capability_v1(),
        ),
    );
    Ok(PySessionOperationTransitionRequestV1::from_request(request))
}
