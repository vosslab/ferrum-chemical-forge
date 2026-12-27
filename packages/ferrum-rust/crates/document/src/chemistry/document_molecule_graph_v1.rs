//! Document façade over the shared capability-free molecule graph lowerer.

use ferrum_chemistry::{AtomChirality, BondDirection, BondStereo, MolGraph, MolGraphError};
use ferrum_core::{Molecule, RecordId, VertexRef};
use ferrum_document_projection::{
    DirectMoleculeGraphAtomFact, DirectMoleculeGraphAtomInput, DirectMoleculeGraphBondFact,
    DirectMoleculeGraphEndpoint, DirectMoleculeGraphFacts, NonAtomVertexFact, NonAtomVertexKindV1,
};
use ferrum_graph_lowering::{
    MoleculeGraphLoweringError, MoleculeGraphLoweringWithAtomError,
    lower_direct_molecule_graph_with_validated_atom,
};
use std::collections::{HashMap, HashSet};
use thiserror::Error;

use super::{
    DocumentDoubleBondCarrierMarkV1, DocumentDoubleBondConfigurationV1,
    DocumentStereoDepictionReportV1, DocumentStereoLigandV1, DocumentStereoSemanticReportV1,
    DocumentTetrahedralParityV1, reorient_tetrahedral_parity_v1,
};

/// Lowered native molecule graph with source atom correspondence and edge order.
pub struct DocumentMoleculeGraphV1 {
    graph: MolGraph,
    edges: Vec<(usize, usize)>,
    graph_position_to_record_id: Vec<RecordId>,
}
impl DocumentMoleculeGraphV1 {
    /// Consume the result and return its graph plus zero-based endpoint pairs in source bond order.
    pub fn into_parts(self) -> (MolGraph, Vec<(usize, usize)>) {
        (self.graph, self.edges)
    }
    /// Consume the result and return its graph, endpoint pairs, and source atom IDs in graph order.
    pub fn into_parts_with_atom_records(self) -> (MolGraph, Vec<(usize, usize)>, Vec<RecordId>) {
        (self.graph, self.edges, self.graph_position_to_record_id)
    }
}
/// Lower a core molecule for graph-based chemistry operations.
///
/// # Errors
///
/// Rejects an empty molecule and unsupported vertices, identities, atom facts, or bonds. Also reports graph validation and storage failures.
pub fn document_molecule_graph_v1(
    molecule: &Molecule,
) -> Result<DocumentMoleculeGraphV1, DocumentMoleculeGraphError> {
    lower(molecule, false, false)
}
/// Lower a core molecule for coordinate-aware chemistry operations, preserving its authored positions.
///
/// # Errors
///
/// Rejects unsupported chemistry facts or coordinates and reports graph validation and storage failures.
pub fn document_molecule_coordinate_graph_v1(
    molecule: &Molecule,
) -> Result<DocumentMoleculeGraphV1, DocumentMoleculeGraphError> {
    lower(molecule, true, false)
}

/// Lower one direct molecule with its admitted durable stereo reports.
///
/// CDML retains chemistry separately from its drawing tokens. This conversion
/// reconstructs those facts before handing a graph to a chemistry exporter.
/// Callers supply reports decoded by [`TypedDocument`] so malformed records
/// cannot be used as graph annotations.
pub(crate) fn document_molecule_coordinate_stereo_graph_v1(
    molecule: &Molecule,
    semantics: Option<&DocumentStereoSemanticReportV1>,
    depictions: Option<&DocumentStereoDepictionReportV1>,
) -> Result<DocumentMoleculeGraphV1, DocumentMoleculeGraphError> {
    // The reports below restore every representable directional fact. Avoid
    // treating their parallel CDML drawing token as an unsupported generic
    // graph-lowering style before that restoration occurs.
    let lowered = lower(molecule, true, true)?;
    let (graph, edges, records) = lowered.into_parts_with_atom_records();
    let graph = graph_with_stereo_semantics(graph, semantics)?;
    let atoms = graph.atoms().to_vec();
    let mut bonds = graph.bonds().to_vec();
    if let Some(depictions) = depictions {
        for depiction in depictions.directed_bonds() {
            let Some(bond) = bonds.get_mut(depiction.bond_index()) else {
                return Err(DocumentMoleculeGraphError::InvalidStereoFacts);
            };
            let direction = match depiction.presentation() {
                crate::DocumentBondPresentationV1::SolidWedge => BondDirection::BeginWedge,
                crate::DocumentBondPresentationV1::HashedWedge => BondDirection::BeginDash,
                _ => return Err(DocumentMoleculeGraphError::InvalidStereoFacts),
            };
            *bond = bond
                .clone()
                .with_stereo_facts(bond.stereo(), direction, bond.stereo_atoms());
        }
        for mark in depictions.double_bond_carrier_marks() {
            let Some(bond) = bonds.get_mut(mark.carrier_bond_index()) else {
                return Err(DocumentMoleculeGraphError::InvalidStereoFacts);
            };
            let direction = match mark.mark() {
                DocumentDoubleBondCarrierMarkV1::Up => BondDirection::EndUpRight,
                DocumentDoubleBondCarrierMarkV1::Down => BondDirection::EndDownRight,
            };
            *bond = bond
                .clone()
                .with_stereo_facts(bond.stereo(), direction, bond.stereo_atoms());
        }
    }
    let graph = MolGraph::new(atoms, bonds, graph.coordinates().cloned())
        .map_err(DocumentMoleculeGraphError::Graph)?;
    Ok(DocumentMoleculeGraphV1 {
        graph,
        edges,
        graph_position_to_record_id: records,
    })
}

/// Lower connectivity for fresh coordinates while preserving chemical stereo.
///
/// Directional wedges and hashes are drawing facts retained on the CDML source,
/// not native layout constraints. Semantic tetrahedral and double-bond facts do
/// constrain the native layout, so coordinate regeneration must pass them across
/// the chemistry boundary.
pub(crate) fn document_molecule_regeneration_stereo_graph_v1(
    molecule: &Molecule,
    semantics: Option<&DocumentStereoSemanticReportV1>,
) -> Result<DocumentMoleculeGraphV1, DocumentMoleculeGraphError> {
    let lowered = lower(molecule, false, true)?;
    let (graph, edges, records) = lowered.into_parts_with_atom_records();
    let graph = graph_with_stereo_semantics(graph, semantics)?;
    Ok(DocumentMoleculeGraphV1 {
        graph,
        edges,
        graph_position_to_record_id: records,
    })
}

fn graph_with_stereo_semantics(
    graph: MolGraph,
    semantics: Option<&DocumentStereoSemanticReportV1>,
) -> Result<MolGraph, DocumentMoleculeGraphError> {
    let mut atoms = graph.atoms().to_vec();
    let mut bonds = graph.bonds().to_vec();
    if let Some(semantics) = semantics {
        for stereo in semantics.tetrahedral() {
            let mut native_ligands = bonds
                .iter()
                .filter_map(|bond| {
                    if bond.start() == stereo.center() {
                        Some(DocumentStereoLigandV1::Atom(bond.end()))
                    } else if bond.end() == stereo.center() {
                        Some(DocumentStereoLigandV1::Atom(bond.start()))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();
            if let Some(sentinel) = stereo.ligands().iter().copied().find(|ligand| {
                matches!(
                    ligand,
                    DocumentStereoLigandV1::ExplicitHydrogen | DocumentStereoLigandV1::LonePair
                )
            }) {
                native_ligands.push(sentinel);
            }
            let native_ligands: [DocumentStereoLigandV1; 4] = native_ligands
                .try_into()
                .map_err(|_| DocumentMoleculeGraphError::InvalidStereoFacts)?;
            let parity =
                reorient_tetrahedral_parity_v1(stereo.parity(), stereo.ligands(), &native_ligands)
                    .map_err(|_| DocumentMoleculeGraphError::InvalidStereoFacts)?;
            let Some(atom) = atoms.get_mut(stereo.center()) else {
                return Err(DocumentMoleculeGraphError::InvalidStereoFacts);
            };
            *atom = atom.clone().with_chirality(match parity {
                DocumentTetrahedralParityV1::Clockwise => AtomChirality::TetrahedralCw,
                DocumentTetrahedralParityV1::CounterClockwise => AtomChirality::TetrahedralCcw,
            });
        }
        for stereo in semantics.double_bonds() {
            let Some(bond) = bonds.get_mut(stereo.bond_index()) else {
                return Err(DocumentMoleculeGraphError::InvalidStereoFacts);
            };
            let stereo_value = match stereo.configuration() {
                DocumentDoubleBondConfigurationV1::E => BondStereo::E,
                DocumentDoubleBondConfigurationV1::Z => BondStereo::Z,
            };
            *bond = bond.clone().with_stereo_facts(
                stereo_value,
                bond.direction(),
                Some((stereo.start_ligand(), stereo.end_ligand())),
            );
        }
    }
    MolGraph::new(atoms, bonds, graph.coordinates().cloned())
        .map_err(DocumentMoleculeGraphError::Graph)
}

fn lower(
    molecule: &Molecule,
    coordinates: bool,
    omit_drawing_styles: bool,
) -> Result<DocumentMoleculeGraphV1, DocumentMoleculeGraphError> {
    let mut positions = HashMap::new();
    let atoms = molecule
        .atoms()
        .iter()
        .enumerate()
        .map(|(index, atom)| {
            let identity = atom.identity().clone();
            positions.entry(identity).or_insert(index);
            DirectMoleculeGraphAtomFact::new(DirectMoleculeGraphAtomInput {
                element: atom.element().map(str::to_owned),
                position: ferrum_document_projection::Point3V1::new(
                    atom.position().x(),
                    atom.position().y(),
                    atom.position().z(),
                )
                .expect("typed core atom coordinates are finite"),
                formal_charge: atom.formal_charge(),
                isotope: atom.isotope(),
                explicit_hydrogens: atom.explicit_hydrogens(),
                valence: atom.valence(),
                multiplicity: atom.multiplicity(),
                free_sites: atom.free_sites(),
            })
        })
        .collect::<Vec<_>>();
    let non_atoms = molecule
        .groups()
        .iter()
        .map(|_| NonAtomVertexFact::new(NonAtomVertexKindV1::CompactGroup, 0))
        .chain(
            molecule
                .texts()
                .iter()
                .map(|_| NonAtomVertexFact::new(NonAtomVertexKindV1::MoleculeText, 0)),
        )
        .chain(
            molecule
                .queries()
                .iter()
                .map(|_| NonAtomVertexFact::new(NonAtomVertexKindV1::Query, 0)),
        )
        .collect();
    let endpoint = |reference: &VertexRef| match reference {
        VertexRef::Atom(id) => positions
            .get(id)
            .copied()
            .map(DirectMoleculeGraphEndpoint::Atom)
            .unwrap_or(DirectMoleculeGraphEndpoint::Unknown),
        _ => DirectMoleculeGraphEndpoint::NonAtom,
    };
    let bonds = molecule
        .bonds()
        .iter()
        .map(|bond| {
            DirectMoleculeGraphBondFact::new(
                endpoint(bond.start()),
                endpoint(bond.end()),
                bond.order(),
                // Depiction is retained in the source document. Coordinate generation
                // needs only chemical connectivity, so omitting it here permits a
                // position-only update without discarding a wedge or hashed wedge.
                if omit_drawing_styles {
                    None
                } else {
                    bond.style().cloned()
                },
            )
        })
        .collect();
    let facts = DirectMoleculeGraphFacts::new(atoms, bonds, non_atoms, coordinates);
    let mut accepted_identities = HashSet::new();
    let mut records = Vec::new();
    let (graph, edges) = lower_direct_molecule_graph_with_validated_atom(&facts, |atom_index| {
        let identity = molecule.atoms()[atom_index].identity().clone();
        if !accepted_identities.insert(identity.clone()) {
            return Err(DocumentMoleculeGraphError::DuplicateAtomIdentity { atom_index });
        }
        records.push(identity);
        Ok(())
    })
    .map_err(|error| match error {
        MoleculeGraphLoweringWithAtomError::Lowering(error) => map_error(error),
        MoleculeGraphLoweringWithAtomError::AtomCallback(error) => error,
    })?
    .into_parts();
    if graph.atoms().len() != records.len() {
        return Err(DocumentMoleculeGraphError::ResourceAllocation);
    }
    Ok(DocumentMoleculeGraphV1 {
        graph,
        edges,
        graph_position_to_record_id: records,
    })
}
fn map_error(error: MoleculeGraphLoweringError) -> DocumentMoleculeGraphError {
    match error {
        MoleculeGraphLoweringError::EmptyMolecule => DocumentMoleculeGraphError::EmptyMolecule,
        MoleculeGraphLoweringError::UnsupportedVertex { kind, count } => {
            DocumentMoleculeGraphError::UnsupportedVertex { kind, count }
        }
        MoleculeGraphLoweringError::MissingElement { atom_index } => {
            DocumentMoleculeGraphError::MissingElement { atom_index }
        }
        MoleculeGraphLoweringError::InvalidElement {
            atom_index,
            element,
            source,
        } => DocumentMoleculeGraphError::InvalidElement {
            atom_index,
            element,
            source,
        },
        MoleculeGraphLoweringError::UnsupportedAtomFact { atom_index, fact } => {
            DocumentMoleculeGraphError::UnsupportedAtomFact { atom_index, fact }
        }
        MoleculeGraphLoweringError::UnsupportedBondEndpoint { bond_index } => {
            DocumentMoleculeGraphError::UnsupportedBondEndpoint { bond_index }
        }
        MoleculeGraphLoweringError::UnsupportedBondStyle { bond_index } => {
            DocumentMoleculeGraphError::UnsupportedBondStyle { bond_index }
        }
        MoleculeGraphLoweringError::UnsupportedBondOrder { bond_index } => {
            DocumentMoleculeGraphError::UnsupportedBondOrder { bond_index }
        }
        MoleculeGraphLoweringError::Graph(error) => DocumentMoleculeGraphError::Graph(error),
        MoleculeGraphLoweringError::ResourceAllocation => {
            DocumentMoleculeGraphError::ResourceAllocation
        }
    }
}
/// A core molecule could not be lowered into a supported native chemistry graph.
#[derive(Debug, Error)]
pub enum DocumentMoleculeGraphError {
    /// Native graph lowering requires at least one atom.
    #[error("native chemistry requires a molecule with at least one atom")]
    EmptyMolecule,
    /// The core molecule contains a non-atom vertex class outside the lowering profile.
    #[error("native chemistry does not yet support {count} {kind} vertices")]
    UnsupportedVertex {
        /// Name of the unsupported vertex class.
        kind: &'static str,
        /// Number of vertices in that class.
        count: usize,
    },
    /// An atom repeats the source identity of an earlier atom.
    #[error("atom {atom_index} repeats an earlier durable identity")]
    DuplicateAtomIdentity {
        /// Zero-based index of the later atom.
        atom_index: usize,
    },
    /// An atom lacks an authored element symbol.
    #[error("atom {atom_index} has no element for native chemistry")]
    MissingElement {
        /// Zero-based index of the atom missing its symbol.
        atom_index: usize,
    },
    /// The supplied element could not be represented by the chemistry graph.
    #[error("atom {atom_index} element {element:?} is not supported: {source}")]
    InvalidElement {
        /// Zero-based index of the atom with the supplied element.
        atom_index: usize,
        /// Literal element symbol from the core atom.
        element: String,
        /// Element validation failure reported by graph construction.
        #[source]
        source: MolGraphError,
    },
    /// An atom carries a fact outside the current lowering profile.
    #[error("atom {atom_index} has unsupported {fact}")]
    UnsupportedAtomFact {
        /// Zero-based index of the atom carrying the fact.
        atom_index: usize,
        /// Name of the unsupported atom fact.
        fact: &'static str,
    },
    /// An endpoint is unresolved or identifies a non-atom vertex.
    #[error("bond {bond_index} has a non-atom or unresolved endpoint")]
    UnsupportedBondEndpoint {
        /// Zero-based index of the bond with the unsupported endpoint.
        bond_index: usize,
    },
    /// A source bond depiction cannot be represented by the graph lowerer.
    #[error("bond {bond_index} has a drawing style not supported by native chemistry")]
    UnsupportedBondStyle {
        /// Zero-based index of the bond carrying the unsupported style.
        bond_index: usize,
    },
    /// A source bond order is absent or outside the graph lowerer's profile.
    #[error("bond {bond_index} has an unsupported or absent bond order")]
    UnsupportedBondOrder {
        /// Zero-based index of the bond carrying the rejected order.
        bond_index: usize,
    },
    /// The resulting native graph failed validation.
    #[error(transparent)]
    Graph(#[from] MolGraphError),
    /// Admitted CDML stereo facts did not fit the reconstructed graph.
    #[error("admitted CDML stereo facts do not fit the molecule graph")]
    InvalidStereoFacts,
    /// Storage for the lowered graph or atom correspondence could not be reserved.
    #[error("native chemistry graph could not reserve owned storage")]
    ResourceAllocation,
}
