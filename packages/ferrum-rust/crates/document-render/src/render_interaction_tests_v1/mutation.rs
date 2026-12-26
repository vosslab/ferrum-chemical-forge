use super::*;
use ferrum_document::PresentationRootProjectionV1;

#[test]
fn structure_selection_deletes_atom_and_incident_bond_in_one_fenced_commit() {
    let source = concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"m\">",
        "<atom id=\"a\" name=\"C\"><point x=\"0\" y=\"0\"/></atom>",
        "<atom id=\"b\" name=\"O\"><point x=\"20\" y=\"0\"/></atom>",
        "<bond id=\"ab\" type=\"n1\" start=\"a\" end=\"b\"/>",
        "</molecule></cdml>",
    );
    let mut session = RenderInteractionSessionV1::new(DocumentSession::load(source).expect("load"));
    let snapshot = session.snapshot().expect("snapshot");
    let observation = session
        .observe_structure_interaction_v1(DocumentFenceV1::new(
            snapshot.revision(),
            *snapshot.digest(),
        ))
        .expect("observe");
    let atom = session
        .select_structure_interaction_v1(
            &observation,
            None,
            StructureInteractionQueryV1::Point {
                x: 0.0,
                y: 0.0,
                modifier: RenderInteractionModifierV1::Replace,
            },
        )
        .expect("atom select");
    assert_eq!(atom.targets().len(), 1);
    assert_eq!(atom.targets()[0].kind(), StructureTargetKindV1::Atom);
    let selection = session
        .select_structure_interaction_v1(
            &observation,
            Some(&atom),
            StructureInteractionQueryV1::Point {
                x: 10.0,
                y: 0.0,
                modifier: RenderInteractionModifierV1::Toggle,
            },
        )
        .expect("bond toggle");
    assert_eq!(selection.targets().len(), 2);
    let commit = session
        .commit_structure_deletion_v1(&selection)
        .expect("delete");
    assert_eq!(commit.removed_atom_count(), 1);
    assert_eq!(commit.removed_bond_count(), 1);
    assert_eq!(commit.removed_compact_group_count(), 0);
    let molecule = &commit.result().observation().projection().molecules()[0];
    assert_eq!(molecule.atoms().len(), 1);
    assert!(molecule.bonds().is_empty());
    assert!(matches!(
        session.commit_structure_deletion_v1(&selection),
        Err(RenderInteractionErrorV1::StaleRevision)
    ));
}

#[test]
fn compact_group_deletion_topology_requires_document_repair() {
    let source = concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"m\">",
        "<atom id=\"a\" name=\"C\"><point x=\"0\" y=\"0\"/></atom>",
        "<compact-group id=\"g\" version=\"1\" catalog-key=\"methyl\" attachment-index=\"0\" orientation-degrees=\"0\"><point x=\"20\" y=\"0\"/></compact-group>",
        "</molecule></cdml>",
    );
    let mut session = RenderInteractionSessionV1::new(DocumentSession::load(source).expect("load"));
    let observation = session
        .observe_structure_interaction_v1(fence(&session))
        .expect("observe");
    let selection = session
        .select_structure_interaction_v1(
            &observation,
            None,
            StructureInteractionQueryV1::Point {
                x: 20.0,
                y: 0.0,
                modifier: RenderInteractionModifierV1::Replace,
            },
        )
        .expect("select compact group");

    let error = session
        .commit_structure_deletion_v1(&selection)
        .expect_err("invalid compact topology refuses");
    assert_eq!(
        error,
        RenderInteractionErrorV1::InvalidCompactGroupDeletionTopology
    );
    assert_eq!(
        error.to_string(),
        "the compact group deletion topology requires document repair before retry"
    );
}

#[test]
fn unsupported_and_foreign_handles_are_refused_without_mutation() {
    let unsupported = "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"m\"><atom id=\"a\" name=\"C\"><point x=\"0\" y=\"0\"/><ftext><b>rich</b></ftext></atom></molecule></cdml>";
    let session =
        RenderInteractionSessionV1::new(DocumentSession::load(unsupported).expect("load"));
    let observation = session
        .observe_render_interaction_v1(fence(&session))
        .expect("observe");
    assert!(observation.roots().is_empty());
    assert_eq!(observation.exclusions().len(), 1);
    let exclusion_id = observation.exclusions()[0].document_object_id().clone();
    assert_eq!(
        observation.exclusions()[0].reason(),
        RenderInteractionExclusionReasonV1::UnrenderableDepiction
    );
    assert!(matches!(
        session.select_render_interaction_roots_v1(
            &observation,
            None,
            RenderInteractionQueryV1::Root {
                document_object_id: exclusion_id,
                modifier: RenderInteractionModifierV1::Replace,
            }
        ),
        Err(RenderInteractionErrorV1::UnrenderableDepiction)
    ));
    assert!(
        session
            .select_render_interaction_roots_v1(
                &observation,
                None,
                RenderInteractionQueryV1::Point {
                    x: 0.0,
                    y: 0.0,
                    modifier: RenderInteractionModifierV1::Replace,
                }
            )
            .expect("blank is not an excluded-root refusal")
            .is_empty()
    );
    let other = RenderInteractionSessionV1::new(DocumentSession::load(SOURCE).expect("load"));
    assert!(matches!(
        other.select_render_interaction_roots_v1(
            &observation,
            None,
            RenderInteractionQueryV1::Clear
        ),
        Err(RenderInteractionErrorV1::ForeignSession)
    ));
    assert_eq!(session.snapshot().expect("snapshot").revision(), 0);
}

#[test]
fn reaction_authoring_choices_keep_renderer_paint_order() {
    let session =
        RenderInteractionSessionV1::new(DocumentSession::load(MIXED_SOURCE).expect("load"));
    let observation = session
        .observe_render_interaction_v1(fence(&session))
        .expect("observe direct-root interaction");
    let choices = observation.reaction_authoring();
    assert_eq!(
        choices
            .choices()
            .iter()
            .map(ReactionAuthoringChoiceV1::kind)
            .collect::<Vec<_>>(),
        [
            ReactionAuthoringChoiceKindV1::Molecule,
            ReactionAuthoringChoiceKindV1::Plus,
        ]
    );
    assert_eq!(
        choices
            .choices()
            .iter()
            .map(ReactionAuthoringChoiceV1::paint_order)
            .collect::<Vec<_>>(),
        [0, 1]
    );
}

#[test]
fn mixed_molecule_and_plus_selection_moves_in_one_history_commit() {
    let mut session = RenderInteractionSessionV1::new(
        DocumentSession::load(MIXED_SOURCE).expect("mixed fixture loads"),
    );
    let observation = session
        .observe_render_interaction_v1(fence(&session))
        .expect("mixed fixture observes");
    assert_eq!(observation.roots().len(), 2);
    let molecule = session
        .select_render_interaction_roots_v1(
            &observation,
            None,
            RenderInteractionQueryV1::Point {
                x: 0.0,
                y: 0.0,
                modifier: RenderInteractionModifierV1::Replace,
            },
        )
        .expect("molecule hit");
    let selected = session
        .select_render_interaction_roots_v1(
            &observation,
            Some(&molecule),
            RenderInteractionQueryV1::Point {
                x: 40.0,
                y: 0.0,
                modifier: RenderInteractionModifierV1::Toggle,
            },
        )
        .expect("plus render-layout hit");
    assert_eq!(selected.roots().len(), 2);
    let gesture = session
        .begin_render_interaction_translation_v1(
            &selected,
            0.0,
            0.0,
            RenderInteractionSnapV1::free(),
        )
        .expect("begin mixed move");
    let _preview = session
        .preview_render_interaction_translation_v1(&gesture, 7.0, 4.0)
        .expect("preview mixed move");
    let committed = session
        .commit_render_interaction_translation_v1(gesture, 7.0, 4.0)
        .expect("one mixed session operation");
    assert_eq!(committed.result().observation().snapshot().revision(), 1);
    let projection = committed.result().observation().projection();
    assert!((projection.molecules()[0].atoms()[0].position().x() - 7.0).abs() < 0.01);
    let PresentationRootProjectionV1::Plus { plus } =
        projection.presentation_stack().entries()[0].root()
    else {
        panic!("fixture must retain plus");
    };
    assert!((plus.anchor().x() - 47.0).abs() < 0.01);
    assert!((plus.anchor().y() - 4.0).abs() < 0.01);
    assert_eq!(
        session
            .undo(1)
            .expect("one mixed undo")
            .observation()
            .snapshot()
            .revision(),
        2
    );
}
