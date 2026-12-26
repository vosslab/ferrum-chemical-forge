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
fn typed_compact_group_exterior_bond_reaches_the_complete_document_render_plan() {
    let source = concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"molecule\">",
        "<atom id=\"anchor\" name=\"C\"><point x=\"0\" y=\"0\"/></atom>",
        "<compact-group id=\"group\" version=\"1\" catalog-key=\"methyl\" attachment-index=\"0\" orientation-degrees=\"0\"><point x=\"36\" y=\"0\"/></compact-group>",
        "<bond id=\"attachment\" start=\"anchor\" end=\"group\" type=\"n1\"/>",
        "</molecule></cdml>",
    );
    let session = RenderInteractionSessionV1::new(DocumentSession::load(source).expect("load"));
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
    let endpoint = group.bond_endpoint().expect("compact-group endpoint");
    let line = molecule
        .batches()
        .iter()
        .flat_map(|batch| batch.operations())
        .find_map(|operation| match operation {
            ferrum_render::RenderOp::Line(line) => Some(line),
            _ => None,
        })
        .expect("normal exterior line");
    assert!(
        [
            endpoint.connection_point().x(),
            endpoint.connection_point().y(),
            line.start().x(),
            line.start().y(),
            line.end().x(),
            line.end().y(),
        ]
        .into_iter()
        .all(f64::is_finite)
    );
    let observation = session
        .observe_structure_interaction_v1(fence(&session))
        .expect("interaction observation");
    assert!(observation.targets().iter().any(|target| {
        target.kind() == StructureTargetKindV1::CompactGroup
            && target.object_id() == group.target().document_object_id()
    }));
}

#[test]
fn toggled_render_roots_keep_renderer_paint_order() {
    let session = RenderInteractionSessionV1::new(DocumentSession::load(SOURCE).expect("load"));
    let observation = session
        .observe_render_interaction_v1(fence(&session))
        .expect("observe");
    let first_root_id = observation.roots()[0].document_object_id().clone();
    let second_root_id = observation.roots()[1].document_object_id().clone();
    let later = session
        .select_render_interaction_roots_v1(
            &observation,
            None,
            RenderInteractionQueryV1::Root {
                document_object_id: second_root_id,
                modifier: RenderInteractionModifierV1::Replace,
            },
        )
        .expect("select later root");
    let selection = session
        .select_render_interaction_roots_v1(
            &observation,
            Some(&later),
            RenderInteractionQueryV1::Root {
                document_object_id: first_root_id,
                modifier: RenderInteractionModifierV1::Toggle,
            },
        )
        .expect("toggle earlier root");

    assert_eq!(
        selection
            .roots()
            .iter()
            .map(RenderInteractionRootV1::paint_order)
            .collect::<Vec<_>>(),
        [0, 1]
    );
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
