use super::*;

#[test]
fn snapshot_report_retains_generic_inserted_tetrahedral_and_ez_semantics() {
    let points = [
        (0.0, 0.0),
        (-60.0, -60.0),
        (-60.0, 60.0),
        (60.0, 0.0),
        (180.0, 0.0),
        (120.0, 0.0),
        (240.0, 60.0),
    ];
    let atoms = points
        .into_iter()
        .enumerate()
        .map(|(index, (x, y))| {
            MoleculeInsertionAtomV1::new(
                "C",
                Point3V1::new(x, y, 0.0).expect("finite position"),
                None,
                None,
                (index == 0).then_some(1),
            )
            .expect("valid atom")
        })
        .collect();
    let molecule = MoleculeInsertionV1::new(
        atoms,
        vec![
            MoleculeInsertionBondV1::new_with_presentation(
                0,
                1,
                DocumentBondPresentationV1::SolidWedge,
            ),
            MoleculeInsertionBondV1::new(0, 2, DocumentBondOrderV1::Single),
            MoleculeInsertionBondV1::new(0, 3, DocumentBondOrderV1::Single),
            MoleculeInsertionBondV1::new(4, 5, DocumentBondOrderV1::Double),
            MoleculeInsertionBondV1::new(4, 6, DocumentBondOrderV1::Single),
            MoleculeInsertionBondV1::new(5, 3, DocumentBondOrderV1::Single),
        ],
    )
    .expect("valid source graph");
    let semantics = DocumentStereoSemanticReportV1::new(
        vec![
            DocumentTetrahedralStereoV1::new(
                0,
                [
                    DocumentStereoLigandV1::Atom(1),
                    DocumentStereoLigandV1::Atom(2),
                    DocumentStereoLigandV1::Atom(3),
                    DocumentStereoLigandV1::ExplicitHydrogen,
                ],
                DocumentTetrahedralParityV1::Clockwise,
            )
            .expect("valid tetrahedral descriptor"),
        ],
        vec![
            DocumentDoubleBondStereoV1::new(3, 6, 3, DocumentDoubleBondConfigurationV1::Z)
                .expect("valid E/Z descriptor"),
        ],
    );
    let mut session = DocumentSession::create_empty_document_v1().expect("empty session");
    session
        .apply_document_operation_v1(
            0,
            SessionOperation::V1(SessionOperationV1::InsertMoleculeV1(
                MoleculeInsertionRequestV1::with_stereo_reports(
                    molecule,
                    Some(semantics),
                    Some(DocumentStereoDepictionReportV1::new(
                        vec![DocumentDirectedBondDepictionV1::new(
                            0,
                            0,
                            1,
                            DocumentBondPresentationV1::SolidWedge,
                        )],
                        vec![DocumentDoubleBondCarrierMarkDepictionV1::new(
                            3,
                            4,
                            DocumentDoubleBondCarrierMarkV1::Up,
                        )],
                    )),
                )
                .expect("valid stereo semantics"),
            )),
        )
        .expect("one generic insertion commits");
    let saved = session.snapshot().expect("document saves");
    let reopened = DocumentSession::load(saved.cdml()).expect("document reopens");
    let observation = reopened.observe(0).expect("reopened document observes");
    let summary = report_summary(
        execute_prepared_document_molecule_report_v1(
            &CompositionEngine,
            prepare_document_molecule_report_v1(&observation, &request(&observation, &[0]))
                .expect("snapshot report prepares"),
        )
        .expect("snapshot report executes"),
    );
    let semantics = summary.records[0]
        .stereo_semantics
        .as_ref()
        .expect("report retains semantic descriptors");
    assert_eq!(semantics.tetrahedral[0].center, 0);
    assert!(matches!(
        semantics.tetrahedral[0].ligands[3],
        super::super::super::dto::DocumentMoleculeReportStereoLigandSummaryV1::ExplicitHydrogen
    ));
    assert_eq!(semantics.double_bonds[0].bond_index, 3);
    assert_eq!(semantics.double_bonds[0].start_ligand, 6);
    assert_eq!(semantics.double_bonds[0].end_ligand, 3);
    assert!(matches!(
        semantics.double_bonds[0].configuration,
        super::super::super::dto::DocumentMoleculeReportDoubleBondConfigurationSummaryV1::Z
    ));
    let depiction = summary.records[0]
        .stereo_depiction
        .as_ref()
        .expect("report retains drawing descriptors");
    assert_eq!(depiction.directed_bonds[0].bond_index, 0);
    assert!(matches!(
        depiction.directed_bonds[0].presentation,
        super::super::super::dto::DocumentMoleculeReportDirectedBondPresentationSummaryV1::SolidWedge
    ));
    assert_eq!(depiction.double_bond_carrier_marks[0].double_bond_index, 3);
    assert_eq!(depiction.double_bond_carrier_marks[0].carrier_bond_index, 4);
    assert!(matches!(
        depiction.double_bond_carrier_marks[0].mark,
        super::super::super::dto::DocumentMoleculeReportDoubleBondCarrierMarkKindSummaryV1::Up
    ));
    assert_checked_in_schema_accepts_molecule_report(
        &serde_json::to_value(summary).expect("stereo-bearing report serializes"),
    );
}

#[test]
fn unsupported_composition_is_a_record_finding_and_prevents_partial_combined_value() {
    let observation = observation(concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\" version=\"26.08\"><molecule id=\"good\"><atom id=\"c\" name=\"C\"><point x=\"0\" y=\"0\"/></atom></molecule>",
        "<molecule id=\"unsupported\"><atom id=\"n\" name=\"N\" valency=\"3\"><point x=\"1\" y=\"0\"/></atom></molecule></cdml>"
    ));
    let receipt = execute_prepared_document_molecule_report_v1(
        &CompositionEngine,
        prepare_document_molecule_report_v1(&observation, &request(&observation, &[0, 1]))
            .expect("prepare"),
    )
    .expect("execute");
    assert!(receipt.records()[1].composition().is_none());
    assert!(receipt.records()[1].findings().iter().any(|finding| {
        finding.code == DocumentMoleculeReportFindingCodeSummaryV1::UnsupportedAtomFact
    }));
    assert!(receipt.combined_composition().is_none());
    assert!(matches!(
        receipt.document_findings(),
        [finding] if finding.aggregate_omission_reason()
            == DocumentMoleculeReportAggregateOmissionReasonV1::IncompleteRecordComposition
    ));
}

#[test]
fn capacity_outcomes_remain_report_facets() {
    let observation = observation(concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\" version=\"26.08\"><molecule id=\"within\"><atom id=\"c\" name=\"C\" explicit_hydrogens=\"4\"><point x=\"0\" y=\"0\"/></atom></molecule>",
        "<molecule id=\"exceeds\"><atom id=\"c2\" name=\"C\" explicit_hydrogens=\"4\"><point x=\"1\" y=\"0\"/></atom><atom id=\"o\" name=\"O\"><point x=\"2\" y=\"0\"/></atom><bond id=\"b\" start=\"c2\" end=\"o\" type=\"n1\"/></molecule>",
        "<molecule id=\"unchecked\"><atom id=\"x\" name=\"P\"><point x=\"3\" y=\"0\"/></atom></molecule></cdml>"
    ));
    let receipt = execute_prepared_document_molecule_report_v1(
        &CompositionEngine,
        prepare_document_molecule_report_v1(&observation, &request(&observation, &[0, 1, 2]))
            .expect("prepare"),
    )
    .expect("execute");
    assert!(
        matches!(receipt.records()[0].neutral_bond_capacity(), DocumentBondCapacityOutcomeV1::WithinCapacity { atoms } if matches!(atoms[0].outcome, NeutralBondCapacityAtomOutcomeV1::WithinCapacity { .. }))
    );
    assert!(matches!(
        receipt.records()[1].neutral_bond_capacity(),
        DocumentBondCapacityOutcomeV1::ExceedsCapacity { .. }
    ));
    assert!(matches!(
        receipt.records()[2].neutral_bond_capacity(),
        DocumentBondCapacityOutcomeV1::NotChecked { .. }
    ));
}

#[test]
fn clean_report_serializes_empty_structured_findings() {
    let observation = observation(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"m\"><atom id=\"c\" name=\"C\"><point x=\"0\" y=\"0\"/></atom></molecule></cdml>",
    );
    let receipt = execute_prepared_document_molecule_report_v1(
        &CompositionEngine,
        prepare_document_molecule_report_v1(&observation, &request(&observation, &[0]))
            .expect("prepare"),
    )
    .expect("execute");
    let rendered = serde_json::to_value(report_summary(receipt)).expect("DTO serializes");
    assert_eq!(rendered["records"][0]["findings"], serde_json::json!([]));
}

#[test]
fn finding_receipt_maps_complete_closed_domain_facts() {
    let finding = MoleculeDiagnosticFindingV1::new(
        MoleculeDiagnosticSeverityV1::Error,
        MoleculeDiagnosticCodeV1::InvalidElement,
        MoleculeDiagnosticRecoveryV1::CorrectChemicalFacts,
        MoleculeDiagnosticLocationV1::Root,
        Some("unrecognized element symbol"),
    )
    .expect("bounded finding");
    let summary = authenticated_report_finding_summary_v1(None, &finding).expect("root maps");
    assert_eq!(
        (
            summary.severity,
            summary.code,
            summary.recovery,
            summary.detail.as_deref()
        ),
        (
            DocumentMoleculeReportFindingSeveritySummaryV1::Error,
            DocumentMoleculeReportFindingCodeSummaryV1::InvalidElement,
            DocumentMoleculeReportFindingRecoverySummaryV1::CorrectChemicalFacts,
            Some("unrecognized element symbol"),
        )
    );
    assert_eq!(
        summary.location,
        DocumentMoleculeReportFindingLocationSummaryV1::Root
    );
}

#[test]
fn receipt_serialization_has_no_legacy_finding_codes() {
    let observation = observation(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"m\"><atom id=\"c\" name=\"C\"><point x=\"0\" y=\"0\"/></atom></molecule></cdml>",
    );
    let receipt = execute_prepared_document_molecule_report_v1(
        &CompositionEngine,
        prepare_document_molecule_report_v1(&observation, &request(&observation, &[0]))
            .expect("prepare"),
    )
    .expect("execute");
    let rendered = serde_json::to_value(report_summary(receipt)).expect("DTO serializes");
    assert!(rendered["records"][0].get("finding_codes").is_none());
}

#[test]
fn one_selected_record_explains_why_combined_composition_is_absent() {
    let observation = observation(
        "<cdml xmlns=\"urn:ferrum:cdml\" version=\"26.08\"><molecule id=\"m\"><atom id=\"c\" name=\"C\"><point x=\"0\" y=\"0\"/></atom></molecule></cdml>",
    );
    let receipt = execute_prepared_document_molecule_report_v1(
        &CompositionEngine,
        prepare_document_molecule_report_v1(&observation, &request(&observation, &[0]))
            .expect("prepare"),
    )
    .expect("execute");
    assert!(matches!(
        receipt.document_findings(),
        [finding] if finding.aggregate_omission_reason()
            == DocumentMoleculeReportAggregateOmissionReasonV1::FewerThanTwoSelected
    ));
}

#[test]
fn protocol_maps_literal_isotope_aware_report_facts_without_runtime_detail() {
    let source = canonical_document(concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"first\"><atom id=\"c\" name=\"C\" charge=\"1\" isotope=\"13\">",
        "<point x=\"0\" y=\"0\"/></atom></molecule><molecule id=\"second\"><atom id=\"o\" name=\"O\" charge=\"1\">",
        "<point x=\"1\" y=\"0\"/></atom></molecule></cdml>"
    ));
    let observation = observation(&source);
    let digest: String = observation
        .snapshot()
        .digest()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let ids: Vec<String> = observation
        .projection()
        .molecules()
        .iter()
        .map(|root| root.document_object_id().as_str().to_owned())
        .collect();
    let request = serde_json::json!({
        "schema": OPERATION_PROTOCOL_REQUEST_SCHEMA_V1,
        "request_id": "molecule-report",
        "operation": {
            "kind": "document.molecule.report.v1",
            "snapshot": {"cdml": source, "revision": 0, "digest_hex": digest},
            "molecule_ids": ids
        }
    });
    let response = execute_operation_with_runtime_v1(&request.to_string(), &CompositionRuntime)
        .expect("valid protocol JSON");
    let OperationProtocolEnvelopeV1::Success(response) = response else {
        panic!("report should complete with the injected test runtime");
    };
    let OperationProtocolOutcomeV1::DocumentMoleculeReport { report } = response.outcome else {
        panic!("molecule report outcome expected");
    };
    let isotope_carbon = DocumentMoleculeReportCompositionSummaryV1 {
        formula: "[13C]+".to_owned(),
        net_formal_charge: 1,
        average_molecular_weight_da: 6.0,
        monoisotopic_mass_da: 21.0,
        elements: vec![DocumentMoleculeReportCompositionElementSummaryV1 {
            symbol: "C".to_owned(),
            isotope: Some(13),
            atom_count: 1,
            average_mass_contribution_da: 6.0,
            mass_percentage: 100.0,
        }],
    };
    let oxygen = DocumentMoleculeReportCompositionSummaryV1 {
        formula: "O+".to_owned(),
        net_formal_charge: 1,
        average_molecular_weight_da: 8.0,
        monoisotopic_mass_da: 21.0,
        elements: vec![DocumentMoleculeReportCompositionElementSummaryV1 {
            symbol: "O".to_owned(),
            isotope: None,
            atom_count: 1,
            average_mass_contribution_da: 8.0,
            mass_percentage: 100.0,
        }],
    };
    let combined = DocumentMoleculeReportCompositionSummaryV1 {
        formula: "[13C]O+2".to_owned(),
        net_formal_charge: 2,
        average_molecular_weight_da: 14.0,
        monoisotopic_mass_da: 42.0,
        elements: vec![
            DocumentMoleculeReportCompositionElementSummaryV1 {
                symbol: "C".to_owned(),
                isotope: Some(13),
                atom_count: 1,
                average_mass_contribution_da: 6.0,
                mass_percentage: 42.857_142_857_142_854,
            },
            DocumentMoleculeReportCompositionElementSummaryV1 {
                symbol: "O".to_owned(),
                isotope: None,
                atom_count: 1,
                average_mass_contribution_da: 8.0,
                mass_percentage: 57.142_857_142_857_14,
            },
        ],
    };
    assert_eq!(report.records[0].composition, Some(isotope_carbon));
    assert_eq!(report.records[1].composition, Some(oxygen));
    assert_eq!(
        report.aggregate,
        DocumentMoleculeReportAggregateOutcomeSummaryV1::Complete {
            composition: combined,
        }
    );
    let rendered = serde_json::to_string(&report).expect("DTO serializes");
    assert!(!rendered.contains("<cdml xmlns=\"urn:ferrum:cdml\""));
    assert!(!rendered.contains("adapter"));
}

#[test]
fn aggregate_outcome_serializes_closed_branches_and_refuses_impossible_states() {
    let complete = serde_json::json!({
        "kind": "complete",
        "composition": {
            "formula": "[13C]+",
            "net_formal_charge": 1,
            "average_molecular_weight_da": 6.0,
            "monoisotopic_mass_da": 21.0,
            "elements": [{
                "symbol": "C",
                "isotope": 13,
                "atom_count": 1,
                "average_mass_contribution_da": 6.0,
                "mass_percentage": 100.0
            }]
        }
    });
    let omitted = serde_json::json!({
        "kind": "omitted",
        "reason": "incomplete_record_composition",
        "recovery": "choose_supported_representation"
    });
    let complete_outcome =
        serde_json::from_value::<DocumentMoleculeReportAggregateOutcomeSummaryV1>(complete.clone())
            .expect("complete aggregate decodes");
    let omitted_outcome =
        serde_json::from_value::<DocumentMoleculeReportAggregateOutcomeSummaryV1>(omitted.clone())
            .expect("closed omitted aggregate decodes");
    assert_eq!(
        serde_json::to_value(complete_outcome).expect("complete reserializes"),
        complete
    );
    assert_eq!(
        serde_json::to_value(omitted_outcome).expect("omitted reserializes"),
        omitted
    );
    for invalid in [
        serde_json::json!({
            "kind": "complete",
            "composition": {"formula": "C", "net_formal_charge": 0,
                "average_molecular_weight_da": 12.0, "monoisotopic_mass_da": 12.0,
                "elements": []},
            "reason": "fewer_than_two_selected"
        }),
        serde_json::json!({
            "kind": "omitted",
            "reason": "not_a_protocol_reason"
        }),
        serde_json::json!({
            "kind": "omitted",
            "reason": "fewer_than_two_selected",
            "composition": {"formula": "C", "net_formal_charge": 0,
                "average_molecular_weight_da": 12.0, "monoisotopic_mass_da": 12.0,
                "elements": []}
        }),
    ] {
        assert!(
            serde_json::from_value::<DocumentMoleculeReportAggregateOutcomeSummaryV1>(invalid)
                .is_err()
        );
    }
}

#[test]
fn mapper_serializes_both_closed_aggregate_omissions() {
    let one = observation(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"one\"><atom id=\"c\" name=\"C\"><point x=\"0\" y=\"0\"/></atom></molecule></cdml>",
    );
    let one_receipt = execute_prepared_document_molecule_report_v1(
        &CompositionEngine,
        prepare_document_molecule_report_v1(&one, &request(&one, &[0])).expect("one prepares"),
    )
    .expect("one executes");
    let incomplete = observation(concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"good\"><atom id=\"c\" name=\"C\"><point x=\"0\" y=\"0\"/></atom></molecule>",
        "<molecule id=\"unsupported\"><atom id=\"n\" name=\"N\" valency=\"3\"><point x=\"1\" y=\"0\"/></atom></molecule></cdml>"
    ));
    let incomplete_receipt = execute_prepared_document_molecule_report_v1(
        &CompositionEngine,
        prepare_document_molecule_report_v1(&incomplete, &request(&incomplete, &[0, 1]))
            .expect("incomplete prepares"),
    )
    .expect("incomplete executes");
    assert_eq!(
        serde_json::to_value(report_summary(one_receipt)).expect("one serializes")["aggregate"],
        serde_json::json!({
            "kind": "omitted",
            "reason": "fewer_than_two_selected",
            "recovery": "none"
        })
    );
    assert_eq!(
        serde_json::to_value(report_summary(incomplete_receipt)).expect("incomplete serializes")["aggregate"],
        serde_json::json!({
            "kind": "omitted",
            "reason": "incomplete_record_composition",
            "recovery": "choose_supported_representation"
        })
    );
}

#[test]
fn protocol_missing_runtime_is_a_redacted_chemistry_refusal() {
    let source = canonical_document(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"m\"><atom id=\"c\" name=\"C\"><point x=\"0\" y=\"0\"/></atom></molecule></cdml>",
    );
    let observation = observation(&source);
    let digest: String = observation
        .snapshot()
        .digest()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let id = observation.projection().molecules()[0]
        .document_object_id()
        .as_str()
        .to_owned();
    let request = serde_json::json!({
        "schema": OPERATION_PROTOCOL_REQUEST_SCHEMA_V1,
        "request_id": "missing-runtime",
        "operation": {"kind": "document.molecule.report.v1",
            "snapshot": {"cdml": source, "revision": 0, "digest_hex": digest}, "molecule_ids": [id]}
    });
    let response = super::super::super::execution::execute_operation_v1(&request.to_string())
        .expect("valid protocol JSON");
    let OperationProtocolEnvelopeV1::Error(response) = response else {
        panic!("missing runtime must refuse");
    };
    assert_eq!(
        response.error.category,
        OperationProtocolErrorCategoryV1::ChemistryUnavailable
    );
    assert!(!response.error.message.contains("path"));
}

#[test]
fn detached_protocol_report_preserves_nonzero_snapshot_provenance_and_document_paint_order() {
    let source = canonical_document(concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"first\"><atom id=\"c\" name=\"C\"><point x=\"0\" y=\"0\"/></atom></molecule>",
        "<molecule id=\"second\"><atom id=\"o\" name=\"O\"><point x=\"1\" y=\"0\"/></atom></molecule></cdml>"
    ));
    let observation = observation(&source);
    let digest: String = observation
        .snapshot()
        .digest()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let ids: Vec<String> = observation
        .projection()
        .molecules()
        .iter()
        .rev()
        .map(|root| root.document_object_id().as_str().to_owned())
        .collect();
    let request = serde_json::json!({
        "schema": OPERATION_PROTOCOL_REQUEST_SCHEMA_V1,
        "request_id": "nonzero-report-snapshot",
        "operation": {
            "kind": "document.molecule.report.v1",
            "snapshot": {"cdml": source, "revision": 7, "digest_hex": digest},
            "molecule_ids": ids,
        }
    });
    let envelope = execute_operation_with_runtime_v1(&request.to_string(), &CompositionRuntime)
        .expect("valid report request");
    let OperationProtocolEnvelopeV1::Success(response) = envelope else {
        panic!("verified snapshot must report");
    };
    let OperationProtocolOutcomeV1::DocumentMoleculeReport { report } = response.outcome else {
        panic!("report outcome expected");
    };
    assert_eq!(report.source_revision, 7);
    assert_eq!(report.source_digest_hex, digest);
    assert_eq!(
        report
            .records
            .iter()
            .map(|record| record.molecule_id.as_str())
            .collect::<Vec<_>>(),
        observation
            .projection()
            .molecules()
            .iter()
            .map(|root| root.document_object_id().as_str())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        report
            .records
            .iter()
            .map(|record| record.document_paint_order)
            .collect::<Vec<_>>(),
        vec![0, 1]
    );
}

#[test]
fn detached_protocol_report_refuses_a_digest_that_does_not_authenticate_cdml() {
    let source = canonical_document(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"m\"><atom id=\"c\" name=\"C\"><point x=\"0\" y=\"0\"/></atom></molecule></cdml>",
    );
    let observation = observation(&source);
    let molecule_id = observation.projection().molecules()[0]
        .document_object_id()
        .as_str()
        .to_owned();
    let request = serde_json::json!({
        "schema": OPERATION_PROTOCOL_REQUEST_SCHEMA_V1,
        "request_id": "invalid-report-snapshot",
        "operation": {
            "kind": "document.molecule.report.v1",
            "snapshot": {"cdml": source, "revision": 4, "digest_hex": "00".repeat(32)},
            "molecule_ids": [molecule_id],
        }
    });
    let envelope = execute_operation_with_runtime_v1(&request.to_string(), &CompositionRuntime)
        .expect("valid protocol JSON");
    let OperationProtocolEnvelopeV1::Error(response) = envelope else {
        panic!("mismatched digest must refuse");
    };
    assert_eq!(
        response.error.category,
        OperationProtocolErrorCategoryV1::DocumentInvalid
    );
    assert_eq!(
        response.error.operation,
        Some(super::super::super::ProtocolOperationKindV1::DocumentMoleculeReport)
    );
}

#[test]
fn detached_protocol_report_uses_the_shared_final_envelope_budget() {
    let source = canonical_document(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"m\"><atom id=\"c\" name=\"C\"><point x=\"0\" y=\"0\"/></atom></molecule></cdml>",
    );
    let observation = observation(&source);
    let digest: String = observation
        .snapshot()
        .digest()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let molecule_id = observation.projection().molecules()[0]
        .document_object_id()
        .as_str()
        .to_owned();
    let request = serde_json::json!({
        "schema": OPERATION_PROTOCOL_REQUEST_SCHEMA_V1,
        "request_id": "bounded-report",
        "operation": {
            "kind": "document.molecule.report.v1",
            "snapshot": {"cdml": source, "revision": 0, "digest_hex": digest},
            "molecule_ids": [molecule_id],
        }
    });
    let limit = 512;
    let envelope = execute_operation_with_runtime_and_smarts_response_limit_for_test(
        &request.to_string(),
        &CompositionRuntime,
        limit,
    )
    .expect("valid protocol JSON");
    let OperationProtocolEnvelopeV1::Error(response) = &envelope else {
        panic!("small shared response budget must refuse the report");
    };
    assert_eq!(
        response.error.category,
        OperationProtocolErrorCategoryV1::ResourceLimit
    );
    assert_eq!(response.error.message, "response_size_exceeded");
    assert!(matches!(
        response.error.resource_limit,
        Some(ProtocolResourceLimitRefusalV1 {
            reason: super::super::super::ProtocolResourceLimitReasonV1::ResponseSizeExceeded,
            recovery: ProtocolResourceLimitRecoveryV1::ReduceRequestedResult,
        })
    ));
    assert!(
        canonical_protocol_envelope_json_v1(&envelope)
            .expect("final envelope serializes")
            .len()
            <= limit
    );
}
