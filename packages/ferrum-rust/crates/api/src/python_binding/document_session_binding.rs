use crate::RenderInteractionSessionV1;
use ferrum_document::{
    DocumentBondOrderV1, DocumentBondPresentationV1, DocumentRenderObservationV2, DocumentSession,
    PendingCreateWavy,
};
use pyo3::prelude::*;
use pyo3::types::{PyAny, PyTuple};

use super::bracket_binding::{
    PyDocumentBracketBoundsV1, PyDocumentBracketStyleV1, PyPreparedBracketInsertion,
};
use super::document_error_binding::document_result;
use super::document_operation_binding::PyDocumentOperationV1;
use super::molecule_coordinate_binding::{
    PyPreparedCleanGeometryV1, PyPreparedMoleculeCoordinatesV1,
};
use super::projection_binding::PySessionDocumentObservationV1;
use super::render_binding::{self, PyRenderObservationV2};
use super::session_operation_result_binding::PySessionOperationResultV1;
use super::session_publication_binding::PyDocumentSnapshot;

mod document_mutations;
mod live_query;
mod prepared_authoring;

/// Opaque one-use prepared Wavy insertion.
///
/// The Rust value binds its candidate to the document revision at which the
/// session prepared it. Commit it once through [`PyDocumentSession::commit_create_wavy`];
/// later revisions or repeated commits are refused. The value is thread-affine
/// and exposes only its durable identifier.
#[pyclass(unsendable, module = "ferrum_chem", name = "PreparedWavyInsertion")]
pub(crate) struct PyPreparedWavyInsertion {
    pending: PendingCreateWavy,
    #[pyo3(get)]
    identifier: String,
}

/// Closed bond-order vocabulary accepted by the document session.
#[pyclass(
    frozen,
    eq,
    hash,
    module = "ferrum_chem",
    name = "DocumentBondOrderV1",
    rename_all = "snake_case"
)]
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(crate) enum PyDocumentBondOrderV1 {
    Single,
    Double,
    Triple,
}

impl From<PyDocumentBondOrderV1> for DocumentBondOrderV1 {
    fn from(value: PyDocumentBondOrderV1) -> Self {
        match value {
            PyDocumentBondOrderV1::Single => Self::Single,
            PyDocumentBondOrderV1::Double => Self::Double,
            PyDocumentBondOrderV1::Triple => Self::Triple,
        }
    }
}

/// Closed native bond presentations accepted by the private creation seam.
#[pyclass(
    frozen,
    eq,
    hash,
    module = "ferrum_chem",
    name = "DocumentBondPresentationV1",
    rename_all = "snake_case"
)]
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(crate) enum PyDocumentBondPresentationV1 {
    /// A normal single bond.
    NormalSingle,
    /// A normal double bond.
    NormalDouble,
    /// A normal triple bond.
    NormalTriple,
    /// A directed solid wedge from start atom to end atom.
    SolidWedge,
    /// A directed hashed wedge from start atom to end atom.
    HashedWedge,
    /// A bold single bond.
    Bold,
    /// A dashed single bond.
    Dashed,
    /// A wavy single bond.
    Wavy,
    /// A Haworth-front single bond.
    HaworthFront,
}

impl From<PyDocumentBondPresentationV1> for DocumentBondPresentationV1 {
    fn from(value: PyDocumentBondPresentationV1) -> Self {
        match value {
            PyDocumentBondPresentationV1::NormalSingle => Self::Normal(DocumentBondOrderV1::Single),
            PyDocumentBondPresentationV1::NormalDouble => Self::Normal(DocumentBondOrderV1::Double),
            PyDocumentBondPresentationV1::NormalTriple => Self::Normal(DocumentBondOrderV1::Triple),
            PyDocumentBondPresentationV1::SolidWedge => Self::SolidWedge,
            PyDocumentBondPresentationV1::HashedWedge => Self::HashedWedge,
            PyDocumentBondPresentationV1::Bold => Self::Bold,
            PyDocumentBondPresentationV1::Dashed => Self::Dashed,
            PyDocumentBondPresentationV1::Wavy => Self::Wavy,
            PyDocumentBondPresentationV1::HaworthFront => Self::HaworthFront,
        }
    }
}

/// Thread-affine owner of one mutable Rust CDML document session.
///
/// A session is deliberately unsendable: callers create, mutate, and destroy it
/// on its Python-owning thread. Every method is synchronous; it retains no Python
/// input or callback after return. Snapshots, observations, and publications are
/// frozen owned copies and may outlive their originating session.
#[pyclass(unsendable, name = "DocumentSession")]
pub(crate) struct PyDocumentSession {
    pub(crate) session: RenderInteractionSessionV1,
    live_smarts: super::live_document_smarts_query_v1::LiveDocumentSmartsBridge,
    pub(crate) published_presentation_plan: Option<ferrum_render::PresentationRenderPlanV1>,
}

impl PyDocumentSession {
    pub(super) fn depiction_profile(skeletal: bool) -> ferrum_render::DepictionProfileV1 {
        let profile = ferrum_render::DepictionProfileV1::ferrum_default();
        if skeletal {
            profile.with_skeletal_carbons()
        } else {
            profile
        }
    }

    pub(crate) fn from_session(session: DocumentSession) -> Self {
        Self {
            session: RenderInteractionSessionV1::new(session),
            live_smarts: super::live_document_smarts_query_v1::LiveDocumentSmartsBridge::new(),
            published_presentation_plan: None,
        }
    }

    /// Publish one renderer observation, presentation plan, and live SMARTS
    /// bridge from the same accepted document observation.
    pub(crate) fn publish_live_render_plan_v2(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
    ) -> PyResult<DocumentRenderObservationV2> {
        live_query::publish_render_plan(self, py, expected_revision)
    }
}

#[pymethods]
impl PyDocumentSession {
    /// Create a canonical, clean, revision-zero empty CDML document.
    ///
    /// The Rust backend owns the root namespace and version. This creates no
    /// selectable roots and does not claim the nonempty authored-26.07 profile.
    /// Pass an exact catalog name as `paper_type` to record a fixed portrait page.
    #[staticmethod]
    #[pyo3(signature = (*, paper_type=None, skeletal=false))]
    fn create_empty_document_v1(
        py: Python<'_>,
        paper_type: Option<String>,
        skeletal: bool,
    ) -> PyResult<Self> {
        let session = match paper_type {
            Some(paper_type) => DocumentSession::create_empty_document_with_paper_v1(paper_type),
            None => DocumentSession::create_empty_document_v1(),
        };
        let session = document_result(py, session)?;
        Ok(Self::from_session(
            session.with_depiction_profile(Self::depiction_profile(skeletal)),
        ))
    }

    /// Create a session from already-allocated CDML copied during this call.
    ///
    /// This unbounded compatibility route applies no resource policy. External input must use
    /// an explicit-budget byte or file admission method instead.
    #[staticmethod]
    #[pyo3(signature = (cdml, *, skeletal=false))]
    fn load(py: Python<'_>, cdml: &str, skeletal: bool) -> PyResult<Self> {
        let session = document_result(py, DocumentSession::load(cdml))?;
        Ok(Self::from_session(
            session.with_depiction_profile(Self::depiction_profile(skeletal)),
        ))
    }

    /// Return one immutable owned snapshot without changing session state.
    fn snapshot(&self, py: Python<'_>) -> PyResult<PyDocumentSnapshot> {
        document_result(py, self.session.snapshot()).map(PyDocumentSnapshot::from)
    }

    /// Return whether the authoritative session has an earlier history state.
    #[getter]
    fn can_undo(&self) -> bool {
        self.session.can_undo()
    }

    /// Return whether the authoritative session has a later history state.
    #[getter]
    fn can_redo(&self) -> bool {
        self.session.can_redo()
    }

    /// Private live-tab SMARTS query. Results contain copied summaries and an
    /// opaque session-local receipt only; no graph or document identity escapes.
    fn _run_live_document_smarts_query_v1(
        &mut self,
        py: Python<'_>,
        query: &Bound<'_, pyo3::types::PyAny>,
        max_matches_per_molecule: u32,
        max_total_matches: u32,
    ) -> PyResult<Py<PyAny>> {
        live_query::run(self, py, query, max_matches_per_molecule, max_total_matches)
    }

    /// Mint the only selected-molecule input accepted by the live SMARTS
    /// operation. The generic selection is consumed inside this private Rust
    /// boundary and cannot be passed through the query call itself.
    fn _capture_live_document_smarts_selected_query_v1(
        &self,
        py: Python<'_>,
        selection: PyRef<'_, super::direct_root_interaction_binding::PySelection>,
    ) -> PyResult<Py<super::live_document_smarts_query_v1::PyLiveDocumentSmartsSelectedQuery>> {
        live_query::capture_selected_query(self, py, selection)
    }

    /// Check one opaque selected-query token without consuming it or exposing
    /// any selection, document, or renderer facts.
    fn _live_document_smarts_selected_readiness_v1(
        &self,
        py: Python<'_>,
        selection: PyRef<
            '_,
            super::live_document_smarts_query_v1::PyLiveDocumentSmartsSelectedQuery,
        >,
    ) -> PyResult<Py<super::live_document_smarts_query_v1::PyLiveDocumentSmartsSelectedReadiness>>
    {
        live_query::selected_readiness(self, py, selection)
    }

    /// Redeem exactly one local receipt row into identity-free paint bounds.
    fn _show_live_document_smarts_match_v1(
        &mut self,
        py: Python<'_>,
        receipt: PyRef<'_, super::live_document_smarts_query_v1::PyLiveDocumentSmartsReceipt>,
        row_index: usize,
    ) -> PyResult<Py<super::live_document_smarts_query_v1::PyLiveDocumentSmartsPaint>> {
        live_query::show(self, py, receipt, row_index)
    }

    /// Invalidate all live SMARTS receipts before a view lifecycle transition.
    fn _clear_live_document_smarts_query_v1(&mut self) {
        live_query::clear_query(self);
    }

    /// Invalidate only derived live SMARTS receipts after query-level UI
    /// cleanup. The private render plan remains owned by the authoritative
    /// projection transaction and is not republished here.
    fn _clear_live_document_smarts_receipts_v1(&mut self) {
        live_query::clear_receipts(self);
    }

    /// Private Qt publication seam: the returned render observation and the
    /// receipt plan are derived from the exact same accepted observation.
    fn _publish_live_render_plan_v2(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
    ) -> PyResult<PyRenderObservationV2> {
        let observation = live_query::publish_render_plan(self, py, expected_revision)?;
        render_binding::observation(py, observation)
    }

    /// Observe the current session state after checking its expected revision.
    fn observe(
        &self,
        py: Python<'_>,
        expected_revision: u64,
    ) -> PyResult<PySessionDocumentObservationV1> {
        document_result(py, self.session.observe(expected_revision)).map(Into::into)
    }

    /// Return one complete frozen API-owned depiction observation for this revision.
    fn observe_render(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
    ) -> PyResult<PyRenderObservationV2> {
        let observation = live_query::publish_render_plan(self, py, expected_revision)?;
        render_binding::observation(py, observation)
    }

    /// Apply one closed V1 operation against an exact expected revision.
    fn apply_document_operation_v1(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        operation: PyRef<'_, PyDocumentOperationV1>,
    ) -> PyResult<PySessionOperationResultV1> {
        document_result(
            py,
            self.session
                .apply_document_operation_v1(expected_revision, operation.operation.clone()),
        )
        .map(Into::into)
    }

    /// Rotate durable molecule-owned atom targets under one exact live fence.
    #[allow(clippy::too_many_arguments)]
    fn rotate_live_document_atoms_v1(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        expected_digest_hex: String,
        targets: &Bound<'_, PyTuple>,
        center_x: &Bound<'_, PyAny>,
        center_y: &Bound<'_, PyAny>,
        angle_radians: &Bound<'_, PyAny>,
    ) -> PyResult<PySessionOperationResultV1> {
        document_mutations::rotate_live_document_atoms(
            self,
            py,
            expected_revision,
            expected_digest_hex,
            targets,
            (center_x, center_y),
            angle_radians,
        )
    }

    /// Repair durable molecule roots under one exact live fence.
    fn repair_live_document_geometry_v1(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        expected_digest_hex: String,
        molecule_object_ids: &Bound<'_, PyTuple>,
        kind: PyRef<'_, super::geometry_repair_binding::PyDocumentGeometryRepairKindV1>,
        target_spacing_points: &Bound<'_, PyAny>,
    ) -> PyResult<PySessionOperationResultV1> {
        document_mutations::repair_live_document_geometry(
            self,
            py,
            expected_revision,
            expected_digest_hex,
            molecule_object_ids,
            kind,
            target_spacing_points,
        )
    }

    /// Align complete durable roots under one exact live fence.
    fn align_live_document_roots_v1(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        expected_digest_hex: String,
        targets: &Bound<'_, PyTuple>,
        alignment: PyRef<'_, super::top_level_transform_binding::PyDocumentTopLevelAlignmentV1>,
    ) -> PyResult<PySessionOperationResultV1> {
        document_mutations::align_live_document_roots(
            self,
            py,
            expected_revision,
            expected_digest_hex,
            targets,
            alignment,
        )
    }

    /// Scale complete durable roots under one exact live fence.
    fn scale_live_document_roots_v1(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        expected_digest_hex: String,
        targets: &Bound<'_, PyTuple>,
        scale_x: &Bound<'_, PyAny>,
        scale_y: &Bound<'_, PyAny>,
    ) -> PyResult<PySessionOperationResultV1> {
        document_mutations::scale_live_document_roots(
            self,
            py,
            expected_revision,
            expected_digest_hex,
            targets,
            scale_x,
            scale_y,
        )
    }

    /// Mirror complete durable roots under one exact live fence.
    fn mirror_live_document_roots_v1(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        expected_digest_hex: String,
        targets: &Bound<'_, PyTuple>,
        orientation: PyRef<'_, super::top_level_transform_binding::PyDocumentTopLevelMirrorV1>,
    ) -> PyResult<PySessionOperationResultV1> {
        document_mutations::mirror_live_document_roots(
            self,
            py,
            expected_revision,
            expected_digest_hex,
            targets,
            orientation,
        )
    }

    /// Replace or clear one authenticated direct-root molecule name.
    fn set_document_molecule_name_v1(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        expected_digest: &Bound<'_, pyo3::types::PyString>,
        molecule_id: &Bound<'_, pyo3::types::PyString>,
        name: &Bound<'_, pyo3::types::PyString>,
    ) -> PyResult<PySessionOperationResultV1> {
        document_mutations::set_document_molecule_name(
            self,
            py,
            expected_revision,
            expected_digest,
            molecule_id,
            name,
        )
    }

    /// Convert one authenticated ordered direct-atom path to its linear form.
    fn convert_linear_form_v1(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        expected_digest: &Bound<'_, pyo3::types::PyString>,
        molecule_id: &Bound<'_, pyo3::types::PyString>,
        selected_atom_ids: &Bound<'_, pyo3::types::PyAny>,
    ) -> PyResult<PySessionOperationResultV1> {
        document_mutations::convert_linear_form(
            self,
            py,
            expected_revision,
            expected_digest,
            molecule_id,
            selected_atom_ids,
        )
    }

    /// Create one authenticated explicit molecule-local fragment annotation.
    #[allow(clippy::too_many_arguments)]
    fn create_explicit_fragment_v1(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        expected_digest: &Bound<'_, pyo3::types::PyString>,
        molecule_id: &Bound<'_, pyo3::types::PyString>,
        name: &Bound<'_, pyo3::types::PyString>,
        selected_atom_ids: &Bound<'_, pyo3::types::PyAny>,
        selected_bond_ids: &Bound<'_, pyo3::types::PyAny>,
    ) -> PyResult<super::document_explicit_fragment_binding::PyDocumentExplicitFragmentCreateResultV1>
    {
        document_mutations::create_explicit_fragment(
            self,
            py,
            expected_revision,
            expected_digest,
            molecule_id,
            name,
            (selected_atom_ids, selected_bond_ids),
        )
    }

    /// Apply one worker-prepared clipboard fragment to this exact installed state.
    fn apply_clipboard_paste_v1(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        expected_digest: &Bound<'_, pyo3::types::PyString>,
        prepared: PyRef<'_, super::clipboard_paste_binding::PyDocumentClipboardPastePlanV1>,
    ) -> PyResult<super::clipboard_paste_binding::PyDocumentClipboardPasteResultV1> {
        document_mutations::apply_clipboard_paste(
            self,
            py,
            expected_revision,
            expected_digest,
            prepared,
        )
    }

    /// Place one worker-prepared user template at this exact installed state.
    fn apply_user_template_v1(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        expected_digest: &Bound<'_, pyo3::types::PyString>,
        prepared: PyRef<'_, super::document_user_template_binding::PyDocumentUserTemplatePlanV1>,
        anchor_x: f64,
        anchor_y: f64,
    ) -> PyResult<super::document_user_template_binding::PyDocumentUserTemplateResultV1> {
        document_mutations::apply_user_template(
            self,
            py,
            expected_revision,
            expected_digest,
            prepared,
            anchor_x,
            anchor_y,
        )
    }

    /// Apply one worker-prepared Cut plan to this exact installed state.
    fn apply_clipboard_cut_v1(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        expected_digest: &Bound<'_, pyo3::types::PyString>,
        prepared: PyRef<'_, super::clipboard_cut_binding::PyDocumentClipboardCutPlanV1>,
    ) -> PyResult<PySessionOperationResultV1> {
        document_mutations::apply_clipboard_cut(
            self,
            py,
            expected_revision,
            expected_digest,
            prepared,
        )
    }

    /// Accept one worker-prepared complete coordinate update at its source revision.
    fn apply_molecule_coordinates_v1(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        prepared: PyRef<'_, PyPreparedMoleculeCoordinatesV1>,
    ) -> PyResult<PySessionOperationResultV1> {
        document_mutations::apply_molecule_coordinates(self, py, expected_revision, prepared)
    }

    /// Accept one worker-prepared multi-molecule clean-geometry update atomically.
    fn apply_clean_geometry_v1(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        prepared: PyRef<'_, PyPreparedCleanGeometryV1>,
    ) -> PyResult<PySessionOperationResultV1> {
        document_mutations::apply_clean_geometry(self, py, expected_revision, prepared)
    }

    /// Move to the preceding retained state, producing a new monotonic revision.
    fn undo(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
    ) -> PyResult<PySessionOperationResultV1> {
        document_result(py, self.session.undo(expected_revision)).map(Into::into)
    }

    /// Move to the succeeding retained state, producing a new monotonic revision.
    fn redo(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
    ) -> PyResult<PySessionOperationResultV1> {
        document_result(py, self.session.redo(expected_revision)).map(Into::into)
    }

    /// Prepare one revision-bound Wavy presentation root from finite endpoints.
    fn prepare_create_wavy_v1(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        start_x: f64,
        start_y: f64,
        end_x: f64,
        end_y: f64,
    ) -> PyResult<PyPreparedWavyInsertion> {
        prepared_authoring::prepare_create_wavy(
            self,
            py,
            expected_revision,
            start_x,
            start_y,
            end_x,
            end_y,
        )
    }

    /// Commit one prepared Wavy insertion against its prepared session lifecycle.
    fn commit_create_wavy(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        prepared: PyRefMut<'_, PyPreparedWavyInsertion>,
    ) -> PyResult<PySessionOperationResultV1> {
        prepared_authoring::commit_create_wavy(self, py, expected_revision, prepared)
    }

    /// Prepare one revision-bound bracket pair from validated finite bounds.
    fn prepare_create_bracket_v1(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        style: PyRef<'_, PyDocumentBracketStyleV1>,
        bounds: PyRef<'_, PyDocumentBracketBoundsV1>,
    ) -> PyResult<PyPreparedBracketInsertion> {
        prepared_authoring::prepare_create_bracket(self, py, expected_revision, style, bounds)
    }

    /// Commit one prepared bracket pair against its prepared session lifecycle.
    fn commit_create_bracket(
        &mut self,
        py: Python<'_>,
        expected_revision: u64,
        prepared: PyRefMut<'_, PyPreparedBracketInsertion>,
    ) -> PyResult<PySessionOperationResultV1> {
        prepared_authoring::commit_create_bracket(self, py, expected_revision, prepared)
    }

    /// Resolve one atom authoring intent into an opaque generic transition request.
    #[allow(clippy::too_many_arguments)]
    fn resolve_create_atom_v1(
        &self,
        py: Python<'_>,
        expected_revision: u64,
        molecule_object_id: String,
        element: String,
        x: f64,
        y: f64,
        z: f64,
    ) -> PyResult<super::prepared_transition_binding::PySessionOperationTransitionRequestV1> {
        prepared_authoring::resolve_create_atom(
            self,
            py,
            expected_revision,
            molecule_object_id,
            element,
            x,
            y,
            z,
        )
    }

    /// Resolve one explicit bond authoring intent into an opaque generic transition request.
    fn resolve_create_bond_v1(
        &self,
        py: Python<'_>,
        expected_revision: u64,
        start_atom_object_id: String,
        end_atom_object_id: String,
        presentation: PyRef<'_, PyDocumentBondPresentationV1>,
    ) -> PyResult<super::prepared_transition_binding::PySessionOperationTransitionRequestV1> {
        prepared_authoring::resolve_create_bond(
            self,
            py,
            expected_revision,
            start_atom_object_id,
            end_atom_object_id,
            presentation,
        )
    }
}

pub(crate) fn require_live_fence(
    py: Python<'_>,
    session: &RenderInteractionSessionV1,
    expected_revision: u64,
    expected_digest_hex: &str,
) -> PyResult<()> {
    let expected_digest = parse_live_digest(py, expected_digest_hex)?;
    let snapshot = document_result(py, session.snapshot())?;
    if snapshot.revision() != expected_revision {
        return document_result(
            py,
            Err(ferrum_document::DocumentSessionError::RevisionConflict {
                expected: expected_revision,
                actual: snapshot.revision(),
            }),
        );
    }
    if snapshot.digest() != &expected_digest {
        return Err(super::binding::operation_validation_error(
            py,
            "live document digest does not match the current document".to_owned(),
        ));
    }
    Ok(())
}

fn parse_live_digest(py: Python<'_>, value: &str) -> PyResult<[u8; 32]> {
    if value.len() != 64
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
    {
        return Err(super::binding::operation_validation_error(
            py,
            "expected digest must be exactly 64 lowercase hexadecimal characters".to_owned(),
        ));
    }
    let mut digest = [0; 32];
    for (index, pair) in value.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        digest[index] = (hex_value(pair[0]) << 4) | hex_value(pair[1]);
    }
    Ok(digest)
}

const fn hex_value(value: u8) -> u8 {
    match value {
        b'0'..=b'9' => value - b'0',
        b'a'..=b'f' => value - b'a' + 10,
        _ => 0,
    }
}
