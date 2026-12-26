use super::*;

#[test]
fn report_records_follow_document_paint_order_not_selector_order() {
    let source = canonical_document(concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\" version=\"26.08\"><molecule id=\"first\"><atom id=\"c\" name=\"C\"><point x=\"0\" y=\"0\"/></atom></molecule>",
        "<molecule id=\"second\"><atom id=\"o\" name=\"O\"><point x=\"1\" y=\"0\"/></atom></molecule></cdml>"
    ));
    let observation = observation(&source);
    let receipt = execute_prepared_document_molecule_report_v1(
        &CompositionEngine,
        prepare_document_molecule_report_v1(&observation, &request(&observation, &[1, 0]))
            .expect("prepare"),
    )
    .expect("execute");
    assert_eq!(
        receipt
            .records()
            .iter()
            .map(|record| record.source().molecule_id().as_str())
            .collect::<Vec<_>>(),
        observation
            .projection()
            .molecules()
            .iter()
            .map(|root| root.document_object_id().as_str())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        receipt
            .records()
            .iter()
            .map(|record| record.source().document_paint_order())
            .collect::<Vec<_>>(),
        vec![0, 1]
    );
    assert_eq!(
        receipt.records()[0]
            .source()
            .authored_elements()
            .iter()
            .map(|entry| (entry.symbol(), entry.atom_count()))
            .collect::<Vec<_>>(),
        vec![("C", 1)]
    );
    assert_eq!(receipt.records()[0].source().authored_charge(), None);
    assert!(receipt.combined_composition().is_some());
}

#[test]
fn report_findings_follow_the_defined_category_order_with_authenticated_locations() {
    let observation = observation(concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"m\">",
        "<atom id=\"c\" name=\"C\" explicit_hydrogens=\"4\"><point x=\"0\" y=\"0\"/></atom>",
        "<atom id=\"o\" name=\"O\"><point x=\"1\" y=\"0\"/></atom>",
        "<text id=\"text\"><point x=\"2\" y=\"0\"/></text>",
        "<compact-group id=\"group\" version=\"1\" catalog-key=\"methyl\" attachment-index=\"0\" orientation-degrees=\"0\"><point x=\"3\" y=\"0\"/></compact-group>",
        "<bond id=\"capacity\" start=\"c\" end=\"o\" type=\"n1\"/>",
        "<bond id=\"zero\" start=\"c\" end=\"o\" type=\"n0\"/>",
        "</molecule></cdml>",
    ));
    let receipt = execute_prepared_document_molecule_report_v1(
        &CompositionEngine,
        prepare_document_molecule_report_v1(&observation, &request(&observation, &[0]))
            .expect("prepare"),
    )
    .expect("execute");
    let summary = report_summary(receipt);
    assert_eq!(
        summary.records[0]
            .findings
            .iter()
            .map(|finding| finding.code.as_str())
            .take(4)
            .collect::<Vec<_>>(),
        vec![
            "text_atom_present",
            "neutral_capacity_not_checked",
            "unexpanded_group_present",
            "zero_order_bond",
        ]
    );
    assert_eq!(
        summary.records[0].findings[0].location,
        DocumentMoleculeReportFindingLocationSummaryV1::Vertex {
            identifier: "text".to_owned(),
        }
    );
    assert_eq!(
        summary.records[0].findings[3].location,
        DocumentMoleculeReportFindingLocationSummaryV1::Bond {
            identifier: "zero".to_owned(),
        }
    );
}

#[test]
fn idless_and_untrusted_locations_remain_typed_or_refused() {
    let idless = MoleculeDiagnosticFindingV1::new(
        MoleculeDiagnosticSeverityV1::Warning,
        MoleculeDiagnosticCodeV1::UnsupportedAtomFact,
        MoleculeDiagnosticRecoveryV1::InspectStructure,
        MoleculeDiagnosticLocationV1::Atom {
            source_identifier: None,
        },
        None,
    )
    .expect("idless finding");
    let untrusted = MoleculeDiagnosticFindingV1::new(
        MoleculeDiagnosticSeverityV1::Warning,
        MoleculeDiagnosticCodeV1::UnsupportedAtomFact,
        MoleculeDiagnosticRecoveryV1::InspectStructure,
        MoleculeDiagnosticLocationV1::Atom {
            source_identifier: Some("foreign".to_owned()),
        },
        None,
    )
    .expect("identified finding");
    assert_eq!(
        authenticated_report_finding_summary_v1(None, &idless)
            .expect("idless location lowers")
            .location,
        DocumentMoleculeReportFindingLocationSummaryV1::Unaddressable {
            subject: DocumentMoleculeReportFindingSubjectSummaryV1::Atom,
        }
    );
    assert!(authenticated_report_finding_summary_v1(None, &untrusted).is_err());
}

#[test]
fn stale_fence_refuses_the_entire_request() {
    let observation = observation(
        "<cdml xmlns=\"urn:ferrum:cdml\" version=\"26.08\"><molecule id=\"m\"><atom id=\"c\" name=\"C\"><point x=\"0\" y=\"0\"/></atom></molecule></cdml>",
    );
    let request = ParsedDocumentMoleculeReportRequestV1::new(
        9,
        *observation.snapshot().digest(),
        vec![
            observation.projection().molecules()[0]
                .document_object_id()
                .clone(),
        ],
    )
    .expect("request");
    assert!(matches!(
        prepare_document_molecule_report_v1(&observation, &request),
        Err(DocumentMoleculeReportErrorV1::Inspection)
    ));
}

#[test]
fn selector_bound_rejects_before_duplicate_analysis() {
    let observation = observation(
        "<cdml xmlns=\"urn:ferrum:cdml\" version=\"26.08\"><molecule id=\"m\"><atom id=\"c\" name=\"C\"><point x=\"0\" y=\"0\"/></atom></molecule></cdml>",
    );
    let id = observation.projection().molecules()[0]
        .document_object_id()
        .clone();
    assert_eq!(
        ParsedDocumentMoleculeReportRequestV1::new(
            0,
            [0; 32],
            vec![id; MAX_MOLECULE_REPORT_SELECTORS_V1 + 1]
        ),
        Err(DocumentMoleculeReportRequestErrorV1::TooManySelectors)
    );
}
