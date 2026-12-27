//! DTOs for read-only molecular composition reports.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Closed read-only molecule-report request. The runtime and report graph are
/// intentionally absent from this transport contract.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeReportRequestV1 {
    /// Immutable source facts captured by the initiating live document.
    pub snapshot: DocumentMoleculeReportSnapshotV1,
    /// Durable identifiers of the direct molecule roots to report.
    pub molecule_ids: Vec<String>,
}

/// Frozen source provenance for a detached molecule-report calculation.
///
/// `revision` fences delivery at the initiating live session. A detached
/// executor re-admits `cdml` into its own temporary session and authenticates
/// that session with `digest_hex`; it never attempts to recreate this revision.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeReportSnapshotV1 {
    /// Complete CDML captured from the initiating document.
    pub cdml: String,
    /// Source revision echoed for delivery to the initiating document.
    pub revision: u64,
    /// Expected lowercase hexadecimal digest of the captured CDML.
    pub digest_hex: String,
}

/// Authenticated read-only report for one frozen selection of direct molecules.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeReportSummaryV1 {
    /// Versioned identifier for this report receipt.
    pub schema: String,
    /// Revision of the initiating snapshot supplied by the caller.
    pub source_revision: u64,
    /// Verified lowercase hexadecimal digest of the reported source.
    pub source_digest_hex: String,
    /// Individual selected roots in durable document paint order.
    pub records: Vec<DocumentMoleculeReportRecordSummaryV1>,
    /// The one complete aggregate composition or its closed omission reason.
    /// Ferrum never emits a subset aggregate.
    pub aggregate: DocumentMoleculeReportAggregateOutcomeSummaryV1,
}

/// The all-or-none aggregate result for one molecule report.
///
/// This tagged DTO makes a complete composition and an omission reason mutually
/// exclusive at both the Rust and JSON protocol boundaries.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum DocumentMoleculeReportAggregateOutcomeSummaryV1 {
    /// All selected roots contributed to a single complete composition.
    Complete {
        /// Aggregate composition of the entire selection.
        composition: DocumentMoleculeReportCompositionSummaryV1,
    },
    /// A complete aggregate cannot be published for this selection.
    Omitted {
        /// Condition that prevented a complete aggregate.
        reason: DocumentMoleculeReportAggregateOmissionReasonSummaryV1,
        /// Stable action the caller can take in response to the omission.
        recovery: DocumentMoleculeReportFindingRecoverySummaryV1,
    },
}

/// Closed reasons that a molecule-report aggregate is unavailable.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentMoleculeReportAggregateOmissionReasonSummaryV1 {
    /// The selection does not include two or more roots.
    FewerThanTwoSelected,
    /// At least one selected root lacks complete composition facts.
    IncompleteRecordComposition,
}

/// Report facts for one selected direct molecule from the authenticated snapshot.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeReportRecordSummaryV1 {
    /// Durable ID of the reported direct molecule root.
    pub molecule_id: String,
    /// Position of the root in the document's paint order.
    pub document_paint_order: u32,
    /// Name stored on the source molecule when one was supplied.
    pub authored_name: Option<String>,
    /// Atom count reported from the authored document root.
    pub atom_count: usize,
    /// Bond count reported from the authored document root.
    pub bond_count: usize,
    /// Root's authored formal charge when it can be reported.
    pub authored_charge: Option<i64>,
    /// Element counts from the authored structure.
    pub authored_elements: Vec<DocumentMoleculeReportElementCountSummaryV1>,
    /// Complete engine-derived facts, or `None` when this root cannot produce a
    /// supported composition. `findings` explains that absence.
    pub composition: Option<DocumentMoleculeReportCompositionSummaryV1>,
    /// Complete canonical identifiers, or one closed reason that this root
    /// cannot publish an identity bundle. Individual identifiers never leak
    /// through when the complete bundle cannot be derived.
    pub identifiers: DocumentMoleculeReportIdentifiersSummaryV1,
    /// Stable status string for the neutral bond-capacity check.
    pub neutral_bond_capacity: String,
    /// Durable source stereo facts, separate from drawing-only bond presentation.
    pub stereo_semantics: Option<DocumentMoleculeReportStereoSemanticsSummaryV1>,
    /// Durable stereo drawing facts, separate from chemical configuration.
    pub stereo_depiction: Option<DocumentMoleculeReportStereoDepictionSummaryV1>,
    /// Authenticated structured diagnostics in report order.
    pub findings: Vec<DocumentMoleculeReportFindingSummaryV1>,
}

/// The all-or-nothing canonical identifier facet for one selected root.
///
/// Ferrum publishes the complete bundle in dependency order, or one bounded
/// reason. It never represents unavailable identifiers with nullable fields or
/// a partial export.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum DocumentMoleculeReportIdentifiersSummaryV1 {
    /// The chemistry runtime derived every canonical identifier in the bundle.
    Available {
        /// Canonical SMILES for the selected root.
        canonical_smiles: String,
        /// Standard InChI for the selected root.
        standard_inchi: String,
        /// InChIKey derived from the standard InChI.
        standard_inchi_key: String,
    },
    /// The selected root does not have a complete identifier bundle.
    Unavailable {
        /// Closed explanation for the missing identifier bundle.
        reason: DocumentMoleculeReportIdentifierUnavailableReasonSummaryV1,
    },
}

/// Closed reasons a running chemistry engine could not publish identifiers.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentMoleculeReportIdentifierUnavailableReasonSummaryV1 {
    /// The selected molecule is outside the identifier generation profile.
    UnsupportedMolecule,
    /// The chemistry runtime could not provide the complete bundle.
    ChemistryUnavailable,
}

/// Canonical graph-source-indexed stereo facts retained by one direct molecule.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeReportStereoSemanticsSummaryV1 {
    /// Tetrahedral centers with source ligand order and parity.
    pub tetrahedral: Vec<DocumentMoleculeReportTetrahedralStereoSummaryV1>,
    /// Double bonds with source E/Z configurations.
    pub double_bonds: Vec<DocumentMoleculeReportDoubleBondStereoSummaryV1>,
}

/// Canonical source-indexed drawing facts retained by one direct molecule.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeReportStereoDepictionSummaryV1 {
    /// Authored directed wedge or hash presentations.
    pub directed_bonds: Vec<DocumentMoleculeReportDirectedBondDepictionSummaryV1>,
    /// Authored directional marks that carry E/Z depiction.
    pub double_bond_carrier_marks: Vec<DocumentMoleculeReportDoubleBondCarrierMarkSummaryV1>,
}

/// One tetrahedral wedge/hash drawing fact with its authored endpoint direction.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeReportDirectedBondDepictionSummaryV1 {
    /// Source graph index of the depicted bond.
    pub bond_index: usize,
    /// Source atom index at the authored start of the directed bond.
    pub start: usize,
    /// Source atom index at the authored end of the directed bond.
    pub end: usize,
    /// Wedge or hash style of the directed bond.
    pub presentation: DocumentMoleculeReportDirectedBondPresentationSummaryV1,
}

/// Closed wedge/hash drawing vocabulary.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentMoleculeReportDirectedBondPresentationSummaryV1 {
    /// Solid wedge depiction.
    SolidWedge,
    /// Hashed wedge depiction.
    HashedWedge,
}

/// One E/Z directional carrier drawing fact.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeReportDoubleBondCarrierMarkSummaryV1 {
    /// Source graph index of the double bond whose configuration is depicted.
    pub double_bond_index: usize,
    /// Source graph index of the adjacent bond carrying the directional mark.
    pub carrier_bond_index: usize,
    /// Direction of the authored carrier mark.
    pub mark: DocumentMoleculeReportDoubleBondCarrierMarkKindSummaryV1,
}

/// Closed E/Z carrier-mark vocabulary.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentMoleculeReportDoubleBondCarrierMarkKindSummaryV1 {
    /// Up directional mark in source bond orientation.
    Up,
    /// Down directional mark in source bond orientation.
    Down,
}

/// One tetrahedral descriptor with exactly four atom positions or an explicit-H sentinel.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeReportTetrahedralStereoSummaryV1 {
    /// Source graph atom index of the stereocenter.
    pub center: usize,
    /// Exactly four entries in the source-defined ligand order.
    pub ligands: [DocumentMoleculeReportStereoLigandSummaryV1; 4],
    /// Tetrahedral parity relative to the listed order.
    pub parity: DocumentMoleculeReportTetrahedralParitySummaryV1,
}

/// One ligand in the source-defined tetrahedral order.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum DocumentMoleculeReportStereoLigandSummaryV1 {
    /// Ligand identified by a source graph atom index.
    Atom {
        /// Source graph index of the ligand atom.
        index: usize,
    },
    /// Explicit-hydrogen ligand without its own indexed atom entry.
    ExplicitHydrogen,
    /// Stereochemically active sulfoxide lone-pair ligand without an atom entry.
    LonePair,
}

/// Closed tetrahedral parity vocabulary.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentMoleculeReportTetrahedralParitySummaryV1 {
    /// Clockwise parity in the supplied ligand order.
    Clockwise,
    /// Counterclockwise parity in the supplied ligand order.
    CounterClockwise,
}

/// One E/Z double-bond source descriptor.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeReportDoubleBondStereoSummaryV1 {
    /// Source graph index of the configured double bond.
    pub bond_index: usize,
    /// Source graph atom index of the ligand at the bond's start.
    pub start_ligand: usize,
    /// Source graph atom index of the ligand at the bond's end.
    pub end_ligand: usize,
    /// E or Z configuration relative to the cited ligands.
    pub configuration: DocumentMoleculeReportDoubleBondConfigurationSummaryV1,
}

/// Closed E/Z configuration vocabulary.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentMoleculeReportDoubleBondConfigurationSummaryV1 {
    /// Opposite-side (E) configuration.
    E,
    /// Same-side (Z) configuration.
    Z,
}

/// One bounded report diagnostic with closed facts and an authenticated location.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeReportFindingSummaryV1 {
    /// Level at which to surface the finding.
    pub severity: DocumentMoleculeReportFindingSeveritySummaryV1,
    /// Stable diagnostic identity.
    pub code: DocumentMoleculeReportFindingCodeSummaryV1,
    /// Suggested action when the caller can address the issue.
    pub recovery: DocumentMoleculeReportFindingRecoverySummaryV1,
    /// Authenticated source object or unaddressable semantic subject.
    pub location: DocumentMoleculeReportFindingLocationSummaryV1,
    /// Optional bounded text supplementing the closed diagnostic code.
    pub detail: Option<String>,
}

/// Closed severity vocabulary for one molecule-report finding.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentMoleculeReportFindingSeveritySummaryV1 {
    /// Informational finding about the source or report.
    Info,
    /// Finding indicating a limitation or issue worth reviewing.
    Warning,
    /// Finding indicating a failed check or unsupported source fact.
    Error,
}

/// Closed code vocabulary for one molecule-report finding.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentMoleculeReportFindingCodeSummaryV1 {
    /// A vertex is authored as a text atom.
    TextAtomPresent,
    /// A compact group has yet to be materialized.
    UnexpandedGroupPresent,
    /// The authored root includes a zero-order bond.
    ZeroOrderBond,
    /// The selected root cannot publish a complete composition.
    CompositionUnavailable,
    /// The authored vertex kind is outside the analyzed profile.
    UnsupportedVertex,
    /// The report requires an element at a vertex that lacks one.
    MissingElement,
    /// The supplied element fact is invalid for the report.
    InvalidElement,
    /// An atom property is outside the analyzed profile.
    UnsupportedAtomFact,
    /// A bond endpoint cannot be represented in the analyzed profile.
    UnsupportedBondEndpoint,
    /// An authored bond presentation is outside the analyzed profile.
    UnsupportedBondStyle,
    /// An authored bond order is outside the analyzed profile.
    UnsupportedBondOrder,
    /// The source's aromatic atom and bond facts are inconsistent.
    InconsistentAromaticity,
    /// The source representation prevented a neutral bond-capacity check.
    NeutralCapacityNotChecked,
    /// The checked bonding exceeds an atom's neutral bond capacity.
    NeutralCapacityExceeded,
    /// The selected root cannot publish a complete canonical identifier bundle.
    IdentifierUnavailable,
}

impl DocumentMoleculeReportFindingCodeSummaryV1 {
    /// Return the stable snake_case protocol spelling of this diagnostic code.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TextAtomPresent => "text_atom_present",
            Self::UnexpandedGroupPresent => "unexpanded_group_present",
            Self::ZeroOrderBond => "zero_order_bond",
            Self::CompositionUnavailable => "composition_unavailable",
            Self::UnsupportedVertex => "unsupported_vertex",
            Self::MissingElement => "missing_element",
            Self::InvalidElement => "invalid_element",
            Self::UnsupportedAtomFact => "unsupported_atom_fact",
            Self::UnsupportedBondEndpoint => "unsupported_bond_endpoint",
            Self::UnsupportedBondStyle => "unsupported_bond_style",
            Self::UnsupportedBondOrder => "unsupported_bond_order",
            Self::InconsistentAromaticity => "inconsistent_aromaticity",
            Self::NeutralCapacityNotChecked => "neutral_capacity_not_checked",
            Self::NeutralCapacityExceeded => "neutral_capacity_exceeded",
            Self::IdentifierUnavailable => "identifier_unavailable",
        }
    }
}

/// Closed recovery vocabulary for one molecule-report finding.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentMoleculeReportFindingRecoverySummaryV1 {
    /// The finding has no recommended corrective action.
    None,
    /// Inspect the cited structure or graphical object.
    InspectStructure,
    /// Correct the cited atom, bond, or other chemical facts.
    CorrectChemicalFacts,
    /// Use a structure representation supported by the report profile.
    ChooseSupportedRepresentation,
    /// Replace the cited compact group with explicit chemistry.
    MaterializeCompactGroup,
    /// Choose a smaller set of molecule roots.
    ReduceSelection,
    /// Repeat the report with a functioning chemistry runtime.
    RetryWithChemistryRuntime,
}

/// Closed location vocabulary for one authenticated molecule-report finding.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum DocumentMoleculeReportFindingLocationSummaryV1 {
    /// Finding attached to the selected molecule root as a whole.
    Root,
    /// Finding attached to a durable atom ID.
    Atom {
        /// Durable ID of the cited atom within the selected root.
        identifier: String,
    },
    /// Finding attached to a durable vertex ID.
    Vertex {
        /// Durable ID of the cited vertex within the selected root.
        identifier: String,
    },
    /// Finding attached to a durable bond ID.
    Bond {
        /// Durable ID of the cited bond within the selected root.
        identifier: String,
    },
    /// The subject has no durable ID that can be reported.
    Unaddressable {
        /// Kind of source object that triggered the finding.
        subject: DocumentMoleculeReportFindingSubjectSummaryV1,
    },
}

/// Closed semantic subject vocabulary for an idless finding location.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentMoleculeReportFindingSubjectSummaryV1 {
    /// The finding concerns an atom.
    Atom,
    /// The finding concerns a vertex without a specific atom identity.
    Vertex,
    /// The finding concerns a bond.
    Bond,
}

/// One all-or-none, finite composition receipt mapped from an authenticated
/// chemistry result. No graph, CDML, toolkit, or runtime capability is exposed.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeReportCompositionSummaryV1 {
    /// Canonical molecular formula, including isotope distinctions.
    pub formula: String,
    /// Sum of formal charges in elementary-charge units.
    pub net_formal_charge: i64,
    /// Average molecular weight in daltons.
    pub average_molecular_weight_da: f64,
    /// Monoisotopic mass in daltons.
    pub monoisotopic_mass_da: f64,
    /// Isotope-aware counts and average-mass percentages in canonical formula order.
    pub elements: Vec<DocumentMoleculeReportCompositionElementSummaryV1>,
}

/// One isotope-aware elemental contribution to a complete composition receipt.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeReportCompositionElementSummaryV1 {
    /// Chemical symbol of this element.
    pub symbol: String,
    /// Mass number of an explicitly identified isotope, if present.
    pub isotope: Option<u16>,
    /// Number of atoms of this element and isotope class.
    pub atom_count: u64,
    /// Contribution of this entry to average molecular weight in daltons.
    pub average_mass_contribution_da: f64,
    /// Percentage of the complete average molecular weight contributed by this entry.
    pub mass_percentage: f64,
}

/// Count of one element as authored in a document molecule.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMoleculeReportElementCountSummaryV1 {
    /// Chemical symbol in the authored element tally.
    pub symbol: String,
    /// Number of authored atoms with that symbol.
    pub atom_count: usize,
}
