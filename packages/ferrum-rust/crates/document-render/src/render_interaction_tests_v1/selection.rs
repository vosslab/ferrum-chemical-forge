use super::*;

#[test]
fn structural_line_hit_and_marquee_follow_the_rendered_stroke_not_its_box() {
    let source = concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"m\">",
        "<atom id=\"a\" name=\"C\"><point x=\"0\" y=\"0\"/></atom>",
        "<atom id=\"b\" name=\"O\"><point x=\"20\" y=\"20\"/></atom>",
        "<bond id=\"ab\" type=\"n1\" start=\"a\" end=\"b\"/>",
        "</molecule></cdml>",
    );
    let session = RenderInteractionSessionV1::new(DocumentSession::load(source).expect("load"));
    let observation = session
        .observe_structure_interaction_v1(fence(&session))
        .expect("observe");
    let corner = session
        .select_structure_interaction_v1(
            &observation,
            None,
            StructureInteractionQueryV1::Point {
                x: 1.0,
                y: 19.0,
                modifier: RenderInteractionModifierV1::Replace,
            },
        )
        .expect("corner query");
    assert!(corner.is_empty());
    let line = session
        .select_structure_interaction_v1(
            &observation,
            None,
            StructureInteractionQueryV1::Point {
                x: 10.0,
                y: 10.0,
                modifier: RenderInteractionModifierV1::Replace,
            },
        )
        .expect("line query");
    assert!(
        line.targets()
            .iter()
            .any(|target| target.kind() == StructureTargetKindV1::Bond)
    );
    // The final clipped diagonal reaches the proven point at (10, 10), so a
    // marquee ending before that point excludes a verified portion of the
    // painted stroke.  This guards stroke containment rather than the raw
    // atom-to-atom bounding box.
    let clipped = session
        .select_structure_interaction_v1(
            &observation,
            None,
            StructureInteractionQueryV1::Marquee {
                left: 0.0,
                top: 0.0,
                right: 9.0,
                bottom: 9.0,
                modifier: RenderInteractionModifierV1::Replace,
            },
        )
        .expect("clipped marquee");
    assert!(
        !clipped
            .targets()
            .iter()
            .any(|target| target.kind() == StructureTargetKindV1::Bond)
    );
    let contained = session
        .select_structure_interaction_v1(
            &observation,
            None,
            StructureInteractionQueryV1::Marquee {
                left: 0.0,
                top: 0.0,
                right: 20.0,
                bottom: 20.0,
                modifier: RenderInteractionModifierV1::Replace,
            },
        )
        .expect("stroke-contained marquee");
    assert!(
        contained
            .targets()
            .iter()
            .any(|target| target.kind() == StructureTargetKindV1::Bond)
    );
}

#[test]
fn compact_group_render_primitive_is_visible_and_selectable_without_changing_atom_selection() {
    let source = concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"molecule\">",
        "<atom id=\"atom\" name=\"C\"><point x=\"0\" y=\"0\"/></atom>",
        "<compact-group id=\"group\" version=\"1\" catalog-key=\"methyl\" attachment-index=\"0\" orientation-degrees=\"45\"><point x=\"36\" y=\"18\"/></compact-group>",
        "</molecule></cdml>",
    );
    let session = RenderInteractionSessionV1::new(DocumentSession::load(source).expect("load"));
    let snapshot = session.snapshot().expect("snapshot");
    let rendered = session
        .observe_render_v2(snapshot.revision())
        .expect("render");
    let plan = rendered
        .resolved()
        .molecule_plans()
        .first()
        .expect("molecule plan");
    let primitive = plan
        .compact_group_primitives()
        .first()
        .expect("typed compact-group render primitive");
    let bounds = primitive.bounds();
    assert!(
        [
            bounds.min_x(),
            bounds.min_y(),
            bounds.max_x(),
            bounds.max_y()
        ]
        .into_iter()
        .all(f64::is_finite)
    );
    assert!(bounds.min_x() < bounds.max_x() && bounds.min_y() < bounds.max_y());

    let observation = session
        .observe_structure_interaction_v1(fence(&session))
        .expect("interaction observation");
    let group = observation
        .targets()
        .iter()
        .find(|target| target.kind() == StructureTargetKindV1::CompactGroup)
        .expect("visible compact-group target");
    let group_bounds = group.bounds();
    let selected_group = session
        .select_structure_interaction_v1(
            &observation,
            None,
            StructureInteractionQueryV1::Point {
                x: (group_bounds.left() + group_bounds.right()) / 2.0,
                y: (group_bounds.top() + group_bounds.bottom()) / 2.0,
                modifier: RenderInteractionModifierV1::Replace,
            },
        )
        .expect("group selection");
    assert_eq!(selected_group.targets().len(), 1);
    assert_eq!(
        selected_group.targets()[0].kind(),
        StructureTargetKindV1::CompactGroup
    );
    assert_eq!(selected_group.targets()[0].object_id(), group.object_id());

    let selected_atom = session
        .select_structure_interaction_v1(
            &observation,
            None,
            StructureInteractionQueryV1::Point {
                x: 0.0,
                y: 0.0,
                modifier: RenderInteractionModifierV1::Replace,
            },
        )
        .expect("atom selection");
    assert_eq!(selected_atom.targets().len(), 1);
    assert_eq!(
        selected_atom.targets()[0].kind(),
        StructureTargetKindV1::Atom
    );
}

#[test]
fn attached_compact_group_uses_the_document_drawing_standard() {
    use ferrum_document::{
        AttachCompactGroupV1, AttachedCompactGroupReleaseV1, AttachedCompactGroupTargetV1,
        CompactGroupCatalogKeyV1,
    };
    use ferrum_render::{RenderBatchContentV4, RenderOp};

    let source = concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\"><standard font_size=\"20\" line_width=\"3\"/><molecule id=\"molecule\">",
        "<atom id=\"anchor\" name=\"C\"><point x=\"0\" y=\"0\"/></atom>",
        "</molecule></cdml>",
    );
    let mut document = DocumentSession::load(source).expect("load");
    let snapshot = document.snapshot().expect("snapshot");
    let observation = document.observe(snapshot.revision()).expect("observe");
    let molecule = &observation.projection().molecules()[0];
    let target = AttachedCompactGroupTargetV1::new(
        molecule.document_object_id().clone(),
        molecule.atoms()[0].document_object_id().clone(),
    );
    let request = AttachCompactGroupV1::new(
        CompactGroupCatalogKeyV1::Methyl,
        AttachedCompactGroupReleaseV1::new(1.0, 0.0).expect("short release"),
    );
    let mut pending = document
        .prepare_attach_compact_group_v1(
            DocumentFenceV1::new(snapshot.revision(), *snapshot.digest()),
            target,
            request,
        )
        .expect("the group snaps far enough away to attach");
    document
        .commit_attach_compact_group_v1(&mut pending)
        .expect("commit");
    let session = RenderInteractionSessionV1::new(document);
    let snapshot = session.snapshot().expect("snapshot");
    let rendered = session
        .observe_render_v2(snapshot.revision())
        .expect("render");
    let molecule = rendered
        .resolved()
        .molecule_plans()
        .first()
        .expect("molecule render plan");
    let group = molecule
        .compact_group_primitives()
        .first()
        .expect("visible compact-group primitive");
    let operations = group.batch().operations();
    let [RenderOp::Line(marker), RenderOp::Text(label)] = operations.as_slice() else {
        panic!("expected the compact-group marker and label");
    };
    assert_eq!(label.size().get(), 20.0);
    assert_eq!(marker.width().get(), 3.0);
    assert_eq!(group.bounds().min_x(), marker.end().x() - 1.5);

    let endpoint = group.bond_endpoint().expect("compact-group endpoint");
    let line = molecule
        .batches()
        .iter()
        .filter(|batch| matches!(batch.content(), RenderBatchContentV4::Bond(_)))
        .flat_map(|batch| batch.operations())
        .find_map(|operation| match operation {
            RenderOp::Line(line) => Some(line),
            _ => None,
        })
        .expect("normal exterior line");
    assert_eq!(line.width(), marker.width());
    assert_eq!(line.end(), endpoint.connection_point());
    assert!(line.start().x() < line.end().x());
    let observation = session
        .observe_structure_interaction_v1(fence(&session))
        .expect("interaction observation");
    assert!(observation.targets().iter().any(|target| {
        target.kind() == StructureTargetKindV1::CompactGroup
            && target.object_id() == group.target().document_object_id()
    }));
}

#[test]
fn fragment_member_idref_does_not_exclude_renderable_root() {
    let opaque_declaration_collision = "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"m\"><atom id=\"a\" name=\"C\"><point x=\"0\" y=\"0\"/></atom></molecule><extension><fragment><bond id=\"m\"/></fragment></extension></cdml>";
    assert!(DocumentSession::load(opaque_declaration_collision).is_err());
    let source = "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"m\"><atom id=\"a\" name=\"C\"><point x=\"0\" y=\"0\"/></atom><fragment id=\"fragment\"><bond id=\"m\"/></fragment></molecule></cdml>";
    let mut session = RenderInteractionSessionV1::new(
        DocumentSession::load(source).expect("fragment reference fixture loads"),
    );
    let observation = session
        .observe_render_interaction_v1(fence(&session))
        .expect("fragment reference fixture observes");
    assert_eq!(observation.roots().len(), 1);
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
        .expect("IDREF does not make molecule ambiguous");
    let gesture = session
        .begin_render_interaction_translation_v1(
            &selection,
            0.0,
            0.0,
            RenderInteractionSnapV1::free(),
        )
        .expect("begin move");
    let _preview = session
        .preview_render_interaction_translation_v1(&gesture, 3.0, 0.0)
        .expect("preview move");
    assert_eq!(
        session
            .commit_render_interaction_translation_v1(gesture, 3.0, 0.0)
            .expect("IDREF-safe move commits")
            .result()
            .observation()
            .snapshot()
            .revision(),
        1
    );
}
