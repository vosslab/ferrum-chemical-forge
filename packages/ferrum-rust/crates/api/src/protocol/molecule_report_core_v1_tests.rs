use ferrum_chemistry::{
    ChemEngine, ChemistryError, Coordinates, KekulizeOptions, MolGraph, MoleculeComposition,
    MoleculeCompositionEntry, SmilesMolecule,
};
use ferrum_document::DocumentSession;
use ferrum_document::{
    DocumentBondOrderV1, DocumentBondPresentationV1, DocumentDirectedBondDepictionV1,
    DocumentDoubleBondCarrierMarkDepictionV1, DocumentDoubleBondCarrierMarkV1,
    DocumentDoubleBondConfigurationV1, DocumentDoubleBondStereoV1, DocumentStereoDepictionReportV1,
    DocumentStereoLigandV1, DocumentStereoSemanticReportV1, DocumentTetrahedralParityV1,
    DocumentTetrahedralStereoV1, MoleculeInsertionAtomV1, MoleculeInsertionBondV1,
    MoleculeInsertionRequestV1, MoleculeInsertionV1, Point3V1, SessionOperation,
    SessionOperationV1,
};
use ferrum_domain::{
    MoleculeDiagnosticCodeV1, MoleculeDiagnosticFindingV1, MoleculeDiagnosticLocationV1,
    MoleculeDiagnosticRecoveryV1, MoleculeDiagnosticSeverityV1, NeutralBondCapacityAtomOutcomeV1,
};

use super::super::dto::{
    DocumentMoleculeReportFindingCodeSummaryV1, DocumentMoleculeReportFindingLocationSummaryV1,
    DocumentMoleculeReportFindingRecoverySummaryV1, DocumentMoleculeReportFindingSeveritySummaryV1,
    DocumentMoleculeReportFindingSubjectSummaryV1, ProtocolResourceLimitRecoveryV1,
    ProtocolResourceLimitRefusalV1,
};
use super::super::execution::{
    canonical_protocol_envelope_json_v1,
    execute_operation_with_runtime_and_smarts_response_limit_for_test,
    execute_operation_with_runtime_v1,
};
use super::super::molecule_report_diagnostics_v1::authenticated_report_finding_summary_v1;
use super::super::runtime::{ChemistryRuntimeErrorV1, ChemistryRuntimeV1};
use super::super::{
    DocumentMoleculeReportAggregateOutcomeSummaryV1,
    DocumentMoleculeReportCompositionElementSummaryV1, DocumentMoleculeReportCompositionSummaryV1,
    OPERATION_PROTOCOL_REQUEST_SCHEMA_V1, OperationProtocolEnvelopeV1,
    OperationProtocolErrorCategoryV1, OperationProtocolOutcomeV1,
    generated_operation_protocol_schema_v1, operation_protocol_schema_v1,
};
use super::{
    DocumentMoleculeReportAggregateOmissionReasonV1, DocumentMoleculeReportErrorV1,
    DocumentMoleculeReportRequestErrorV1, MAX_MOLECULE_REPORT_SELECTORS_V1,
    ParsedDocumentMoleculeReportRequestV1, execute_prepared_document_molecule_report_v1,
    prepare_document_molecule_report_v1, report_summary,
};
use ferrum_document::DocumentBondCapacityOutcomeV1;

struct CompositionEngine;
impl ChemEngine for CompositionEngine {
    fn smiles_to_molecule(&self, _: &str) -> Result<SmilesMolecule, ChemistryError> {
        unavailable("smiles_to_molecule")
    }
    fn generate_2d_coordinates(&self, _: &MolGraph) -> Result<Coordinates, ChemistryError> {
        unavailable("generate_2d_coordinates")
    }
    fn molecule_composition(
        &self,
        graph: &MolGraph,
    ) -> Result<MoleculeComposition, ChemistryError> {
        let mut entries = Vec::new();
        for atom in graph.atoms() {
            let key =
                ferrum_chemistry::CompositionElementKey::new(atom.atomic_number(), atom.isotope());
            if let Some((_, count)) = entries.iter_mut().find(|(present, _)| *present == key) {
                *count += 1;
            } else {
                entries.push((key, 1_u64));
            }
        }
        let entries = entries
            .into_iter()
            .map(|(key, count)| {
                MoleculeCompositionEntry::new(
                    key,
                    count,
                    f64::from(key.atomic_number().get()) * count as f64,
                )
                .expect("test entry")
            })
            .collect();
        MoleculeComposition::from_entries(1, 21.0, entries).map_err(|error| {
            ChemistryError::MalformedNativeResponse {
                reason: error.to_string(),
            }
        })
    }
    fn kekulize(&self, _: &MolGraph, _: KekulizeOptions) -> Result<MolGraph, ChemistryError> {
        unavailable("kekulize")
    }
}
fn unavailable<T>(operation: &'static str) -> Result<T, ChemistryError> {
    Err(ChemistryError::OperationUnavailable { operation })
}

struct CompositionRuntime;
impl ChemistryRuntimeV1 for CompositionRuntime {
    fn with_engine<T>(
        &self,
        operation: impl FnOnce(&dyn ChemEngine) -> Result<T, ChemistryRuntimeErrorV1>,
    ) -> Result<T, ChemistryRuntimeErrorV1> {
        operation(&CompositionEngine)
    }
}
fn observation(source: &str) -> ferrum_document::SessionDocumentObservationV1 {
    DocumentSession::load(source)
        .expect("source loads")
        .observe(0)
        .expect("source projects")
}

fn canonical_document(source: &str) -> String {
    DocumentSession::load(source)
        .expect("source loads")
        .snapshot()
        .expect("source persists")
        .cdml()
        .to_owned()
}
fn request(
    observation: &ferrum_document::SessionDocumentObservationV1,
    indices: &[usize],
) -> ParsedDocumentMoleculeReportRequestV1 {
    let ids = indices
        .iter()
        .map(|index| {
            observation.projection().molecules()[*index]
                .document_object_id()
                .clone()
        })
        .collect();
    ParsedDocumentMoleculeReportRequestV1::new(
        observation.snapshot().revision(),
        *observation.snapshot().digest(),
        ids,
    )
    .expect("request")
}

fn assert_checked_in_schema_accepts_molecule_report(report: &serde_json::Value) {
    let checked_in: serde_json::Value =
        serde_json::from_str(operation_protocol_schema_v1()).expect("checked-in schema is JSON");
    assert_eq!(checked_in, generated_operation_protocol_schema_v1());
    let report_schema = serde_json::json!({
        "$ref": "#/$defs/DocumentMoleculeReportSummaryV1",
        "$defs": checked_in["$defs"].clone(),
    });
    let validator = jsonschema::validator_for(&report_schema).expect("report schema compiles");
    assert!(
        validator.is_valid(report),
        "checked-in protocol schema rejects the molecule report: {report}"
    );
}

#[path = "molecule_report_sources_v1_tests.rs"]
mod molecule_report_sources_v1_tests;
#[path = "molecule_report_summary_v1_tests.rs"]
mod molecule_report_summary_v1_tests;

#[test]
fn checked_in_schema_refuses_tetrahedral_descriptor_without_four_ligands() {
    let checked_in: serde_json::Value =
        serde_json::from_str(operation_protocol_schema_v1()).expect("checked-in schema is JSON");
    assert_eq!(checked_in, generated_operation_protocol_schema_v1());
    let tetrahedral_schema = serde_json::json!({
        "$ref": "#/$defs/DocumentMoleculeReportTetrahedralStereoSummaryV1",
        "$defs": checked_in["$defs"].clone(),
    });
    let validator = jsonschema::validator_for(&tetrahedral_schema)
        .expect("tetrahedral descriptor schema compiles");
    let invalid_descriptor = serde_json::json!({
        "center": 0,
        "ligands": [
            {"kind": "atom", "index": 1},
            {"kind": "atom", "index": 2},
            {"kind": "atom", "index": 3}
        ],
        "parity": "clockwise"
    });
    assert!(
        !validator.is_valid(&invalid_descriptor),
        "the schema must require exactly four tetrahedral ligands"
    );
}
