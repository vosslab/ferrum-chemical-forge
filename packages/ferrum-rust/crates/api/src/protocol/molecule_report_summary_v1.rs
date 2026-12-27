//! Capacity evaluation, error translation, and DTO projection for molecule reports.

use ferrum_chemistry::{ChemistryError, CompositionAggregationError, MoleculeComposition};
use ferrum_document::{
    DocumentBondCapacityErrorV1, DocumentBondCapacityOutcomeV1, DocumentBondCapacityRequestV1,
    DocumentBondPresentationV1, DocumentDoubleBondCarrierMarkV1, DocumentDoubleBondConfigurationV1,
    DocumentObjectIdV1, DocumentStereoDepictionReportV1, DocumentStereoLigandV1,
    DocumentStereoSemanticReportV1, DocumentTetrahedralParityV1, SessionDocumentObservationV1,
};
use ferrum_domain::MoleculeDiagnosticRecoveryV1;

use super::super::dto::{
    DocumentMoleculeReportAggregateOmissionReasonSummaryV1,
    DocumentMoleculeReportAggregateOutcomeSummaryV1,
};
use super::super::execution::ExecutionFailureV1;
use super::super::molecule_report_diagnostics_v1::{
    MoleculeReportDiagnosticsErrorV1, finding_recovery_summary_v1,
};
use super::super::molecule_report_identifiers_v1::identifier_summary_v1;
use super::sources::ParsedDocumentMoleculeReportRequestV1;
use super::{
    DocumentMoleculeReportErrorV1, DocumentMoleculeReportRecordV1, DocumentMoleculeReportV1,
};

/// Closed document-level fact vocabulary for a molecule report.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum DocumentMoleculeReportDocumentFindingCodeV1 {
    /// Ferrum deliberately did not produce a partial combined composition.
    CombinedCompositionNotAttempted,
}

/// Exact reason that a selected collection lacks one combined composition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum DocumentMoleculeReportAggregateOmissionReasonV1 {
    /// A combined composition is meaningful only for two or more selected roots.
    FewerThanTwoSelected,
    /// At least one selected root has no complete composition receipt.
    IncompleteRecordComposition,
}

/// One bounded collection-level report finding.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct DocumentMoleculeReportDocumentFindingV1 {
    pub(super) code: DocumentMoleculeReportDocumentFindingCodeV1,
    pub(super) aggregate_omission_reason: DocumentMoleculeReportAggregateOmissionReasonV1,
    pub(super) recovery: MoleculeDiagnosticRecoveryV1,
}

impl DocumentMoleculeReportDocumentFindingV1 {
    pub(super) const fn aggregate_omission_reason(
        &self,
    ) -> DocumentMoleculeReportAggregateOmissionReasonV1 {
        self.aggregate_omission_reason
    }

    #[must_use]
    pub(super) const fn recovery(&self) -> MoleculeDiagnosticRecoveryV1 {
        self.recovery
    }
}

pub(super) fn evaluate_capacity(
    observation: &SessionDocumentObservationV1,
    request: &ParsedDocumentMoleculeReportRequestV1,
    molecule_id: &DocumentObjectIdV1,
) -> Result<DocumentBondCapacityOutcomeV1, DocumentMoleculeReportErrorV1> {
    let capacity_request = DocumentBondCapacityRequestV1::new(
        request.expected_revision,
        request.expected_digest,
        vec![molecule_id.clone()],
    )
    .map_err(|_| DocumentMoleculeReportErrorV1::Capacity)?;
    let receipt =
        ferrum_document::inspect_document_bond_capacity_v1(observation, &capacity_request)
            .map_err(map_capacity_error)?;
    receipt
        .records()
        .first()
        .map(|record| record.outcome().clone())
        .ok_or(DocumentMoleculeReportErrorV1::Capacity)
}

fn map_capacity_error(error: DocumentBondCapacityErrorV1) -> DocumentMoleculeReportErrorV1 {
    if matches!(error, DocumentBondCapacityErrorV1::ResourceAllocation) {
        DocumentMoleculeReportErrorV1::ResourceAllocation
    } else {
        DocumentMoleculeReportErrorV1::Capacity
    }
}

pub(super) fn map_chemistry_error(error: ChemistryError) -> DocumentMoleculeReportErrorV1 {
    if matches!(error, ChemistryError::ResourceExhausted { .. }) {
        DocumentMoleculeReportErrorV1::ResourceAllocation
    } else {
        DocumentMoleculeReportErrorV1::Chemistry
    }
}

pub(super) fn map_aggregate_error(
    error: CompositionAggregationError,
) -> DocumentMoleculeReportErrorV1 {
    if matches!(error, CompositionAggregationError::ResourceExhausted) {
        DocumentMoleculeReportErrorV1::ResourceAllocation
    } else {
        DocumentMoleculeReportErrorV1::Aggregate
    }
}

pub(super) fn map_diagnostics_error(
    error: MoleculeReportDiagnosticsErrorV1,
) -> DocumentMoleculeReportErrorV1 {
    if matches!(error, MoleculeReportDiagnosticsErrorV1::ResourceAllocation) {
        DocumentMoleculeReportErrorV1::ResourceAllocation
    } else if matches!(error, MoleculeReportDiagnosticsErrorV1::FindingLimit) {
        DocumentMoleculeReportErrorV1::FindingLimit
    } else {
        DocumentMoleculeReportErrorV1::Finding
    }
}

pub(super) fn map_report_error(error: DocumentMoleculeReportErrorV1) -> ExecutionFailureV1 {
    match error {
        DocumentMoleculeReportErrorV1::ResourceAllocation
        | DocumentMoleculeReportErrorV1::FindingLimit => {
            ExecutionFailureV1::resource_limit("molecule report exceeded a bounded resource limit")
        }
        DocumentMoleculeReportErrorV1::Chemistry => ExecutionFailureV1::document_invalid(
            "molecule report chemistry execution was refused".to_owned(),
        ),
        _ => ExecutionFailureV1::document_invalid("molecule report request was refused".to_owned()),
    }
}

#[cfg(test)]
pub(super) fn report_summary(
    report: DocumentMoleculeReportV1,
) -> super::super::dto::DocumentMoleculeReportSummaryV1 {
    let source_revision = report.source_revision();
    let source_digest = *report.source_digest();
    report_summary_with_source_provenance(report, source_revision, source_digest)
}

pub(super) fn report_summary_with_source_provenance(
    report: DocumentMoleculeReportV1,
    source_revision: u64,
    source_digest: [u8; 32],
) -> super::super::dto::DocumentMoleculeReportSummaryV1 {
    let aggregate = match report.combined_composition() {
        Some(composition) => DocumentMoleculeReportAggregateOutcomeSummaryV1::Complete {
            composition: composition_summary(composition),
        },
        None => {
            let finding = report
                .document_findings()
                .first()
                .expect("an omitted aggregate always has one checked omission finding");
            DocumentMoleculeReportAggregateOutcomeSummaryV1::Omitted {
                reason: match finding.aggregate_omission_reason() {
                    DocumentMoleculeReportAggregateOmissionReasonV1::FewerThanTwoSelected => {
                        DocumentMoleculeReportAggregateOmissionReasonSummaryV1::FewerThanTwoSelected
                    }
                    DocumentMoleculeReportAggregateOmissionReasonV1::IncompleteRecordComposition => {
                        DocumentMoleculeReportAggregateOmissionReasonSummaryV1::IncompleteRecordComposition
                    }
                },
                recovery: finding_recovery_summary_v1(finding.recovery()),
            }
        }
    };
    let records = report.records().iter().map(record_summary).collect();
    super::super::dto::DocumentMoleculeReportSummaryV1 {
        schema: report.schema().to_owned(),
        source_revision,
        source_digest_hex: source_digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect(),
        records,
        aggregate,
    }
}

fn record_summary(
    record: &DocumentMoleculeReportRecordV1,
) -> super::super::dto::DocumentMoleculeReportRecordSummaryV1 {
    super::super::dto::DocumentMoleculeReportRecordSummaryV1 {
        molecule_id: record.source().molecule_id().as_str().to_owned(),
        document_paint_order: record.source().document_paint_order(),
        authored_name: record.source().authored_name().map(str::to_owned),
        atom_count: record.source().atom_count(),
        bond_count: record.source().bond_count(),
        authored_charge: record.source().authored_charge(),
        authored_elements: record
            .source()
            .authored_elements()
            .iter()
            .map(
                |element| super::super::dto::DocumentMoleculeReportElementCountSummaryV1 {
                    symbol: element.symbol().to_owned(),
                    atom_count: element.atom_count(),
                },
            )
            .collect(),
        composition: record.composition().map(composition_summary),
        identifiers: identifier_summary_v1(record.identifiers()),
        neutral_bond_capacity: capacity_name(record.neutral_bond_capacity()).to_owned(),
        stereo_semantics: record.source().stereo_semantics().map(stereo_summary),
        stereo_depiction: record
            .source()
            .stereo_depiction()
            .map(stereo_depiction_summary),
        findings: record.findings().to_vec(),
    }
}

fn stereo_summary(
    report: &DocumentStereoSemanticReportV1,
) -> super::super::dto::DocumentMoleculeReportStereoSemanticsSummaryV1 {
    super::super::dto::DocumentMoleculeReportStereoSemanticsSummaryV1 {
        tetrahedral: report.tetrahedral().iter().map(|value| {
            super::super::dto::DocumentMoleculeReportTetrahedralStereoSummaryV1 {
                center: value.center(),
                ligands: std::array::from_fn(|index| match value.ligands()[index] {
                    DocumentStereoLigandV1::Atom(index) => {
                        super::super::dto::DocumentMoleculeReportStereoLigandSummaryV1::Atom { index }
                    }
                    DocumentStereoLigandV1::ExplicitHydrogen => {
                        super::super::dto::DocumentMoleculeReportStereoLigandSummaryV1::ExplicitHydrogen
                    }
                    DocumentStereoLigandV1::LonePair => {
                        super::super::dto::DocumentMoleculeReportStereoLigandSummaryV1::LonePair
                    }
                }),
                parity: match value.parity() {
                    DocumentTetrahedralParityV1::Clockwise => {
                        super::super::dto::DocumentMoleculeReportTetrahedralParitySummaryV1::Clockwise
                    }
                    DocumentTetrahedralParityV1::CounterClockwise => {
                        super::super::dto::DocumentMoleculeReportTetrahedralParitySummaryV1::CounterClockwise
                    }
                },
            }
        }).collect(),
        double_bonds: report.double_bonds().iter().map(|value| {
            super::super::dto::DocumentMoleculeReportDoubleBondStereoSummaryV1 {
                bond_index: value.bond_index(),
                start_ligand: value.start_ligand(),
                end_ligand: value.end_ligand(),
                configuration: match value.configuration() {
                    DocumentDoubleBondConfigurationV1::E => {
                        super::super::dto::DocumentMoleculeReportDoubleBondConfigurationSummaryV1::E
                    }
                    DocumentDoubleBondConfigurationV1::Z => {
                        super::super::dto::DocumentMoleculeReportDoubleBondConfigurationSummaryV1::Z
                    }
                },
            }
        }).collect(),
    }
}

fn stereo_depiction_summary(
    report: &DocumentStereoDepictionReportV1,
) -> super::super::dto::DocumentMoleculeReportStereoDepictionSummaryV1 {
    super::super::dto::DocumentMoleculeReportStereoDepictionSummaryV1 {
        directed_bonds: report.directed_bonds().iter().map(|value| {
            let (start, end) = value.endpoints();
            super::super::dto::DocumentMoleculeReportDirectedBondDepictionSummaryV1 {
                bond_index: value.bond_index(),
                start,
                end,
                presentation: match value.presentation() {
                    DocumentBondPresentationV1::SolidWedge => {
                        super::super::dto::DocumentMoleculeReportDirectedBondPresentationSummaryV1::SolidWedge
                    }
                    DocumentBondPresentationV1::HashedWedge => {
                        super::super::dto::DocumentMoleculeReportDirectedBondPresentationSummaryV1::HashedWedge
                    }
                    _ => unreachable!("document stereo depictions admit wedges only"),
                },
            }
        }).collect(),
        double_bond_carrier_marks: report.double_bond_carrier_marks().iter().map(|value| {
            super::super::dto::DocumentMoleculeReportDoubleBondCarrierMarkSummaryV1 {
                double_bond_index: value.double_bond_index(),
                carrier_bond_index: value.carrier_bond_index(),
                mark: match value.mark() {
                    DocumentDoubleBondCarrierMarkV1::Up => {
                        super::super::dto::DocumentMoleculeReportDoubleBondCarrierMarkKindSummaryV1::Up
                    }
                    DocumentDoubleBondCarrierMarkV1::Down => {
                        super::super::dto::DocumentMoleculeReportDoubleBondCarrierMarkKindSummaryV1::Down
                    }
                },
            }
        }).collect(),
    }
}

fn composition_summary(
    composition: &MoleculeComposition,
) -> super::super::dto::DocumentMoleculeReportCompositionSummaryV1 {
    let elements = composition
        .element_counts()
        .iter()
        .zip(composition.mass_percentages())
        .map(|(count, mass)| {
            debug_assert_eq!(count.key(), mass.key());
            super::super::dto::DocumentMoleculeReportCompositionElementSummaryV1 {
                symbol: count.key().symbol().to_owned(),
                isotope: count.key().isotope(),
                atom_count: count.count(),
                average_mass_contribution_da: mass.average_mass_contribution(),
                mass_percentage: mass.percentage(),
            }
        })
        .collect();
    super::super::dto::DocumentMoleculeReportCompositionSummaryV1 {
        formula: composition.formula().to_owned(),
        net_formal_charge: composition.net_formal_charge(),
        average_molecular_weight_da: composition.average_molecular_weight(),
        monoisotopic_mass_da: composition.monoisotopic_mass(),
        elements,
    }
}

fn capacity_name(value: &DocumentBondCapacityOutcomeV1) -> &'static str {
    match value {
        DocumentBondCapacityOutcomeV1::WithinCapacity { .. } => "within_capacity",
        DocumentBondCapacityOutcomeV1::ExceedsCapacity { .. } => "exceeds_capacity",
        DocumentBondCapacityOutcomeV1::NotChecked { .. } => "not_checked",
    }
}
