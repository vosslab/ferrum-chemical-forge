use ferrum_geometry::drawing_standard::BOND_LENGTH_PT;

use super::*;

#[test]
fn render_plan_controls_point_marquee_translate_and_undo() {
    let mut session = RenderInteractionSessionV1::new(DocumentSession::load(SOURCE).expect("load"));
    let observation = session
        .observe_render_interaction_v1(fence(&session))
        .expect("observe");
    assert_eq!(observation.roots().len(), 2);
    let selected = session
        .select_render_interaction_roots_v1(
            &observation,
            None,
            RenderInteractionQueryV1::Point {
                x: 0.0,
                y: 0.0,
                modifier: RenderInteractionModifierV1::Replace,
            },
        )
        .expect("point hit");
    assert_eq!(selected.roots().len(), 1);
    let clipped = session
        .select_render_interaction_roots_v1(
            &observation,
            None,
            RenderInteractionQueryV1::Marquee {
                left: -1.0,
                top: -1.0,
                right: 10.0,
                bottom: 1.0,
                modifier: RenderInteractionModifierV1::Replace,
            },
        )
        .expect("marquee");
    assert!(clipped.is_empty());
    let gesture = session
        .begin_render_interaction_translation_v1(
            &selected,
            10.0,
            20.0,
            RenderInteractionSnapV1::free(),
        )
        .expect("begin");
    let preview = session
        .preview_render_interaction_translation_v1(&gesture, 14.0, 17.0)
        .expect("preview");
    assert_eq!((preview.dx(), preview.dy()), (4.0, -3.0));
    let committed = session
        .commit_render_interaction_translation_v1(gesture, 19.0, 18.0)
        .expect("commit");
    assert!(committed.changed());
    assert_eq!(committed.result().observation().snapshot().revision(), 1);
    assert_eq!(
        session
            .undo(1)
            .expect("undo")
            .observation()
            .snapshot()
            .revision(),
        2
    );
}

#[test]
fn stale_translation_gesture_preserves_current_document_and_history() {
    let mut session = RenderInteractionSessionV1::new(DocumentSession::load(SOURCE).expect("load"));
    let observation = session
        .observe_render_interaction_v1(fence(&session))
        .expect("observe stale gesture source");
    let root_id = observation.roots()[0].document_object_id().clone();
    let selection = session
        .select_render_interaction_roots_v1(
            &observation,
            None,
            RenderInteractionQueryV1::Root {
                document_object_id: root_id,
                modifier: RenderInteractionModifierV1::Replace,
            },
        )
        .expect("select stale gesture root");
    let stale_gesture = session
        .begin_render_interaction_translation_v1(
            &selection,
            0.0,
            0.0,
            RenderInteractionSnapV1::free(),
        )
        .expect("begin stale gesture");
    let _stale_preview = session
        .preview_render_interaction_translation_v1(&stale_gesture, 5.0, 0.0)
        .expect("preview stale gesture");

    let advancing_gesture = session
        .begin_render_interaction_translation_v1(
            &selection,
            0.0,
            0.0,
            RenderInteractionSnapV1::free(),
        )
        .expect("begin advancing gesture");
    let _advancing_preview = session
        .preview_render_interaction_translation_v1(&advancing_gesture, 2.0, 0.0)
        .expect("preview advancing gesture");
    session
        .commit_render_interaction_translation_v1(advancing_gesture, 2.0, 0.0)
        .expect("advance revision");
    let before = session.snapshot().expect("snapshot after advance");

    assert!(matches!(
        session.commit_render_interaction_translation_v1(stale_gesture, 5.0, 0.0),
        Err(RenderInteractionErrorV1::StaleRevision)
    ));
    assert_eq!(session.snapshot().expect("snapshot after refusal"), before);
    assert_eq!(
        session
            .undo(1)
            .expect("the one admitted commit remains undoable")
            .observation()
            .snapshot()
            .revision(),
        2
    );
}

#[test]
fn interaction_refuses_renderer_plan_with_stale_provenance() {
    let mut session =
        RenderInteractionSessionV1::new(DocumentSession::load(MIXED_SOURCE).expect("load"));
    let snapshot = session.snapshot().expect("snapshot");
    let stale_plan = ferrum_render::render_presentation_stack_v1(
        session
            .observe(snapshot.revision())
            .expect("document observation")
            .projection()
            .presentation_stack(),
    )
    .expect("current semantic stack renders");
    let observation = session
        .observe_render_interaction_v1(fence(&session))
        .expect("observe");
    let molecule_id = observation.roots()[0].document_object_id().clone();
    let selection = session
        .select_render_interaction_roots_v1(
            &observation,
            None,
            RenderInteractionQueryV1::Root {
                document_object_id: molecule_id,
                modifier: RenderInteractionModifierV1::Replace,
            },
        )
        .expect("select molecule");
    let gesture = session
        .begin_render_interaction_translation_v1(
            &selection,
            0.0,
            0.0,
            RenderInteractionSnapV1::free(),
        )
        .expect("begin translation");
    let _preview = session
        .preview_render_interaction_translation_v1(&gesture, 5.0, 0.0)
        .expect("preview translation");
    session
        .commit_render_interaction_translation_v1(gesture, 5.0, 0.0)
        .expect("advance revision");
    assert!(matches!(
        session.observe_render_interaction_with_presentation_plan_v1(fence(&session), &stale_plan),
        Err(RenderInteractionErrorV1::StaleRevision)
    ));

    let mut other = RenderInteractionSessionV1::new(
        DocumentSession::load(MIXED_SOURCE).expect("other document"),
    );
    let other_observation = other
        .observe_render_interaction_v1(fence(&other))
        .expect("other observation");
    let other_molecule_id = other_observation.roots()[0].document_object_id().clone();
    let other_selection = other
        .select_render_interaction_roots_v1(
            &other_observation,
            None,
            RenderInteractionQueryV1::Root {
                document_object_id: other_molecule_id,
                modifier: RenderInteractionModifierV1::Replace,
            },
        )
        .expect("select other molecule");
    let other_gesture = other
        .begin_render_interaction_translation_v1(
            &other_selection,
            0.0,
            0.0,
            RenderInteractionSnapV1::free(),
        )
        .expect("begin other translation");
    let _other_preview = other
        .preview_render_interaction_translation_v1(&other_gesture, 7.0, 0.0)
        .expect("preview other translation");
    other
        .commit_render_interaction_translation_v1(other_gesture, 7.0, 0.0)
        .expect("advance other revision");
    let other_snapshot = other.snapshot().expect("other snapshot");
    let other_plan = ferrum_render::render_presentation_stack_v1(
        other
            .observe(other_snapshot.revision())
            .expect("other observation")
            .projection()
            .presentation_stack(),
    )
    .expect("other semantic stack renders");
    assert!(matches!(
        session.observe_render_interaction_with_presentation_plan_v1(fence(&session), &other_plan),
        Err(RenderInteractionErrorV1::StaleDigest)
    ));
}

#[test]
fn view_hex_grid_policy_snaps_preview_delta_in_rust() {
    let session = RenderInteractionSessionV1::new(DocumentSession::load(SOURCE).expect("load"));
    let observation = session
        .observe_render_interaction_v1(fence(&session))
        .expect("observe");
    let root_id = observation.roots()[0].document_object_id().clone();
    let selection = session
        .select_render_interaction_roots_v1(
            &observation,
            None,
            RenderInteractionQueryV1::Root {
                document_object_id: root_id,
                modifier: RenderInteractionModifierV1::Replace,
            },
        )
        .expect("select");
    let raw = session
        .begin_render_interaction_translation_v1(
            &selection,
            0.0,
            0.0,
            RenderInteractionSnapV1::free(),
        )
        .expect("raw gesture");
    let snapped = session
        .begin_render_interaction_translation_v1(
            &selection,
            0.0,
            0.0,
            RenderInteractionSnapV1::with_grid_policy(
                RenderInteractionAxisV1::Free,
                RenderInteractionGridSnapPolicyV1::ViewHexGrid,
            ),
        )
        .expect("grid gesture");
    let raw_preview = session
        .preview_render_interaction_translation_v1(&raw, 38.0, 18.0)
        .expect("raw preview");
    let grid_preview = session
        .preview_render_interaction_translation_v1(&snapped, 38.0, 18.0)
        .expect("grid preview");
    assert_eq!((raw_preview.dx(), raw_preview.dy()), (38.0, 18.0));
    assert_ne!(
        (grid_preview.dx(), grid_preview.dy()),
        (raw_preview.dx(), raw_preview.dy())
    );
}

#[test]
fn view_hex_grid_snaps_the_mixed_root_anchor_after_an_off_lattice_drag() {
    let source = "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"molecule\"><atom id=\"atom\" name=\"C\"><point x=\"11\" y=\"17\"/></atom></molecule><plus id=\"plus\"><point x=\"53\" y=\"9\"/></plus></cdml>";
    let session = RenderInteractionSessionV1::new(DocumentSession::load(source).expect("load"));
    let observation = session
        .observe_render_interaction_v1(fence(&session))
        .expect("observe");
    let molecule_id = observation.roots()[0].document_object_id().clone();
    let plus_id = observation.roots()[1].document_object_id().clone();
    let molecule = session
        .select_render_interaction_roots_v1(
            &observation,
            None,
            RenderInteractionQueryV1::Root {
                document_object_id: molecule_id,
                modifier: RenderInteractionModifierV1::Replace,
            },
        )
        .expect("select molecule");
    let selection = session
        .select_render_interaction_roots_v1(
            &observation,
            Some(&molecule),
            RenderInteractionQueryV1::Root {
                document_object_id: plus_id,
                modifier: RenderInteractionModifierV1::Toggle,
            },
        )
        .expect("select mixed roots");
    let press = (7.0, 11.0);
    let release = (31.0, 23.0);
    let free = session
        .begin_render_interaction_translation_v1(
            &selection,
            press.0,
            press.1,
            RenderInteractionSnapV1::free(),
        )
        .expect("begin free gesture");
    assert_eq!(
        session
            .preview_render_interaction_translation_v1(&free, release.0, release.1)
            .expect("preview free gesture")
            .dx(),
        release.0 - press.0
    );
    let snapped = session
        .begin_render_interaction_translation_v1(
            &selection,
            press.0,
            press.1,
            RenderInteractionSnapV1::with_grid_policy(
                RenderInteractionAxisV1::Free,
                RenderInteractionGridSnapPolicyV1::ViewHexGrid,
            ),
        )
        .expect("begin snapped gesture");
    let preview = session
        .preview_render_interaction_translation_v1(&snapped, release.0, release.1)
        .expect("preview snapped gesture");
    // The authored anchor (11, 9) moves to (35, 21) before snapping.
    // Its nearest vertex on the standard grid has lattice index (2, 0).
    let expected_dx = BOND_LENGTH_PT * 3.0_f64.sqrt() - 11.0;
    let expected_dy = BOND_LENGTH_PT - 9.0;
    assert!((preview.dx() - expected_dx).abs() < 1.0e-9);
    assert_eq!(preview.dy(), expected_dy);
}

#[test]
fn view_hex_grid_exact_click_keeps_an_off_lattice_root_unchanged() {
    let source = "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"molecule\"><atom id=\"atom\" name=\"C\"><point x=\"11\" y=\"17\"/></atom></molecule></cdml>";
    let mut session = RenderInteractionSessionV1::new(DocumentSession::load(source).expect("load"));
    let observation = session
        .observe_render_interaction_v1(fence(&session))
        .expect("observe");
    let root_id = observation.roots()[0].document_object_id().clone();
    let selection = session
        .select_render_interaction_roots_v1(
            &observation,
            None,
            RenderInteractionQueryV1::Root {
                document_object_id: root_id,
                modifier: RenderInteractionModifierV1::Replace,
            },
        )
        .expect("select off-lattice root");
    let gesture = session
        .begin_render_interaction_translation_v1(
            &selection,
            7.0,
            11.0,
            RenderInteractionSnapV1::with_grid_policy(
                RenderInteractionAxisV1::Free,
                RenderInteractionGridSnapPolicyV1::ViewHexGrid,
            ),
        )
        .expect("begin grid gesture");
    let preview = session
        .preview_render_interaction_translation_v1(&gesture, 7.0, 11.0)
        .expect("preview exact click");
    assert_eq!((preview.dx(), preview.dy()), (0.0, 0.0));
    let committed = session
        .commit_render_interaction_translation_v1(gesture, 7.0, 11.0)
        .expect("commit exact click");
    assert!(!committed.changed());
    assert_eq!(committed.result().observation().snapshot().revision(), 0);
}
