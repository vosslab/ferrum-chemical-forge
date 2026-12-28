//! Document-session chemistry operations and document-to-chemistry mappings.
//!
//! Chemistry codecs and native adapters remain in `ferrum-chemistry`; this module
//! owns the CDML/session side of their boundary.

mod cdxml_record_insertion;
mod clean_geometry_v1;
mod complete_graph_document_preparation;
mod document_atom_oxidation_observation_v1;
mod document_bond_capacity_v1;
mod document_molecule_composition_graph_v1;
mod document_molecule_export;
mod document_molecule_graph_v1;
mod document_molecule_inspection_v1;
mod document_molecules_sdf_v2;
mod document_stereo_semantics_v1;
mod hydrogen_placement;
mod inchi_molecule_insertion_v1;
mod interchange_record_insertion_v1;
mod molblock_molecule_insertion_v1;
mod molblock_source_v1;
mod molecule_coordinate_generation_v1;
mod native_depiction_cleanup_v1;
mod peptide_structure_plan_document_adapter_v1;
mod sdf_source_v1;
mod smiles_molecule_insertion_v1;
mod stereo_placement;
mod sugar_projection_cdml;

#[cfg(test)]
mod document_bond_capacity_v1_tests;
#[cfg(test)]
mod document_molecule_export_tests;
#[cfg(test)]
mod document_molecule_inspection_v1_tests;

pub use cdxml_record_insertion::{CdxmlRecordBuildError, build_cdxml_record_batch_insertion};
pub use clean_geometry_v1::{CleanGeometryBuildError, build_clean_geometry_update_v1};
pub use complete_graph_document_preparation::{
    DocumentMoleculePreparationErrorV2, prepare_complete_graph_for_document_v2,
};
pub(crate) use document_atom_oxidation_observation_v1::observe_current_document_atom_oxidation_v1;
pub use document_atom_oxidation_observation_v1::{
    DocumentAtomOxidationObservationRequestV1, DocumentAtomOxidationObservationV1,
    DocumentAtomOxidationRefusalV1, DocumentAtomOxidationResourceV1, DocumentAtomOxidationResultV1,
    DocumentAtomOxidationUnavailableReasonV1,
};
pub(crate) use document_bond_capacity_v1::evaluate_document_molecule_neutral_capacity_v1;
pub use document_bond_capacity_v1::{
    DOCUMENT_BOND_CAPACITY_SCHEMA_V1, DocumentBondCapacityErrorV1,
    DocumentBondCapacityNotCheckedReasonV1, DocumentBondCapacityOutcomeV1,
    DocumentBondCapacityRecordV1, DocumentBondCapacityRequestErrorV1,
    DocumentBondCapacityRequestV1, DocumentBondCapacitySourceV1, DocumentBondCapacityV1,
    inspect_document_bond_capacity_v1,
};
pub use document_molecule_composition_graph_v1::{
    DocumentMoleculeCompositionGraphErrorV1, document_molecule_composition_graph_v1,
};
pub use document_molecule_export::{
    DOCUMENT_MOLECULE_EXPORT_TEXT_UTF8_BYTES, DocumentMoleculeExport, DocumentMoleculeExportError,
    DocumentMoleculeExportFormat, DocumentMoleculeExportRequest, PreparedDocumentMoleculeExport,
    export_prepared_document_molecule, prepare_document_molecule_export,
};
pub(crate) use document_molecule_graph_v1::document_molecule_coordinate_stereo_graph_v1;
pub use document_molecule_graph_v1::{
    DocumentMoleculeGraphError, DocumentMoleculeGraphV1, document_molecule_coordinate_graph_v1,
    document_molecule_graph_v1,
};
pub use document_molecule_inspection_v1::{
    DOCUMENT_MOLECULE_INSPECTION_SCHEMA_V1, DocumentMoleculeBoundsV1,
    DocumentMoleculeElementCountV1, DocumentMoleculeInspectionErrorV1,
    DocumentMoleculeInspectionRequestV1, DocumentMoleculeInspectionV1,
    build_document_molecule_inspection_v1, direct_projection_molecule_v1,
    inspect_document_molecule_v1, verify_molecule_observation_v1,
};
pub use document_molecules_sdf_v2::{
    DOCUMENT_MOLECULES_SDF_PROFILE_V2, DOCUMENT_MOLECULES_SDF_SCHEMA_V2,
    DocumentMoleculesSdfErrorV2, DocumentMoleculesSdfRecordV2, DocumentMoleculesSdfRequestErrorV2,
    DocumentMoleculesSdfRequestV2, DocumentMoleculesSdfV2, PreparedDocumentMoleculesSdfV2,
    export_prepared_document_molecules_sdf_v2, prepare_document_molecules_sdf_from_source_ids_v2,
    prepare_document_molecules_sdf_v2,
};
pub use document_stereo_semantics_v1::{
    DocumentDirectedBondDepictionV1, DocumentDoubleBondCarrierMarkDepictionV1,
    DocumentDoubleBondCarrierMarkV1, DocumentDoubleBondConfigurationV1, DocumentDoubleBondStereoV1,
    DocumentStereoDepictionReportV1, DocumentStereoLigandV1, DocumentStereoSemanticReportV1,
    DocumentStereoSemanticsErrorV1, DocumentTetrahedralParityV1, DocumentTetrahedralStereoV1,
    PreparedDocumentMoleculeV2,
};
pub(crate) use document_stereo_semantics_v1::{
    canonical_tetrahedral_stereo_v1, canonicalize_stereo_reports_for_molecule,
    reorient_tetrahedral_parity_v1,
};
pub(crate) use hydrogen_placement::DrawingBondLengths;
pub use inchi_molecule_insertion_v1::{
    InchiMoleculePreparationErrorV2, prepare_inchi_molecule_for_document_v2,
};
pub(crate) use interchange_record_insertion_v1::place_record_batch;
pub use interchange_record_insertion_v1::{
    InterchangeRecordBuildErrorV1, build_interchange_record_batch_insertion_v1,
};
pub use molblock_molecule_insertion_v1::{
    MolblockMoleculeBuildError, prepare_molblock_molecule_for_document_v2,
};
pub use molblock_source_v1::{MolblockSourceErrorV1, read_molblock_file_v1};
pub use molecule_coordinate_generation_v1::{
    MoleculeCoordinateBuildError, build_explicit_molecule_coordinate_update_v1,
    build_molecule_coordinate_update_v1,
};
pub(crate) use molecule_coordinate_generation_v1::{
    refresh_molecule_stereo_depictions, regenerated_stereo_depictions,
};
pub use peptide_structure_plan_document_adapter_v1::{
    PeptideStructurePlanDocumentPreparationErrorV1, prepare_peptide_structure_plan_for_document_v1,
};
pub use sdf_source_v1::{SdfSourceErrorV1, read_sdf_file_v1};
pub use smiles_molecule_insertion_v1::{
    SmilesMoleculeBuildError, SmilesMoleculeInsertionError,
    prepare_smiles_molecule_for_document_v2, prepare_smiles_molecule_v1,
};
pub use sugar_projection_cdml::{
    SugarProjectionCdmlErrorV1, SugarProjectionStyleV1, sugar_projection_graph_cdml_v1,
};
