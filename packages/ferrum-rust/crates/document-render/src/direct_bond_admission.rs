//! Stateful renderer admission for resolved direct-bond pointer gestures.

#[cfg(test)]
use ferrum_document::PreparedSessionTransitionV1;
use ferrum_document::{
    DirectBondGestureErrorV1, DirectBondSnapPolicyV1, DocumentBondPresentationV1, DocumentFenceV1,
    DocumentSession, SessionOperationTransitionRequestV1,
};

use crate::direct_bond_lifecycle::{
    begin_direct_bond_lifecycle, resolve_direct_bond_lifecycle_end,
};
use crate::direct_bond_pointer::{
    DirectBondAdmissionError, DirectBondAdmissionRefusal, DirectBondGesture,
    DirectBondPointerProbe, DirectBondPointerProbeError,
};
use crate::direct_bond_probe_resolution::resolve_probe;

/// Resolve the press, then capture it with the bond appearance, new-atom
/// element, and snapping policy for the gesture.
///
/// # Errors
///
/// Returns a pointer-probe error for stale or invalid evidence. Document
/// admission can also refuse the starting endpoint or bond presentation.
pub fn begin_direct_bond_gesture(
    session: &DocumentSession,
    fence: DocumentFenceV1,
    start: DirectBondPointerProbe,
    presentation: DocumentBondPresentationV1,
    new_atom_element: String,
    snap: DirectBondSnapPolicyV1,
) -> Result<DirectBondGesture, DirectBondAdmissionError> {
    let intent = resolve_probe(session, fence, &start)?;
    begin_direct_bond_lifecycle(session, fence, intent, presentation, new_atom_element, snap)
        .map(|gesture| DirectBondGesture { gesture, fence })
        .map_err(begin_direct_bond_error)
}

fn begin_direct_bond_error(error: DirectBondGestureErrorV1) -> DirectBondAdmissionError {
    match error {
        DirectBondGestureErrorV1::StaleRevision => {
            DirectBondPointerProbeError::StaleRevision.into()
        }
        DirectBondGestureErrorV1::StaleDigest => DirectBondPointerProbeError::StaleDigest.into(),
        DirectBondGestureErrorV1::ForeignSession => {
            DirectBondAdmissionRefusal::ForeignSession.into()
        }
        DirectBondGestureErrorV1::Consumed => DirectBondAdmissionRefusal::Consumed.into(),
        DirectBondGestureErrorV1::UnknownStartAtom => {
            DirectBondAdmissionRefusal::UnknownStartAtom.into()
        }
        DirectBondGestureErrorV1::UnknownEndAtom => {
            DirectBondAdmissionRefusal::UnknownEndAtom.into()
        }
        DirectBondGestureErrorV1::UnsupportedPresentation => {
            DirectBondAdmissionRefusal::UnsupportedPresentation.into()
        }
        DirectBondGestureErrorV1::SelfLoop => DirectBondAdmissionRefusal::SelfLoop.into(),
        DirectBondGestureErrorV1::CrossMolecule => DirectBondAdmissionRefusal::CrossMolecule.into(),
        DirectBondGestureErrorV1::DuplicateBond => DirectBondAdmissionRefusal::DuplicateBond.into(),
        DirectBondGestureErrorV1::NonFinitePoint | DirectBondGestureErrorV1::InvalidSnapPolicy => {
            DirectBondAdmissionRefusal::InvalidEndpointInput.into()
        }
        DirectBondGestureErrorV1::CollapsedEndpoint => {
            DirectBondAdmissionRefusal::CollapsedEndpoint.into()
        }
        DirectBondGestureErrorV1::UnrenderableCandidate => {
            DirectBondAdmissionRefusal::UnrenderableCandidate.into()
        }
        DirectBondGestureErrorV1::ExceedsChemistryCapacity => {
            DirectBondAdmissionRefusal::ExceedsChemistryCapacity.into()
        }
        DirectBondGestureErrorV1::UnsupportedChemistryAdmission => {
            DirectBondAdmissionRefusal::UnsupportedChemistryAdmission.into()
        }
        DirectBondGestureErrorV1::SessionConflict => {
            DirectBondAdmissionError::DocumentGesture(DirectBondGestureErrorV1::SessionConflict)
        }
    }
}

/// Consume the gesture and resolve release evidence into a transition request.
/// The document session owns subsequent preparation and commit.
///
/// # Errors
///
/// Returns an error for stale or ambiguous release evidence or a resolved
/// endpoint that cannot be admitted by the gesture's document rules.
pub fn resolve_direct_bond_end(
    session: &DocumentSession,
    gesture: DirectBondGesture,
    end: DirectBondPointerProbe,
) -> Result<SessionOperationTransitionRequestV1, DirectBondAdmissionError> {
    let DirectBondGesture { gesture, fence } = gesture;
    let intent = resolve_probe(session, fence, &end)?;
    resolve_direct_bond_lifecycle_end(gesture, intent)
        .map_err(DirectBondAdmissionRefusal::from)
        .map_err(DirectBondAdmissionError::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::direct_bond_pointer::{DirectBondPointerHitState, DirectBondViewportToScene};
    use ferrum_document::DocumentBondOrderV1;

    const SOURCE: &str = "<cdml xmlns=\"urn:ferrum:cdml\" version=\"26.08\"><molecule id=\"m\"><atom id=\"atom-a\" name=\"C\"><point x=\"0\" y=\"0\"/></atom><atom id=\"atom-c\" name=\"C\"><point x=\"40\" y=\"0\"/></atom></molecule></cdml>";
    const SINGLE_ATOM_SOURCE: &str = "<cdml xmlns=\"urn:ferrum:cdml\" version=\"26.08\"><molecule id=\"m\"><atom id=\"atom-a\" name=\"C\"><point x=\"0\" y=\"0\"/></atom></molecule></cdml>";

    fn fence(session: &DocumentSession) -> DocumentFenceV1 {
        let snapshot = session.snapshot().expect("snapshot");
        DocumentFenceV1::new(snapshot.revision(), *snapshot.digest())
    }

    fn frame() -> DirectBondViewportToScene {
        DirectBondViewportToScene::new(1.0, 0.0, 0.0, 1.0, 0.0, 0.0).expect("identity frame")
    }

    fn no_hit(x: f64, y: f64) -> DirectBondPointerProbe {
        DirectBondPointerProbe::new(x, y, frame(), DirectBondPointerHitState::None, None)
            .expect("finite empty probe")
    }

    fn direct_atom(session: &DocumentSession, atom_index: usize) -> DirectBondPointerProbe {
        let snapshot = session.snapshot().expect("snapshot");
        let atom_object_id = session
            .observe(snapshot.revision())
            .expect("document observation")
            .projection()
            .molecules()[0]
            .atoms()[atom_index]
            .document_object_id()
            .clone();
        DirectBondPointerProbe::new(
            0.0,
            0.0,
            frame(),
            DirectBondPointerHitState::UniqueAtom,
            Some(atom_object_id),
        )
        .expect("direct atom probe")
    }

    fn preview_primitives(
        transition: &PreparedSessionTransitionV1,
    ) -> Vec<ferrum_render::DocumentPrecommitPaintPrimitiveV1> {
        transition
            .presentation_v1()
            .expect("prepared transition has copied presentation")
            .precommit_overlay()
            .expect("direct-bond transition has copied overlay")
            .primitives()
            .to_vec()
    }

    fn resolve_and_prepare(
        session: &mut DocumentSession,
        gesture: DirectBondGesture,
        end: DirectBondPointerProbe,
    ) -> Result<PreparedSessionTransitionV1, DirectBondAdmissionError> {
        let request = resolve_direct_bond_end(session, gesture, end)?;
        session
            .prepare_session_operation_transition_v1(request)
            .map_err(|_| {
                DirectBondAdmissionError::Refusal(DirectBondAdmissionRefusal::UnrenderableCandidate)
            })
    }

    #[test]
    fn pointer_probe_preserves_every_endpoint_form() {
        for (name, start_existing, end_existing) in [
            ("existing_existing", true, true),
            ("existing_new", true, false),
            ("new_existing", false, true),
            ("new_new", false, false),
        ] {
            let mut session = DocumentSession::load(SOURCE).expect("session");
            let start = if start_existing {
                direct_atom(&session, 0)
            } else {
                no_hit(-40.0, 40.0)
            };
            let end = if end_existing {
                direct_atom(&session, 1)
            } else {
                no_hit(80.0, 40.0)
            };
            let gesture = begin_direct_bond_gesture(
                &session,
                fence(&session),
                start,
                DocumentBondPresentationV1::Normal(DocumentBondOrderV1::Single),
                "C".to_owned(),
                DirectBondSnapPolicyV1::free(),
            )
            .unwrap_or_else(|error| panic!("{name} begins: {error}"));
            let mut transition = resolve_and_prepare(&mut session, gesture, end)
                .unwrap_or_else(|error| panic!("{name} admits: {error}"));
            assert!(
                !preview_primitives(&transition).is_empty(),
                "{name} retains copied generic paint primitives"
            );
            let committed = session
                .commit_session_operation_transition_v1(&mut transition)
                .unwrap_or_else(|error| panic!("{name} commits: {error:?}"));
            assert!(
                committed.observation().snapshot().revision() > 0,
                "{name} commits once"
            );
        }
    }

    #[test]
    fn pointer_probe_preserves_same_atom_admission_refusals() {
        for presentation in [
            DocumentBondPresentationV1::Normal(DocumentBondOrderV1::Single),
            DocumentBondPresentationV1::SolidWedge,
            DocumentBondPresentationV1::HashedWedge,
        ] {
            let mut session = DocumentSession::load(SOURCE).expect("session");
            let before = session.snapshot().expect("before snapshot");
            let gesture = begin_direct_bond_gesture(
                &session,
                fence(&session),
                direct_atom(&session, 0),
                presentation,
                "C".to_owned(),
                DirectBondSnapPolicyV1::free(),
            )
            .expect("gesture begins");
            let end = direct_atom(&session, 0);
            let request = resolve_direct_bond_end(&session, gesture, end)
                .expect("pointer evidence resolves into a generic request");
            let refusal = session
                .prepare_session_operation_transition_v1(request)
                .expect_err("same atom must be refused by generic preparation");
            assert!(matches!(
                refusal,
                ferrum_document::DocumentSessionError::DirectBondAdmission(
                    ferrum_document::DirectBondAdmissionRefusalV1::SelfLoop
                )
            ));
            let after = session.snapshot().expect("after snapshot");
            assert_eq!(after.revision(), before.revision());
            assert_eq!(after.digest(), before.digest());
        }
    }

    #[test]
    fn pointer_probe_uses_native_nearest_tie_transform_and_grid_policy() {
        let mut session = DocumentSession::load(SOURCE).expect("session");
        let near = no_hit(43.0, 0.0);
        let gesture = begin_direct_bond_gesture(
            &session,
            fence(&session),
            near,
            DocumentBondPresentationV1::Normal(DocumentBondOrderV1::Single),
            "C".to_owned(),
            DirectBondSnapPolicyV1::free(),
        )
        .expect("near point resolves to atom");
        let admission =
            resolve_and_prepare(&mut session, gesture, no_hit(80.0, 0.0)).expect("candidate");
        let exact_gesture = begin_direct_bond_gesture(
            &session,
            fence(&session),
            no_hit(40.0, 0.0),
            DocumentBondPresentationV1::Normal(DocumentBondOrderV1::Single),
            "C".to_owned(),
            DirectBondSnapPolicyV1::free(),
        )
        .expect("exact nearest point resolves to the same atom");
        let exact_admission = resolve_and_prepare(&mut session, exact_gesture, no_hit(80.0, 0.0))
            .expect("exact candidate");
        assert_eq!(
            preview_primitives(&admission),
            preview_primitives(&exact_admission)
        );

        let tied = DirectBondPointerProbe::new(
            20.0,
            0.0,
            frame(),
            DirectBondPointerHitState::AmbiguousAtom,
            None,
        )
        .expect("ambiguous evidence");
        assert!(matches!(
            begin_direct_bond_gesture(
                &session,
                fence(&session),
                tied,
                DocumentBondPresentationV1::Normal(DocumentBondOrderV1::Single),
                "C".to_owned(),
                DirectBondSnapPolicyV1::free()
            ),
            Err(DirectBondAdmissionError::PointerProbe(
                DirectBondPointerProbeError::AmbiguousAtom
            ))
        ));

        let mut transform_session =
            DocumentSession::load(SINGLE_ATOM_SOURCE).expect("single-atom session");
        let zoom =
            DirectBondViewportToScene::new(0.5, 0.0, 0.0, 0.5, 0.0, 0.0).expect("two x zoom");
        let zoom_probe =
            DirectBondPointerProbe::new(80.0, 0.0, zoom, DirectBondPointerHitState::None, None)
                .expect("zoom probe");
        let identity_probe = no_hit(80.0, 0.0);
        let zoom_gesture = begin_direct_bond_gesture(
            &transform_session,
            fence(&transform_session),
            direct_atom(&transform_session, 0),
            DocumentBondPresentationV1::Normal(DocumentBondOrderV1::Single),
            "C".to_owned(),
            DirectBondSnapPolicyV1::free(),
        )
        .expect("zoom begin");
        let identity_gesture = begin_direct_bond_gesture(
            &transform_session,
            fence(&transform_session),
            direct_atom(&transform_session, 0),
            DocumentBondPresentationV1::Normal(DocumentBondOrderV1::Single),
            "C".to_owned(),
            DirectBondSnapPolicyV1::free(),
        )
        .expect("identity begin");
        let zoom_admission = resolve_and_prepare(&mut transform_session, zoom_gesture, zoom_probe)
            .expect("zoom admission");
        let identity_admission =
            resolve_and_prepare(&mut transform_session, identity_gesture, identity_probe)
                .expect("identity admission");
        assert_eq!(
            preview_primitives(&zoom_admission),
            preview_primitives(&identity_admission)
        );

        let mut grid_session =
            DocumentSession::load("<cdml xmlns=\"urn:ferrum:cdml\" version=\"26.08\"/>")
                .expect("empty session");
        let short_grid_gesture = begin_direct_bond_gesture(
            &grid_session,
            fence(&grid_session),
            no_hit(0.0, 0.0),
            DocumentBondPresentationV1::Normal(DocumentBondOrderV1::Single),
            "C".to_owned(),
            DirectBondSnapPolicyV1::new(true, None, None).expect("grid policy"),
        )
        .expect("short grid begin");
        let short_grid_admission =
            resolve_and_prepare(&mut grid_session, short_grid_gesture, no_hit(14.0, 6.0))
                .expect("short grid candidate");
        let exact_short_grid_gesture = begin_direct_bond_gesture(
            &grid_session,
            fence(&grid_session),
            no_hit(0.0, 0.0),
            DocumentBondPresentationV1::Normal(DocumentBondOrderV1::Single),
            "C".to_owned(),
            DirectBondSnapPolicyV1::free(),
        )
        .expect("exact short grid point begins");
        let exact_short_grid_admission = resolve_and_prepare(
            &mut grid_session,
            exact_short_grid_gesture,
            no_hit(10.0, 10.0),
        )
        .expect("exact short grid candidate");
        assert_eq!(
            preview_primitives(&short_grid_admission),
            preview_primitives(&exact_short_grid_admission)
        );

        let grid_gesture = begin_direct_bond_gesture(
            &grid_session,
            fence(&grid_session),
            no_hit(0.0, 0.0),
            DocumentBondPresentationV1::Normal(DocumentBondOrderV1::Single),
            "C".to_owned(),
            DirectBondSnapPolicyV1::new(true, None, None).expect("grid policy"),
        )
        .expect("grid begin");
        let mut grid_transition =
            resolve_and_prepare(&mut grid_session, grid_gesture, no_hit(54.0, 6.0))
                .expect("grid admission");
        let exact_grid_gesture = begin_direct_bond_gesture(
            &grid_session,
            fence(&grid_session),
            no_hit(0.0, 0.0),
            DocumentBondPresentationV1::Normal(DocumentBondOrderV1::Single),
            "C".to_owned(),
            DirectBondSnapPolicyV1::free(),
        )
        .expect("exact grid point begins");
        let exact_grid_admission =
            resolve_and_prepare(&mut grid_session, exact_grid_gesture, no_hit(50.0, 10.0))
                .expect("exact grid candidate");
        assert_eq!(
            preview_primitives(&grid_transition),
            preview_primitives(&exact_grid_admission)
        );
        grid_session
            .commit_session_operation_transition_v1(&mut grid_transition)
            .expect("grid commit");
    }

    #[test]
    fn pointer_probe_refuses_a_bond_crossing_a_non_endpoint_label_without_mutation() {
        let mut session = DocumentSession::load(SOURCE).expect("session");
        let before = session.snapshot().expect("before snapshot");
        let gesture = begin_direct_bond_gesture(
            &session,
            fence(&session),
            direct_atom(&session, 0),
            DocumentBondPresentationV1::Normal(DocumentBondOrderV1::Single),
            "C".to_owned(),
            DirectBondSnapPolicyV1::free(),
        )
        .expect("gesture begins");
        assert!(matches!(
            resolve_and_prepare(&mut session, gesture, no_hit(80.0, 0.0)),
            Err(DirectBondAdmissionError::Refusal(
                DirectBondAdmissionRefusal::UnrenderableCandidate
            ))
        ));
        let after = session.snapshot().expect("after snapshot");
        assert_eq!(after.revision(), before.revision());
        assert_eq!(after.digest(), before.digest());
    }

    #[test]
    fn pointer_probe_refuses_malformed_unknown_and_stale_inputs() {
        assert_eq!(
            DirectBondViewportToScene::new(0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
            Err(DirectBondPointerProbeError::MalformedTransform)
        );
        let session = DocumentSession::load(SOURCE).expect("session");
        let unknown = DirectBondPointerProbe::new(
            0.0,
            0.0,
            frame(),
            DirectBondPointerHitState::UniqueAtom,
            Some(ferrum_document::DocumentObjectIdV1::from_entropy_bytes(
                [0xff; 16],
            )),
        )
        .expect("probe");
        assert!(matches!(
            begin_direct_bond_gesture(
                &session,
                fence(&session),
                unknown,
                DocumentBondPresentationV1::Normal(DocumentBondOrderV1::Single),
                "C".to_owned(),
                DirectBondSnapPolicyV1::free()
            ),
            Err(DirectBondAdmissionError::PointerProbe(
                DirectBondPointerProbeError::UnknownDirectAtom
            ))
        ));
        let stale = DocumentFenceV1::new(1, fence(&session).digest());
        assert!(matches!(
            begin_direct_bond_gesture(
                &session,
                stale,
                no_hit(80.0, 0.0),
                DocumentBondPresentationV1::Normal(DocumentBondOrderV1::Single),
                "C".to_owned(),
                DirectBondSnapPolicyV1::free()
            ),
            Err(DirectBondAdmissionError::PointerProbe(
                DirectBondPointerProbeError::StaleRevision
            ))
        ));
    }
}
