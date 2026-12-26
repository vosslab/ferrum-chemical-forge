//! Authenticated direct-root source selection for molecule reports.

use ferrum_chemistry::AtomicNumber;
use ferrum_core::Molecule;
use ferrum_document::{
    DocumentMoleculeInspectionErrorV1, DocumentObjectIdV1, DocumentStereoDepictionReportV1,
    DocumentStereoSemanticReportV1, MoleculeProjectionV1, SessionDocumentObservationV1,
    TypedDocument, direct_projection_molecule_v1, document_direct_root_paint_orders_v1,
    verify_molecule_observation_v1,
};

use super::{
    DocumentMoleculeReportErrorV1, DocumentMoleculeReportRequestErrorV1,
    MAX_MOLECULE_REPORT_SELECTOR_UTF8_BYTES_V1, MAX_MOLECULE_REPORT_SELECTORS_V1,
};

fn map_inspection_error(error: DocumentMoleculeInspectionErrorV1) -> DocumentMoleculeReportErrorV1 {
    if matches!(error, DocumentMoleculeInspectionErrorV1::ResourceAllocation) {
        DocumentMoleculeReportErrorV1::ResourceAllocation
    } else {
        DocumentMoleculeReportErrorV1::Inspection
    }
}

/// Exact direct-root selection fenced to one immutable observation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct ParsedDocumentMoleculeReportRequestV1 {
    pub(super) expected_revision: u64,
    pub(super) expected_digest: [u8; 32],
    pub(super) molecule_ids: Vec<DocumentObjectIdV1>,
}

impl ParsedDocumentMoleculeReportRequestV1 {
    /// Build one nonempty, duplicate-free bounded report request.
    pub(super) fn new(
        expected_revision: u64,
        expected_digest: [u8; 32],
        molecule_ids: Vec<DocumentObjectIdV1>,
    ) -> Result<Self, DocumentMoleculeReportRequestErrorV1> {
        if molecule_ids.is_empty() {
            return Err(DocumentMoleculeReportRequestErrorV1::EmptySelection);
        }
        if molecule_ids.len() > MAX_MOLECULE_REPORT_SELECTORS_V1 {
            return Err(DocumentMoleculeReportRequestErrorV1::TooManySelectors);
        }
        for (index, id) in molecule_ids.iter().enumerate() {
            if id.as_str().len() > MAX_MOLECULE_REPORT_SELECTOR_UTF8_BYTES_V1 {
                return Err(DocumentMoleculeReportRequestErrorV1::SelectorTooLong);
            }
            if molecule_ids[..index].contains(id) {
                return Err(DocumentMoleculeReportRequestErrorV1::DuplicateMolecule);
            }
        }
        Ok(Self {
            expected_revision,
            expected_digest,
            molecule_ids,
        })
    }
}

/// Source facts that remain useful even when optional chemistry cannot run.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct DocumentMoleculeReportSourceV1 {
    molecule_id: DocumentObjectIdV1,
    document_paint_order: u32,
    authored_name: Option<String>,
    atom_count: usize,
    bond_count: usize,
    authored_elements: Vec<DocumentMoleculeReportElementCountV1>,
    authored_charge: Option<i64>,
    stereo_semantics: Option<DocumentStereoSemanticReportV1>,
    stereo_depiction: Option<DocumentStereoDepictionReportV1>,
}

/// One canonical authored-element count retained from an authenticated root.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct DocumentMoleculeReportElementCountV1 {
    symbol: String,
    atom_count: usize,
}

impl DocumentMoleculeReportElementCountV1 {
    #[must_use]
    pub(super) fn symbol(&self) -> &str {
        &self.symbol
    }

    #[must_use]
    pub(super) const fn atom_count(&self) -> usize {
        self.atom_count
    }
}

impl DocumentMoleculeReportSourceV1 {
    #[must_use]
    pub(super) fn molecule_id(&self) -> &DocumentObjectIdV1 {
        &self.molecule_id
    }

    #[must_use]
    pub(super) const fn document_paint_order(&self) -> u32 {
        self.document_paint_order
    }

    #[must_use]
    pub(super) fn authored_name(&self) -> Option<&str> {
        self.authored_name.as_deref()
    }

    #[must_use]
    pub(super) const fn atom_count(&self) -> usize {
        self.atom_count
    }

    #[must_use]
    pub(super) const fn bond_count(&self) -> usize {
        self.bond_count
    }

    #[must_use]
    pub(super) fn authored_elements(&self) -> &[DocumentMoleculeReportElementCountV1] {
        &self.authored_elements
    }

    #[must_use]
    pub(super) const fn authored_charge(&self) -> Option<i64> {
        self.authored_charge
    }

    #[must_use]
    pub(super) fn stereo_semantics(&self) -> Option<&DocumentStereoSemanticReportV1> {
        self.stereo_semantics.as_ref()
    }

    #[must_use]
    pub(super) fn stereo_depiction(&self) -> Option<&DocumentStereoDepictionReportV1> {
        self.stereo_depiction.as_ref()
    }
}

/// Shared authenticated direct-root resolver. It parses the exact snapshot once and owns results.
pub(super) fn resolve_document_molecule_sources_v1(
    observation: &SessionDocumentObservationV1,
    expected_revision: u64,
    expected_digest: &[u8; 32],
    molecule_ids: &[DocumentObjectIdV1],
) -> Result<Vec<ResolvedDocumentMoleculeSourceV1>, DocumentMoleculeReportErrorV1> {
    verify_molecule_observation_v1(observation, expected_revision, expected_digest)
        .map_err(map_inspection_error)?;
    let snapshot = observation.snapshot();
    let projection = observation.projection();
    let document = TypedDocument::parse(snapshot.cdml())
        .map_err(DocumentMoleculeInspectionErrorV1::Document)
        .map_err(map_inspection_error)?;
    let document_paint_orders = document_direct_root_paint_orders_v1(projection).map_err(|_| {
        map_inspection_error(DocumentMoleculeInspectionErrorV1::ProjectionRootMismatch)
    })?;
    let mut sources = Vec::new();
    sources
        .try_reserve_exact(molecule_ids.len())
        .map_err(|_| DocumentMoleculeReportErrorV1::ResourceAllocation)?;
    for molecule_id in molecule_ids {
        let root =
            direct_projection_molecule_v1(projection, molecule_id).map_err(map_inspection_error)?;
        let source_id = root
            .source_id()
            .ok_or(DocumentMoleculeInspectionErrorV1::ProjectionRootMismatch)
            .map_err(map_inspection_error)?;
        let molecule = document
            .core_molecule(molecule_id)
            .map_err(DocumentMoleculeInspectionErrorV1::CoreProjection)
            .map_err(map_inspection_error)?
            .ok_or(DocumentMoleculeInspectionErrorV1::ProjectionRootMismatch)
            .map_err(map_inspection_error)?;
        let stereo_semantics = document
            .molecule_stereo_semantics_v1(molecule_id)
            .map_err(DocumentMoleculeInspectionErrorV1::Document)
            .map_err(map_inspection_error)?;
        let stereo_depiction = observation
            .molecule_stereo_depictions_v1(molecule_id)
            .map_err(DocumentMoleculeInspectionErrorV1::Document)
            .map_err(map_inspection_error)?;
        if molecule.source_id().as_str() != source_id {
            return Err(map_inspection_error(
                DocumentMoleculeInspectionErrorV1::ProjectionRootMismatch,
            ));
        }
        sources.push(ResolvedDocumentMoleculeSourceV1 {
            source: source_facts(
                molecule_id,
                *document_paint_orders
                    .get(molecule_id)
                    .ok_or(DocumentMoleculeInspectionErrorV1::ProjectionRootMismatch)
                    .map_err(map_inspection_error)?,
                root,
                &molecule,
                stereo_semantics,
                stereo_depiction,
            )?,
            molecule,
        });
    }
    sources.sort_by_key(|source| source.source.document_paint_order);
    Ok(sources)
}

#[derive(Clone, Debug)]
pub(super) struct ResolvedDocumentMoleculeSourceV1 {
    pub(super) source: DocumentMoleculeReportSourceV1,
    pub(super) molecule: Molecule,
}

fn source_facts(
    molecule_id: &DocumentObjectIdV1,
    document_paint_order: u32,
    root: &MoleculeProjectionV1,
    molecule: &Molecule,
    stereo_semantics: Option<DocumentStereoSemanticReportV1>,
    stereo_depiction: Option<DocumentStereoDepictionReportV1>,
) -> Result<DocumentMoleculeReportSourceV1, DocumentMoleculeReportErrorV1> {
    let mut inventory: Vec<(&str, usize)> = Vec::new();
    inventory
        .try_reserve_exact(molecule.atoms().len())
        .map_err(|_| DocumentMoleculeReportErrorV1::ResourceAllocation)?;
    let mut charge = Some(0_i64);
    for atom in molecule.atoms() {
        if let Some(element) = atom
            .element()
            .and_then(|value| AtomicNumber::from_symbol(value).ok())
        {
            let symbol = element.symbol();
            if let Some((_, count)) = inventory.iter_mut().find(|(present, _)| *present == symbol) {
                *count += 1;
            } else {
                inventory.push((symbol, 1));
            }
        }
        charge = match (charge, atom.formal_charge()) {
            (Some(total), Some(value)) => total.checked_add(i64::from(value)),
            _ => None,
        };
    }
    inventory.sort_unstable_by_key(|(symbol, _)| *symbol);
    let mut authored_elements = Vec::new();
    authored_elements
        .try_reserve_exact(inventory.len())
        .map_err(|_| DocumentMoleculeReportErrorV1::ResourceAllocation)?;
    for (symbol, atom_count) in inventory {
        authored_elements.push(DocumentMoleculeReportElementCountV1 {
            symbol: copied(symbol)?,
            atom_count,
        });
    }
    Ok(DocumentMoleculeReportSourceV1 {
        molecule_id: copied_id(molecule_id)?,
        document_paint_order,
        authored_name: root.name().map(copied).transpose()?,
        atom_count: molecule.atoms().len(),
        bond_count: molecule.bonds().len(),
        authored_elements,
        authored_charge: charge,
        stereo_semantics,
        stereo_depiction,
    })
}

fn copied(value: &str) -> Result<String, DocumentMoleculeReportErrorV1> {
    let mut result = String::new();
    result
        .try_reserve_exact(value.len())
        .map_err(|_| DocumentMoleculeReportErrorV1::ResourceAllocation)?;
    result.push_str(value);
    Ok(result)
}

fn copied_id(
    value: &DocumentObjectIdV1,
) -> Result<DocumentObjectIdV1, DocumentMoleculeReportErrorV1> {
    DocumentObjectIdV1::parse(copied(value.as_str())?)
        .map_err(|_| DocumentMoleculeReportErrorV1::OpaqueIdInvariant)
}
