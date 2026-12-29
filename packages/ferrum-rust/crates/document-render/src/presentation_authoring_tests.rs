//! End-to-end tests for resolving presentation gestures to document transitions.

use super::*;
use ferrum_document::{
    DocumentFenceV1, DocumentSession, PresentationGesturePoint2V1, PresentationPathKindV1,
    SessionOperationOutcome, SessionOperationTransitionRequest,
};

const EMPTY: &str = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07"/>"#;

fn fence(session: &DocumentSession) -> DocumentFenceV1 {
    let snapshot = session.snapshot().expect("snapshot");
    DocumentFenceV1::new(snapshot.revision(), *snapshot.digest())
}

fn point(x: f64, y: f64) -> PresentationGesturePoint2V1 {
    PresentationGesturePoint2V1::new(x, y).expect("finite point")
}

fn commit(
    session: &mut DocumentSession,
    request: SessionOperationTransitionRequest,
) -> ferrum_document::SessionOperationResult {
    let mut prepared = session
        .prepare_session_operation_transition(request)
        .expect("generic preparation");
    session
        .commit_session_operation_transition(&mut prepared)
        .expect("accepted generic commit")
}

#[test]
fn renderer_gestures_resolve_to_generic_authoring_transitions() {
    let mut session = DocumentSession::load(EMPTY).expect("session");
    let terminal = begin_curved_terminal_arrow_gesture(
        &session,
        fence(&session),
        point(0.0, 0.0),
        point(20.0, 20.0),
        ferrum_document::CurvedTerminalArrowKind::Electron,
    )
    .expect("terminal gesture");
    let terminal_preview =
        preview_curved_terminal_arrow_gesture(&session, &terminal, point(40.0, 0.0))
            .expect("terminal preview");
    let terminal_request =
        resolve_curved_terminal_arrow_gesture(&session, terminal, terminal_preview)
            .expect("terminal request");
    let terminal_result = commit(&mut session, terminal_request);
    assert!(matches!(
        terminal_result.outcome(),
        SessionOperationOutcome::CreatedPresentationRoot(_)
    ));

    let equilibrium = begin_curved_equilibrium_arrow_gesture_v1(
        &session,
        fence(&session),
        point(0.0, 20.0),
        point(50.0, 40.0),
    )
    .expect("equilibrium gesture");
    let equilibrium_preview =
        preview_curved_equilibrium_arrow_gesture_v1(&session, &equilibrium, point(100.0, 20.0))
            .expect("equilibrium preview");
    let equilibrium_request =
        resolve_curved_equilibrium_arrow_gesture_v1(&session, equilibrium, equilibrium_preview)
            .expect("equilibrium request");
    let equilibrium_result = commit(&mut session, equilibrium_request);
    assert!(matches!(
        equilibrium_result.outcome(),
        SessionOperationOutcome::CreatedPresentationRoot(_)
    ));

    let vector = begin_presentation_vector_gesture_v1(
        &session,
        fence(&session),
        PresentationVectorKindV1::Rectangle,
        point(0.0, 50.0),
    )
    .expect("vector gesture");
    let vector_preview =
        preview_presentation_vector_gesture_v1(&session, &vector, point(20.0, 70.0))
            .expect("vector preview");
    let vector_request = resolve_presentation_vector_gesture_v1(&session, vector, vector_preview)
        .expect("vector request");
    let vector_result = commit(&mut session, vector_request);
    assert!(matches!(
        vector_result.outcome(),
        SessionOperationOutcome::CreatedPresentationRoot(_)
    ));

    let mut path = begin_presentation_path_gesture_v1(
        &session,
        fence(&session),
        PresentationPathKindV1::Polyline,
    )
    .expect("path gesture");
    add_presentation_path_gesture_point_v1(&session, &mut path, point(0.0, 90.0))
        .expect("first path point");
    add_presentation_path_gesture_point_v1(&session, &mut path, point(30.0, 90.0))
        .expect("second path point");
    let path_preview = preview_incremental_presentation_path_gesture_v1(&session, &path, None)
        .expect("path preview");
    let path_request =
        resolve_incremental_presentation_path_gesture_v1(&session, path, path_preview)
            .expect("path request");
    let path_result = commit(&mut session, path_request);
    assert!(matches!(
        path_result.outcome(),
        SessionOperationOutcome::CreatedPresentationRoot(_)
    ));
    assert_eq!(path_result.observation().snapshot().revision(), 4);
}
