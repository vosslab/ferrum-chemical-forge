use ferrum_document::{SessionOperation, SessionOperationV1, TopLevelRootLayoutTransformModeV1};
use pyo3::prelude::*;
use pyo3::types::{PyAny, PyString, PyTuple};

use super::super::document_error_binding::document_result;
use super::super::molecule_coordinate_binding::{
    PyPreparedCleanGeometryV1, PyPreparedMoleculeCoordinatesV1,
};
use super::super::session_operation_result_binding::PySessionOperationResultV1;
use super::{PyDocumentSession, require_live_fence};

pub(super) fn rotate_live_document_atoms(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    expected_digest_hex: String,
    targets: &Bound<'_, PyTuple>,
    rotation_center: (&Bound<'_, PyAny>, &Bound<'_, PyAny>),
    angle_radians: &Bound<'_, PyAny>,
) -> PyResult<PySessionOperationResultV1> {
    require_live_fence(
        py,
        &session.session,
        expected_revision,
        &expected_digest_hex,
    )?;
    let targets = super::super::atom_rotation_binding::live_targets(py, targets)?;
    let targets = document_result(
        py,
        session
            .session
            .lower_live_atom_rotation_targets_v1(&targets)
            .map_err(ferrum_document::DocumentSessionError::Operation),
    )?;
    let operation = super::super::atom_rotation_binding::rotation(
        py,
        targets,
        rotation_center.0,
        rotation_center.1,
        angle_radians,
    )?;
    document_result(
        py,
        session
            .session
            .apply_document_operation_v1(expected_revision, operation),
    )
    .map(Into::into)
}

pub(super) fn repair_live_document_geometry(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    expected_digest_hex: String,
    molecule_object_ids: &Bound<'_, PyTuple>,
    kind: PyRef<'_, super::super::geometry_repair_binding::PyDocumentGeometryRepairKindV1>,
    target_spacing_points: &Bound<'_, PyAny>,
) -> PyResult<PySessionOperationResultV1> {
    require_live_fence(
        py,
        &session.session,
        expected_revision,
        &expected_digest_hex,
    )?;
    let ids = super::super::geometry_repair_binding::live_molecule_ids(py, molecule_object_ids)?;
    let ids = document_result(
        py,
        session
            .session
            .lower_live_geometry_repair_molecules_v1(&ids)
            .map_err(ferrum_document::DocumentSessionError::Operation),
    )?;
    let operation =
        super::super::geometry_repair_binding::repair(py, ids, *kind, target_spacing_points)?;
    document_result(
        py,
        session
            .session
            .apply_document_operation_v1(expected_revision, operation),
    )
    .map(Into::into)
}

pub(super) fn align_live_document_roots(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    expected_digest_hex: String,
    targets: &Bound<'_, PyTuple>,
    alignment: PyRef<'_, super::super::top_level_transform_binding::PyDocumentTopLevelAlignmentV1>,
) -> PyResult<PySessionOperationResultV1> {
    let transform = match *alignment {
        super::super::top_level_transform_binding::PyDocumentTopLevelAlignmentV1::Top => {
            TopLevelRootLayoutTransformModeV1::AlignTop
        }
        super::super::top_level_transform_binding::PyDocumentTopLevelAlignmentV1::Bottom => {
            TopLevelRootLayoutTransformModeV1::AlignBottom
        }
        super::super::top_level_transform_binding::PyDocumentTopLevelAlignmentV1::Left => {
            TopLevelRootLayoutTransformModeV1::AlignLeft
        }
        super::super::top_level_transform_binding::PyDocumentTopLevelAlignmentV1::Right => {
            TopLevelRootLayoutTransformModeV1::AlignRight
        }
        super::super::top_level_transform_binding::PyDocumentTopLevelAlignmentV1::CenterX => {
            TopLevelRootLayoutTransformModeV1::AlignCenterX
        }
        super::super::top_level_transform_binding::PyDocumentTopLevelAlignmentV1::CenterY => {
            TopLevelRootLayoutTransformModeV1::AlignCenterY
        }
    };
    apply_live_top_level_layout(
        session,
        py,
        expected_revision,
        expected_digest_hex,
        targets,
        transform,
    )
}

pub(super) fn scale_live_document_roots(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    expected_digest_hex: String,
    targets: &Bound<'_, PyTuple>,
    scale_x: &Bound<'_, PyAny>,
    scale_y: &Bound<'_, PyAny>,
) -> PyResult<PySessionOperationResultV1> {
    let transform = super::super::top_level_transform_binding::scale_mode(py, scale_x, scale_y)?;
    apply_live_top_level_layout(
        session,
        py,
        expected_revision,
        expected_digest_hex,
        targets,
        transform,
    )
}

pub(super) fn mirror_live_document_roots(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    expected_digest_hex: String,
    targets: &Bound<'_, PyTuple>,
    orientation: PyRef<'_, super::super::top_level_transform_binding::PyDocumentTopLevelMirrorV1>,
) -> PyResult<PySessionOperationResultV1> {
    let transform = match *orientation {
        super::super::top_level_transform_binding::PyDocumentTopLevelMirrorV1::Vertical => {
            TopLevelRootLayoutTransformModeV1::MirrorVertical
        }
        super::super::top_level_transform_binding::PyDocumentTopLevelMirrorV1::Horizontal => {
            TopLevelRootLayoutTransformModeV1::MirrorHorizontal
        }
    };
    apply_live_top_level_layout(
        session,
        py,
        expected_revision,
        expected_digest_hex,
        targets,
        transform,
    )
}

pub(super) fn set_document_molecule_name(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    expected_digest: &Bound<'_, PyString>,
    molecule_id: &Bound<'_, PyString>,
    name: &Bound<'_, PyString>,
) -> PyResult<PySessionOperationResultV1> {
    super::super::document_molecule_name_binding::set_document_molecule_name_v1(
        py,
        &mut session.session,
        expected_revision,
        expected_digest,
        molecule_id,
        name,
    )
    .map(Into::into)
}

pub(super) fn convert_linear_form(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    expected_digest: &Bound<'_, PyString>,
    molecule_id: &Bound<'_, PyString>,
    selected_atom_ids: &Bound<'_, PyAny>,
) -> PyResult<PySessionOperationResultV1> {
    super::super::document_linear_form_binding::convert_linear_form_v1(
        py,
        &mut session.session,
        expected_revision,
        expected_digest,
        molecule_id,
        selected_atom_ids,
    )
    .map(Into::into)
}

pub(super) fn create_explicit_fragment(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    expected_digest: &Bound<'_, PyString>,
    molecule_id: &Bound<'_, PyString>,
    name: &Bound<'_, PyString>,
    selected_ids: (&Bound<'_, PyAny>, &Bound<'_, PyAny>),
) -> PyResult<
    super::super::document_explicit_fragment_binding::PyDocumentExplicitFragmentCreateResultV1,
> {
    super::super::document_explicit_fragment_binding::create_explicit_fragment_v1(
        py,
        &mut session.session,
        expected_revision,
        expected_digest,
        molecule_id,
        name,
        selected_ids.0,
        selected_ids.1,
    )
}

pub(super) fn apply_clipboard_paste(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    expected_digest: &Bound<'_, PyString>,
    prepared: PyRef<'_, super::super::clipboard_paste_binding::PyDocumentClipboardPastePlanV1>,
) -> PyResult<super::super::clipboard_paste_binding::PyDocumentClipboardPasteResultV1> {
    super::super::clipboard_paste_binding::apply_clipboard_paste_v1_binding(
        py,
        &mut session.session,
        expected_revision,
        expected_digest,
        prepared,
    )
}

pub(super) fn apply_user_template(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    expected_digest: &Bound<'_, PyString>,
    prepared: PyRef<'_, super::super::document_user_template_binding::PyDocumentUserTemplatePlanV1>,
    anchor_x: f64,
    anchor_y: f64,
) -> PyResult<super::super::document_user_template_binding::PyDocumentUserTemplateResultV1> {
    super::super::document_user_template_binding::apply_user_template_v1_binding(
        py,
        &mut session.session,
        expected_revision,
        expected_digest,
        prepared,
        anchor_x,
        anchor_y,
    )
}

pub(super) fn apply_clipboard_cut(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    expected_digest: &Bound<'_, PyString>,
    prepared: PyRef<'_, super::super::clipboard_cut_binding::PyDocumentClipboardCutPlanV1>,
) -> PyResult<PySessionOperationResultV1> {
    super::super::clipboard_cut_binding::apply_clipboard_cut_v1_binding(
        py,
        &mut session.session,
        expected_revision,
        expected_digest,
        prepared,
    )
}

pub(super) fn apply_molecule_coordinates(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    prepared: PyRef<'_, PyPreparedMoleculeCoordinatesV1>,
) -> PyResult<PySessionOperationResultV1> {
    let operation = SessionOperation::V1(SessionOperationV1::SetMoleculeAtomPositions {
        update: prepared.update().clone(),
    });
    document_result(
        py,
        session
            .session
            .apply_document_operation_v1(expected_revision, operation),
    )
    .map(Into::into)
}

pub(super) fn apply_clean_geometry(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    prepared: PyRef<'_, PyPreparedCleanGeometryV1>,
) -> PyResult<PySessionOperationResultV1> {
    let operation = SessionOperation::V1(SessionOperationV1::SetCleanGeometry {
        update: prepared.update().clone(),
    });
    document_result(
        py,
        session
            .session
            .apply_document_operation_v1(expected_revision, operation),
    )
    .map(Into::into)
}

fn apply_live_top_level_layout(
    session: &mut PyDocumentSession,
    py: Python<'_>,
    expected_revision: u64,
    expected_digest_hex: String,
    targets: &Bound<'_, PyTuple>,
    transform: TopLevelRootLayoutTransformModeV1,
) -> PyResult<PySessionOperationResultV1> {
    require_live_fence(
        py,
        &session.session,
        expected_revision,
        &expected_digest_hex,
    )?;
    let targets = super::super::top_level_transform_binding::live_targets(py, targets)?;
    let targets = document_result(
        py,
        session
            .session
            .lower_live_top_level_roots_v1(&targets)
            .map_err(ferrum_document::DocumentSessionError::Operation),
    )?;
    let operation =
        super::super::top_level_transform_binding::layout_operation(py, targets, transform)?;
    document_result(
        py,
        session
            .session
            .apply_document_operation_v1(expected_revision, operation),
    )
    .map(Into::into)
}
