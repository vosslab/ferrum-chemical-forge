//! Document façade over the shared capability-free molecule graph lowerer.

use ferrum_chemistry::{MolGraph, MolGraphError};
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
    lower(molecule, false)
}
/// Lower a core molecule for coordinate-aware chemistry operations, preserving its authored positions.
///
/// # Errors
///
/// Rejects unsupported chemistry facts or coordinates and reports graph validation and storage failures.
pub fn document_molecule_coordinate_graph_v1(
    molecule: &Molecule,
) -> Result<DocumentMoleculeGraphV1, DocumentMoleculeGraphError> {
    lower(molecule, true)
}

fn lower(
    molecule: &Molecule,
    coordinates: bool,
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
                bond.style().cloned(),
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
    /// Storage for the lowered graph or atom correspondence could not be reserved.
    #[error("native chemistry graph could not reserve owned storage")]
    ResourceAllocation,
}
