//! Pure chemistry plans, diagnostics, and authored reference catalogs for Ferrum.
//!
//! Depiction and repair planners take explicit chemistry or topology facts.
//! Document adapters supply the selected source records and own application of
//! the resulting plans.
//!
//! ```
//! use ferrum_domain::inspect_peptide_sequence_v1;
//!
//! let receipt = inspect_peptide_sequence_v1("ACG")?;
//! assert_eq!(receipt.residue_count(), 3);
//! assert_eq!(receipt.residues()[1].three_letter(), "Cys");
//! # Ok::<(), ferrum_domain::PeptideSequenceInspectionErrorV1>(())
//! ```

pub mod catalog;
pub mod haworth;
pub mod linear_form;
pub mod molecule_diagnostic_finding_v1;
pub mod molecule_representation_diagnostic_v1;
pub mod neutral_bond_capacity_diagnostic_v1;
pub mod peptide;
pub mod repair;
pub mod sugar_projection;

pub use catalog::{
    CATALOG_MANIFEST_SCHEMA_V1, CatalogCategoryV1, CatalogEntrySummaryV1, CatalogFamilyV1,
    CatalogKeyV1, CatalogManifestV1, CatalogProvenanceV1, CatalogRecipeKindV1, catalog_entry_v1,
    catalog_manifest_v1, search_catalog_v1,
};

pub use linear_form::{
    LinearFormAtomV1, LinearFormBondV1, LinearFormGraphV1, LinearFormMetadataShapeV1,
    LinearFormPlanErrorV1, LinearFormPlanV1, LinearFormPointReplacementV1, LinearFormRequestV1,
    plan_linear_form_v1,
};
pub use molecule_diagnostic_finding_v1::{
    MAX_MOLECULE_DIAGNOSTIC_DETAIL_BYTES_V1, MoleculeDiagnosticCodeV1,
    MoleculeDiagnosticFindingErrorV1, MoleculeDiagnosticFindingV1, MoleculeDiagnosticLocationV1,
    MoleculeDiagnosticRecoveryV1, MoleculeDiagnosticSeverityV1,
};
pub use molecule_representation_diagnostic_v1::diagnose_molecule_representation_v1;
pub use neutral_bond_capacity_diagnostic_v1::{
    NeutralBondCapacityAtomOutcomeV1, NeutralBondCapacityAtomRecordV1, NeutralBondCapacityAtomV1,
    NeutralBondCapacityBondV1, NeutralBondCapacityErrorV1,
    NeutralBondCapacityExplicitHydrogensFactV1, NeutralBondCapacityFormalChargeFactV1,
    evaluate_neutral_bond_capacity_v1,
};
pub use peptide::structure_plan_v1::{
    FerrumPeptideProfileV1, PeptideStructurePlanErrorV1, PeptideStructurePlanV1,
    build_peptide_structure_plan_v1,
};
pub use peptide::{
    PeptideSequence, PeptideSequenceInspectionErrorV1, PeptideSequenceInspectionV1,
    PeptideSyntaxError, PeptideTerminus, ProtonationIntent, ResidueCode, TerminusIntent,
    inspect_peptide_sequence_v1, parse_one_letter_sequence,
};
pub use repair::{
    CoordinatePatch, CoordinateReplacement, DepictionBond, DepictionGraph, DepictionVertex,
    PatchPreconditionError, RepairError, RepairKind, RepairOutcome, RepairRequest, plan_repair,
    plan_repair_with_outcome,
};
