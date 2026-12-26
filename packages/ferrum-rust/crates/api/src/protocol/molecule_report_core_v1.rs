//! Bounded read-only molecule report over one authenticated observation.
//!
//! This module is deliberately private to the operation protocol.  It owns the
//! report graph only until the trusted runtime callback returns; callers receive
//! the protocol DTO assembled in `dto.rs`, never a chemistry capability.

use ferrum_chemistry::{ChemEngine, MolGraph, MoleculeComposition};
use ferrum_domain::{MoleculeDiagnosticRecoveryV1, diagnose_molecule_representation_v1};
use thiserror::Error;

use ferrum_document::{
    DocumentBondCapacityOutcomeV1, DocumentObjectIdV1, SessionDocumentObservationV1,
    document_molecule_composition_graph_v1,
};

use super::dto::{DocumentMoleculeReportRequestV1, OperationProtocolOutcomeV1};
use super::execution::ExecutionFailureV1;
use super::frozen_document_snapshot_v1::FrozenDocumentSnapshotV1;
use super::molecule_report_diagnostics_v1::{
    append_composition_unavailable_finding_v1, append_graph_finding_v1, collect_report_findings_v1,
    map_diagnostic_finding_error_v1,
};
use super::molecule_report_identifiers_v1::{
    DocumentMoleculeReportIdentifiersV1, evaluate_identifiers_v1,
    unavailable_identifiers_for_missing_graph_v1,
};
use super::runtime::ChemistryRuntimeV1;

#[path = "molecule_report_sources_v1.rs"]
mod sources;
#[path = "molecule_report_summary_v1.rs"]
mod summary;

use self::sources::{
    DocumentMoleculeReportSourceV1, ParsedDocumentMoleculeReportRequestV1,
    resolve_document_molecule_sources_v1,
};
#[cfg(test)]
use self::summary::report_summary;
use self::summary::{
    DocumentMoleculeReportAggregateOmissionReasonV1, DocumentMoleculeReportDocumentFindingCodeV1,
    DocumentMoleculeReportDocumentFindingV1, evaluate_capacity, map_aggregate_error,
    map_chemistry_error, map_diagnostics_error, map_report_error,
    report_summary_with_source_provenance,
};

/// Stable report schema identifier.
const DOCUMENT_MOLECULE_REPORT_SCHEMA_V1: &str = "ferrum-document-molecule-report-v1";
/// Maximum selected roots admitted by the report core.
const MAX_MOLECULE_REPORT_SELECTORS_V1: usize = 128;
/// Maximum UTF-8 bytes in one durable selector admitted by the report core.
const MAX_MOLECULE_REPORT_SELECTOR_UTF8_BYTES_V1: usize = 2 * 1024;
/// Maximum document-level findings emitted by one report.
const MAX_MOLECULE_REPORT_DOCUMENT_FINDINGS_V1: usize = 1;

/// One fully prepared report input. This capability and its graphs never cross this module.
struct PreparedDocumentMoleculeReportV1 {
    source_revision: u64,
    source_digest: [u8; 32],
    records: Vec<PreparedReportRecordV1>,
}
struct PreparedReportRecordV1 {
    source: DocumentMoleculeReportSourceV1,
    graph: Option<MolGraph>,
    capacity: DocumentBondCapacityOutcomeV1,
    findings: Vec<super::dto::DocumentMoleculeReportFindingSummaryV1>,
}
/// One source-ordered report record.
#[derive(Clone, Debug, PartialEq)]
struct DocumentMoleculeReportRecordV1 {
    source: DocumentMoleculeReportSourceV1,
    composition: Option<MoleculeComposition>,
    identifiers: DocumentMoleculeReportIdentifiersV1,
    neutral_bond_capacity: DocumentBondCapacityOutcomeV1,
    findings: Vec<super::dto::DocumentMoleculeReportFindingSummaryV1>,
}
impl DocumentMoleculeReportRecordV1 {
    #[must_use]
    const fn source(&self) -> &DocumentMoleculeReportSourceV1 {
        &self.source
    }
    #[must_use]
    const fn composition(&self) -> Option<&MoleculeComposition> {
        self.composition.as_ref()
    }
    #[must_use]
    const fn identifiers(&self) -> &DocumentMoleculeReportIdentifiersV1 {
        &self.identifiers
    }
    #[must_use]
    const fn neutral_bond_capacity(&self) -> &DocumentBondCapacityOutcomeV1 {
        &self.neutral_bond_capacity
    }
    #[must_use]
    fn findings(&self) -> &[super::dto::DocumentMoleculeReportFindingSummaryV1] {
        &self.findings
    }
}

/// Immutable report receipt. It carries no CDML, toolkit graph, or mutation handle.
#[derive(Clone, Debug, PartialEq)]
struct DocumentMoleculeReportV1 {
    schema: &'static str,
    source_revision: u64,
    source_digest: [u8; 32],
    records: Vec<DocumentMoleculeReportRecordV1>,
    combined_composition: Option<MoleculeComposition>,
    document_findings: Vec<DocumentMoleculeReportDocumentFindingV1>,
}
impl DocumentMoleculeReportV1 {
    #[must_use]
    const fn schema(&self) -> &'static str {
        self.schema
    }
    #[cfg(test)]
    #[must_use]
    const fn source_revision(&self) -> u64 {
        self.source_revision
    }
    #[cfg(test)]
    #[must_use]
    const fn source_digest(&self) -> &[u8; 32] {
        &self.source_digest
    }
    #[must_use]
    fn records(&self) -> &[DocumentMoleculeReportRecordV1] {
        &self.records
    }
    #[must_use]
    const fn combined_composition(&self) -> Option<&MoleculeComposition> {
        self.combined_composition.as_ref()
    }
    /// Return bounded document-level facts that apply to the selected collection.
    #[must_use]
    fn document_findings(&self) -> &[DocumentMoleculeReportDocumentFindingV1] {
        &self.document_findings
    }
}

/// Authenticate source state and freeze report inputs before invoking a chemistry engine.
fn prepare_document_molecule_report_v1(
    observation: &SessionDocumentObservationV1,
    request: &ParsedDocumentMoleculeReportRequestV1,
) -> Result<PreparedDocumentMoleculeReportV1, DocumentMoleculeReportErrorV1> {
    let sources = resolve_document_molecule_sources_v1(
        observation,
        request.expected_revision,
        &request.expected_digest,
        &request.molecule_ids,
    )?;
    let snapshot = observation.snapshot();
    let mut records = Vec::new();
    records
        .try_reserve_exact(sources.len())
        .map_err(|_| DocumentMoleculeReportErrorV1::ResourceAllocation)?;
    for source in sources {
        let representation_findings = diagnose_molecule_representation_v1(&source.molecule)
            .map_err(map_diagnostic_finding_error_v1)
            .map_err(map_diagnostics_error)?;
        let capacity = evaluate_capacity(observation, request, source.source.molecule_id())?;
        let mut findings =
            collect_report_findings_v1(&source.molecule, &representation_findings, &capacity)
                .map_err(map_diagnostics_error)?;
        let graph = match document_molecule_composition_graph_v1(&source.molecule) {
            Ok(graph) => Some(graph),
            Err(error) => {
                append_graph_finding_v1(&mut findings, &source.molecule, &error)
                    .map_err(map_diagnostics_error)?;
                None
            }
        };
        records.push(PreparedReportRecordV1 {
            source: source.source,
            graph,
            capacity,
            findings,
        });
    }
    Ok(PreparedDocumentMoleculeReportV1 {
        source_revision: snapshot.revision(),
        source_digest: *snapshot.digest(),
        records,
    })
}

/// Evaluate prepared chemistry facets. Unsupported records remain records; engine failure refuses completion.
fn execute_prepared_document_molecule_report_v1(
    engine: &(impl ChemEngine + ?Sized),
    prepared: PreparedDocumentMoleculeReportV1,
) -> Result<DocumentMoleculeReportV1, DocumentMoleculeReportErrorV1> {
    let mut records = Vec::new();
    records
        .try_reserve_exact(prepared.records.len())
        .map_err(|_| DocumentMoleculeReportErrorV1::ResourceAllocation)?;
    for mut record in prepared.records {
        let composition = match record.graph.as_ref() {
            Some(graph) => match engine.molecule_composition(graph) {
                Ok(composition) => Some(composition),
                Err(error) => return Err(map_chemistry_error(error)),
            },
            None => None,
        };
        if composition.is_none() {
            append_composition_unavailable_finding_v1(&mut record.findings)
                .map_err(map_diagnostics_error)?;
        }
        let identifiers = match record.graph.as_ref() {
            Some(graph) => evaluate_identifiers_v1(engine, graph)?,
            None => unavailable_identifiers_for_missing_graph_v1(),
        };
        records.push(DocumentMoleculeReportRecordV1 {
            source: record.source,
            composition,
            identifiers,
            neutral_bond_capacity: record.capacity,
            findings: record.findings,
        });
    }
    let (combined_composition, document_findings) =
        if records.len() >= 2 && records.iter().all(|record| record.composition.is_some()) {
            let mut values = Vec::new();
            values
                .try_reserve_exact(records.len())
                .map_err(|_| DocumentMoleculeReportErrorV1::ResourceAllocation)?;
            values.extend(
                records
                    .iter()
                    .filter_map(|record| record.composition.as_ref()),
            );
            (
                Some(MoleculeComposition::combine(&values).map_err(map_aggregate_error)?),
                Vec::new(),
            )
        } else {
            let reason = if records.len() < 2 {
                DocumentMoleculeReportAggregateOmissionReasonV1::FewerThanTwoSelected
            } else {
                DocumentMoleculeReportAggregateOmissionReasonV1::IncompleteRecordComposition
            };
            let recovery = match reason {
                DocumentMoleculeReportAggregateOmissionReasonV1::FewerThanTwoSelected => {
                    MoleculeDiagnosticRecoveryV1::None
                }
                DocumentMoleculeReportAggregateOmissionReasonV1::IncompleteRecordComposition => {
                    MoleculeDiagnosticRecoveryV1::ChooseSupportedRepresentation
                }
            };
            let mut document_findings = Vec::new();
            document_findings
                .try_reserve_exact(MAX_MOLECULE_REPORT_DOCUMENT_FINDINGS_V1)
                .map_err(|_| DocumentMoleculeReportErrorV1::ResourceAllocation)?;
            document_findings.push(DocumentMoleculeReportDocumentFindingV1 {
                code: DocumentMoleculeReportDocumentFindingCodeV1::CombinedCompositionNotAttempted,
                aggregate_omission_reason: reason,
                recovery,
            });
            (None, document_findings)
        };
    Ok(DocumentMoleculeReportV1 {
        schema: DOCUMENT_MOLECULE_REPORT_SCHEMA_V1,
        source_revision: prepared.source_revision,
        source_digest: prepared.source_digest,
        records,
        combined_composition,
        document_findings,
    })
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
enum DocumentMoleculeReportRequestErrorV1 {
    #[error("molecule report requires at least one selected molecule")]
    EmptySelection,
    #[error("molecule report selection repeats a durable molecule")]
    DuplicateMolecule,
    #[error("molecule report selector exceeds the V1 byte limit")]
    SelectorTooLong,
    #[error("molecule report selection exceeds the V1 limit")]
    TooManySelectors,
}
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub(super) enum DocumentMoleculeReportErrorV1 {
    #[error("molecule report observation or direct-root resolution was refused")]
    Inspection,
    #[error("molecule report capacity evaluation was refused")]
    Capacity,
    #[error("molecule report chemistry completion was refused")]
    Chemistry,
    #[error("molecule report combined composition could not be completed")]
    Aggregate,
    #[error("molecule report diagnostic construction was refused")]
    Finding,
    #[error("molecule report exceeded the bounded finding limit")]
    FindingLimit,
    #[error("molecule report could not reserve owned storage")]
    ResourceAllocation,
    #[error("validated opaque molecule selector could not be reconstructed")]
    OpaqueIdInvariant,
}

/// Execute one request-scoped report.  The only engine borrow is lexically
/// contained in this private module and its graph-owning prepared input is
/// consumed before a DTO can leave the module.
pub(super) fn execute_document_molecule_report_v1<R: ChemistryRuntimeV1>(
    snapshot: FrozenDocumentSnapshotV1,
    request: DocumentMoleculeReportRequestV1,
    runtime: &R,
) -> Result<OperationProtocolOutcomeV1, ExecutionFailureV1> {
    let ids = request
        .molecule_ids
        .into_iter()
        .map(|value| {
            DocumentObjectIdV1::parse(value).map_err(|_| {
                ExecutionFailureV1::document_invalid(
                    "molecule_ids must contain durable direct root identifiers".to_owned(),
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let observation = snapshot.observation();
    let parsed = ParsedDocumentMoleculeReportRequestV1::new(
        observation.snapshot().revision(),
        *observation.snapshot().digest(),
        ids,
    )
    .map_err(|error| ExecutionFailureV1::document_invalid(error.to_string()))?;
    let prepared =
        prepare_document_molecule_report_v1(observation, &parsed).map_err(map_report_error)?;
    let report = runtime
        .with_engine(|engine| {
            Ok(
                execute_prepared_document_molecule_report_v1(engine, prepared)
                    .map_err(map_report_error),
            )
        })
        .map_err(|error| match error {
            super::runtime::ChemistryRuntimeErrorV1::Unavailable => {
                ExecutionFailureV1::chemistry_unavailable(
                    "chemistry runtime is unavailable".to_owned(),
                )
            }
            super::runtime::ChemistryRuntimeErrorV1::Chemistry(_) => {
                ExecutionFailureV1::document_invalid(
                    "molecule report chemistry execution was refused".to_owned(),
                )
            }
        })??;
    Ok(OperationProtocolOutcomeV1::DocumentMoleculeReport {
        report: report_summary_with_source_provenance(
            report,
            snapshot.source_revision(),
            *snapshot.source_digest(),
        ),
    })
}

#[cfg(test)]
#[path = "molecule_report_core_v1_tests.rs"]
mod tests;
