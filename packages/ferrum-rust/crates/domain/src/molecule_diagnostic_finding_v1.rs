//! Closed, bounded chemistry diagnostic facts safe for document reports.

use thiserror::Error;

/// Maximum UTF-8 bytes retained in an optional diagnostic detail.
pub const MAX_MOLECULE_DIAGNOSTIC_DETAIL_BYTES_V1: usize = 256;

/// Stable severity for a report finding.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MoleculeDiagnosticSeverityV1 {
    /// Informational observation about the source representation.
    Info,
    /// Condition worth reviewing in the current molecule.
    Warning,
    /// Condition that prevents a requested analysis or lowering.
    Error,
}

/// Closed V1 finding code vocabulary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MoleculeDiagnosticCodeV1 {
    /// The molecule contains an authored text vertex.
    TextAtomPresent,
    /// The molecule contains a compact group that has not been materialized.
    UnexpandedGroupPresent,
    /// The document includes a bond whose authored order is zero.
    ZeroOrderBond,
    /// The requested composition facts could not be computed.
    CompositionUnavailable,
    /// The source has no atoms or includes a vertex category outside the analysis profile.
    UnsupportedVertex,
    /// An atom has no authored element.
    MissingElement,
    /// The supplied element spelling is not accepted by the analysis profile.
    InvalidElement,
    /// The atom has a property outside the analysis profile.
    UnsupportedAtomFact,
    /// A bond endpoint cannot be mapped to a unique supported atom.
    UnsupportedBondEndpoint,
    /// A bond has an unsupported depiction style.
    UnsupportedBondStyle,
    /// A bond has a missing or unsupported chemical order.
    UnsupportedBondOrder,
    /// The bond's authored order and its aromatic flag disagree.
    InconsistentAromaticity,
    /// The molecule falls outside the neutral bond-capacity calculation profile.
    NeutralCapacityNotChecked,
    /// Incident bond and explicit-hydrogen demand exceeded an atom's neutral capacity.
    NeutralCapacityExceeded,
    /// The chemistry runtime could not supply the requested identifier.
    IdentifierUnavailable,
}

/// Client-actionable bounded recovery vocabulary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MoleculeDiagnosticRecoveryV1 {
    /// No corrective action is associated with this finding.
    None,
    /// Review the authored molecular structure.
    InspectStructure,
    /// Correct the element, charge, connectivity, or other chemical facts implicated.
    CorrectChemicalFacts,
    /// Use an authored representation accepted by the requested analysis.
    ChooseSupportedRepresentation,
    /// Expand the compact group into ordinary atoms and bonds.
    MaterializeCompactGroup,
    /// Request the analysis on a smaller selection.
    ReduceSelection,
    /// Retry after making the required chemistry runtime available.
    RetryWithChemistryRuntime,
}

/// Sanitized finding location with an optional durable source identifier.
///
/// A missing source identifier means the scanner can describe the affected
/// semantic subject but cannot safely address a particular authored record.
/// Document adapters validate present identifiers before using them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MoleculeDiagnosticLocationV1 {
    /// The finding applies to the molecule as a whole.
    Root,
    /// The finding applies to one authored atom.
    Atom {
        /// Durable atom identity when available.
        source_identifier: Option<String>,
    },
    /// The finding applies to a molecular vertex such as a compact group or text.
    Vertex {
        /// Durable vertex identity when available.
        source_identifier: Option<String>,
    },
    /// The finding applies to one authored bond.
    Bond {
        /// Durable bond identity when available.
        source_identifier: Option<String>,
    },
}

/// Owned report finding with bounded optional detail.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MoleculeDiagnosticFindingV1 {
    severity: MoleculeDiagnosticSeverityV1,
    code: MoleculeDiagnosticCodeV1,
    recovery: MoleculeDiagnosticRecoveryV1,
    location: MoleculeDiagnosticLocationV1,
    detail: Option<String>,
}

impl MoleculeDiagnosticFindingV1 {
    /// Construct a finding after enforcing the public detail budget.
    ///
    /// # Errors
    ///
    /// Returns an error if the optional detail exceeds the UTF-8 byte limit
    /// or its owned storage cannot be reserved.
    pub fn new(
        severity: MoleculeDiagnosticSeverityV1,
        code: MoleculeDiagnosticCodeV1,
        recovery: MoleculeDiagnosticRecoveryV1,
        location: MoleculeDiagnosticLocationV1,
        detail: Option<&str>,
    ) -> Result<Self, MoleculeDiagnosticFindingErrorV1> {
        let detail = detail.map(bounded_copy).transpose()?;
        Ok(Self {
            severity,
            code,
            recovery,
            location,
            detail,
        })
    }
    /// Return the importance assigned by the emitting operation.
    #[must_use]
    pub const fn severity(&self) -> MoleculeDiagnosticSeverityV1 {
        self.severity
    }
    /// Return the stable reason code for branching or presentation.
    #[must_use]
    pub const fn code(&self) -> MoleculeDiagnosticCodeV1 {
        self.code
    }
    /// Return the corrective action suggested by the emitting operation.
    #[must_use]
    pub const fn recovery(&self) -> MoleculeDiagnosticRecoveryV1 {
        self.recovery
    }
    /// Borrow the affected subject and its optional durable identity.
    #[must_use]
    pub const fn location(&self) -> &MoleculeDiagnosticLocationV1 {
        &self.location
    }
    /// Borrow the optional UTF-8 explanation within the V1 byte budget.
    #[must_use]
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }
}

fn bounded_copy(value: &str) -> Result<String, MoleculeDiagnosticFindingErrorV1> {
    if value.len() > MAX_MOLECULE_DIAGNOSTIC_DETAIL_BYTES_V1 {
        return Err(MoleculeDiagnosticFindingErrorV1::DetailTooLong);
    }
    let mut result = String::new();
    result
        .try_reserve_exact(value.len())
        .map_err(|_| MoleculeDiagnosticFindingErrorV1::ResourceAllocation)?;
    result.push_str(value);
    Ok(result)
}

/// Construction failure for bounded diagnostics.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum MoleculeDiagnosticFindingErrorV1 {
    /// The supplied detail exceeds the maximum retained UTF-8 byte length.
    #[error("molecule diagnostic detail exceeds the V1 byte limit")]
    DetailTooLong,
    /// Allocation of owned detail storage failed.
    #[error("molecule diagnostic storage could not be reserved")]
    ResourceAllocation,
}

#[cfg(test)]
mod molecule_diagnostic_finding_v1_tests {
    use super::*;
    #[test]
    fn details_are_bounded_without_truncation() {
        assert!(
            MoleculeDiagnosticFindingV1::new(
                MoleculeDiagnosticSeverityV1::Warning,
                MoleculeDiagnosticCodeV1::CompositionUnavailable,
                MoleculeDiagnosticRecoveryV1::InspectStructure,
                MoleculeDiagnosticLocationV1::Root,
                Some(&"x".repeat(MAX_MOLECULE_DIAGNOSTIC_DETAIL_BYTES_V1 + 1)),
            )
            .is_err()
        );
    }
}
