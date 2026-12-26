use super::*;

#[test]
fn index_ignores_foreign_and_nested_lookalikes_but_reserves_literal_ids() {
    let index = DirectCdmlSemanticIndexV1::parse(concat!(
        "<c:cdml xmlns:c=\"urn:ferrum:cdml\" ",
        "xmlns:v=\"urn:vendor\"><v:molecule id=\"foreign-molecule\"/>",
        "<c:molecule id=\"core\"><c:atom id=\"core-atom\" name=\"C\"><c:point x=\"0\" y=\"0\"/></c:atom><v:reaction id=\"nested\"/></c:molecule>",
        "<c:reaction id=\"r\"><c:arrow idref=\"arrow\"/>",
        "<v:plus idref=\"foreign\"/></c:reaction></c:cdml>"
    ))
    .expect("fixture parses");
    assert_eq!(index.roots()[0].kind(), DirectCdmlRootKindV1::Other);
    assert_eq!(index.roots()[1].kind(), DirectCdmlRootKindV1::Molecule);
    assert_eq!(index.roots()[2].reaction_members(), ["arrow"]);
    assert!(index.reserves_identifier("foreign-molecule"));
    assert!(index.reserves_identifier("nested"));
}

#[test]
fn typed_append_uses_the_root_namespace_and_retains_direct_child_order() {
    let source = concat!(
        "<c:cdml xmlns:c=\"urn:ferrum:cdml\" ",
        "xmlns:v=\"urn:vendor\"><v:note id=\"opaque\"/>",
        "<c:molecule id=\"m\"><c:atom id=\"m-atom\" name=\"C\"><c:point x=\"0\" y=\"0\"/></c:atom></c:molecule></c:cdml>"
    );
    let candidate = append_direct_cdml_reaction_v1(
        source,
        "rxn-1",
        &[(DirectReactionRoleV1::Reactant, "m".to_owned())],
    )
    .expect("append succeeds");
    let index = DirectCdmlSemanticIndexV1::parse(&candidate).expect("candidate parses");
    assert_eq!(index.roots()[0].identifier(), Some("opaque"));
    assert_eq!(index.roots()[1].identifier(), Some("m"));
    assert_eq!(index.roots()[2].kind(), DirectCdmlRootKindV1::Reaction);
    assert_eq!(index.roots()[2].reaction_members(), ["m"]);
}

#[test]
fn reaction_definition_is_namespace_aware_and_preserves_member_order() {
    let definitions = inspect_direct_reactions_v1(concat!(
        "<c:cdml xmlns:c=\"urn:ferrum:cdml\" xmlns:v=\"urn:vendor\">",
        "<c:molecule id=\"left\"><c:atom id=\"left-atom\" name=\"C\"><c:point x=\"0\" y=\"0\"/></c:atom></c:molecule><c:molecule id=\"right\"><c:atom id=\"right-atom\" name=\"O\"><c:point x=\"1\" y=\"0\"/></c:atom></c:molecule><c:arrow id=\"a\"/>",
        "<c:reaction id=\"r\"><c:reactant idref=\"left\"/><c:product idref=\"right\"/><c:arrow idref=\"a\"/></c:reaction>",
        "<v:reaction id=\"foreign\"><v:reactant idref=\"left\"/></v:reaction>",
        "<c:molecule id=\"nested\"><c:atom id=\"nested-atom\" name=\"N\"><c:point x=\"2\" y=\"0\"/></c:atom><c:reaction id=\"nested-r\"/></c:molecule></c:cdml>"
    )).expect("fixture parses");
    assert_eq!(definitions.len(), 1);
    let definition = &definitions[0];
    assert_eq!(definition.identifier(), Some("r"));
    assert!(definition.is_strict());
    assert_eq!(
        definition
            .members()
            .iter()
            .map(DirectReactionMemberV1::identifier)
            .collect::<Vec<_>>(),
        ["left", "right", "a"]
    );
    assert_eq!(definition.members()[0].role_ordinal(), 0);
}

#[test]
fn malformed_direct_reaction_is_retained_as_display_only_definition() {
    let definitions = inspect_direct_reactions_v1("<cdml xmlns=\"urn:ferrum:cdml\"><reaction id=\"r\"><reactant idref=\"missing\"/><arrow idref=\"a\"/><arrow idref=\"a\"/></reaction><arrow id=\"a\"/></cdml>").expect("fixture parses");
    assert_eq!(definitions.len(), 1);
    assert!(!definitions[0].is_strict());
    assert!(
        definitions[0]
            .diagnostics()
            .contains(&ReactionDefinitionDiagnosticV1::MissingProducts)
    );
    assert!(
        definitions[0]
            .diagnostics()
            .contains(&ReactionDefinitionDiagnosticV1::MultipleArrows)
    );
}

#[test]
fn durable_reaction_binds_direct_typed_member_identities_in_role_order() {
    let document = TypedDocument::parse(concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\">",
        "<molecule id=\"left\"><atom id=\"left-atom\" name=\"C\"><point x=\"0\" y=\"0\"/></atom></molecule>",
        "<molecule id=\"right\"><atom id=\"right-atom\" name=\"O\"><point x=\"1\" y=\"0\"/></atom></molecule>",
        "<molecule id=\"product\"><atom id=\"product-atom\" name=\"N\"><point x=\"2\" y=\"0\"/></atom></molecule>",
        "<arrow id=\"arrow\"/><text id=\"condition\"/><plus id=\"plus\"/>",
        "<reaction id=\"reaction\"><reactant idref=\"left\"/><reactant idref=\"right\"/><product idref=\"product\"/><arrow idref=\"arrow\"/><condition idref=\"condition\"/><plus idref=\"plus\"/></reaction>",
        "</cdml>"
    ))
    .expect("fixture parses");
    let index = DirectCdmlSemanticIndexV1::from_document(&document);
    let durable = index
        .bind_durable_reactions_v1(&document)
        .expect("durable identities bind");
    let reaction = durable
        .durable_reactions_v1()
        .first()
        .expect("one direct reaction has durable semantics");

    assert!(reaction.is_strict());
    assert_eq!(
        reaction
            .members()
            .iter()
            .map(|member| (member.role(), member.role_ordinal(), member.source_order()))
            .collect::<Vec<_>>(),
        [
            (DirectReactionRoleV1::Reactant, 0, 0),
            (DirectReactionRoleV1::Reactant, 1, 1),
            (DirectReactionRoleV1::Product, 0, 2),
            (DirectReactionRoleV1::Arrow, 0, 3),
            (DirectReactionRoleV1::Condition, 0, 4),
            (DirectReactionRoleV1::Plus, 0, 5),
        ]
    );
    assert_eq!(
        document
            .resolve_document_object_id(reaction.reaction_object_id())
            .expect("durable reaction lookup succeeds")
            .expect("durable reaction resolves")
            .class(),
        TypedClass::Reaction
    );
    for member in reaction.members() {
        assert!(
            document
                .resolve_document_object_id(member.member_object_id())
                .expect("durable member lookup succeeds")
                .is_some()
        );
    }
    assert_eq!(
        durable.durable_reaction_v1(reaction.reaction_object_id()),
        Some(reaction)
    );
}

#[test]
fn durable_reactions_retain_diagnostics_but_exclude_invalid_members() {
    let document = TypedDocument::parse(concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\"><arrow id=\"a\"/>",
        "<reaction id=\"r\"><reactant idref=\"missing\"/><arrow idref=\"a\"/><arrow idref=\"a\"/></reaction></cdml>"
    ))
    .expect("fixture parses");
    let index = DirectCdmlSemanticIndexV1::from_document(&document);
    let durable = index
        .bind_durable_reactions_v1(&document)
        .expect("durable identities bind");
    let reaction = durable
        .durable_reactions_v1()
        .first()
        .expect("display-only reaction retains its durable root");

    assert!(!reaction.is_strict());
    assert!(
        reaction
            .diagnostics()
            .contains(&ReactionDefinitionDiagnosticV1::MissingProducts)
    );
    assert!(
        reaction
            .diagnostics()
            .contains(&ReactionDefinitionDiagnosticV1::MultipleArrows)
    );
    assert_eq!(reaction.members().len(), 2);
    assert!(
        reaction
            .members()
            .iter()
            .all(|member| member.role() == DirectReactionRoleV1::Arrow)
    );
}

#[test]
fn durable_reactions_exclude_foreign_and_nested_lookalikes() {
    let document = TypedDocument::parse(concat!(
        "<c:cdml xmlns:c=\"urn:ferrum:cdml\" xmlns:v=\"urn:vendor\">",
        "<c:molecule id=\"m\"><c:atom id=\"atom\" name=\"C\"><c:point x=\"0\" y=\"0\"/></c:atom><c:reaction id=\"nested\"/></c:molecule>",
        "<c:arrow id=\"a\"/><c:reaction id=\"direct\"><c:reactant idref=\"m\"/><c:product idref=\"m\"/><c:arrow idref=\"a\"/></c:reaction>",
        "<v:reaction id=\"foreign\"><v:reactant idref=\"m\"/></v:reaction></c:cdml>"
    ))
    .expect("fixture parses");
    let index = DirectCdmlSemanticIndexV1::from_document(&document);
    let durable = index
        .bind_durable_reactions_v1(&document)
        .expect("durable identities bind");
    let definitions = inspect_direct_reactions_v1(
        &document
            .to_xml()
            .expect("fixture serializes for inspection"),
    )
    .expect("serialized fixture parses");

    assert_eq!(definitions.len(), 1);
    assert_eq!(definitions[0].identifier(), Some("direct"));
    assert_eq!(durable.durable_reactions_v1().len(), 1);
}
