"""Python behavior coverage for generic visual authoring transitions."""

from __future__ import annotations

import pytest

import ferrum_chem


SOURCE = '<cdml xmlns="urn:ferrum:cdml"><standard/></cdml>'


def commit_transition(
	session: ferrum_chem.DocumentSession,
	request: ferrum_chem.SessionOperationTransitionRequest,
) -> ferrum_chem.SessionOperationResult:
	prepared = session.prepare_session_operation_transition(request)
	return session.commit_session_operation_transition(prepared)


def test_path_authoring_commits_a_created_root_through_generic_transition() -> None:
	session = ferrum_chem.DocumentSession.load(SOURCE)
	snapshot = session.snapshot()
	gesture = session.begin_presentation_path_gesture_v1(
		snapshot.revision, snapshot.digest, ferrum_chem.PresentationPathKindV1.polyline,
	)
	for point in ((0.0, 0.0), (30.0, 20.0)):
		session.add_presentation_path_gesture_point_v1(gesture, *point)
	overlay = session.preview_presentation_path_gesture_v1(gesture, None)
	assert (overlay.stroke_paint.kind, overlay.stroke_paint.role, overlay.stroke_paint.element) == (
		"theme_role", "document_foreground", None,
	)
	assert overlay.fill_paint is None
	request = session.resolve_presentation_path_gesture_v1(gesture, overlay)
	result = commit_transition(session, request)

	assert type(result.outcome) is ferrum_chem.CreatedPresentationRootOutcome
	assert result.outcome.document_object_id
	assert result.outcome.kind == ferrum_chem.CreatedPresentationRootKind.path
	assert result.observation.snapshot.revision == 1
	assert "<polyline id=\"" in result.observation.snapshot.cdml


def test_vector_preview_publishes_a_tagged_semantic_paint() -> None:
	session = ferrum_chem.DocumentSession.load(SOURCE)
	snapshot = session.snapshot()
	gesture = session.begin_presentation_vector_gesture_v1(
		snapshot.revision, snapshot.digest, ferrum_chem.PresentationVectorKindV1.rectangle, 0.0, 0.0,
	)
	preview = session.preview_presentation_vector_gesture_v1(gesture, 30.0, 20.0)
	overlay = preview.overlay

	assert (overlay.stroke_paint.kind, overlay.stroke_paint.role, overlay.stroke_paint.element) == (
		"theme_role", "document_foreground", None,
	)
	assert overlay.fill_paint is None


@pytest.mark.parametrize(
	("kind", "expected_type"),
	(
		(ferrum_chem.CurvedTerminalArrowKind.electron, "electron"),
		(ferrum_chem.CurvedTerminalArrowKind.retro, "retro"),
		(ferrum_chem.CurvedTerminalArrowKind.normal, "curved-normal"),
	),
)
def test_terminal_arrow_authoring_uses_generic_transition(kind: object, expected_type: str) -> None:
	session = ferrum_chem.DocumentSession.load(SOURCE)
	snapshot = session.snapshot()
	gesture = session.begin_curved_terminal_arrow_gesture(
		snapshot.revision, snapshot.digest, 0.0, 0.0, 20.0, 20.0, kind,
	)
	paint = session.preview_curved_terminal_arrow_gesture(gesture, 40.0, 0.0)
	request = session.resolve_curved_terminal_arrow_gesture(gesture, paint)
	result = commit_transition(session, request)

	assert type(result.outcome) is ferrum_chem.CreatedPresentationRootOutcome
	assert f'type="{expected_type}"' in result.observation.snapshot.cdml


def test_terminal_arrow_rejects_preview_for_another_kind() -> None:
	session = ferrum_chem.DocumentSession.load(SOURCE)
	snapshot = session.snapshot()
	points = (snapshot.revision, snapshot.digest, 0.0, 0.0, 20.0, 20.0)
	kind = ferrum_chem.CurvedTerminalArrowKind
	electron = session.begin_curved_terminal_arrow_gesture(*points, kind.electron)
	retro = session.begin_curved_terminal_arrow_gesture(*points, kind.retro)
	preview = session.preview_curved_terminal_arrow_gesture(retro, 40.0, 0.0)
	with pytest.raises(ferrum_chem.CurvedTerminalArrowGestureError) as captured:
		session.resolve_curved_terminal_arrow_gesture(electron, preview)
	assert captured.value.category == ferrum_chem.CurvedTerminalArrowGestureCategory.mismatched_preview
	assert session.snapshot().revision == snapshot.revision


def test_equilibrium_arrow_refuses_invalid_geometry_without_mutation() -> None:
	session = ferrum_chem.DocumentSession.load(SOURCE)
	snapshot = session.snapshot()
	gesture = session.begin_curved_equilibrium_arrow_gesture_v1(
		snapshot.revision, snapshot.digest, 0.0, 0.0, 20.0, 0.0,
	)
	with pytest.raises(ferrum_chem.CurvedEquilibriumArrowGestureError) as captured:
		session.preview_curved_equilibrium_arrow_gesture_v1(gesture, 40.0, 0.0)

	assert captured.value.category == ferrum_chem.CurvedEquilibriumArrowGestureCategoryV1.control_too_near_chord
	assert session.snapshot().revision == snapshot.revision
