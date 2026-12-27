use ferrum_chemistry::{
    AtomicNumber, BondOrder as ChemistryBondOrder, Coordinates, MolAtom, MolBond, MolGraph,
    MolGraphError, Point2,
};
use ferrum_core::{BondOrder, BondStyle};
use ferrum_document_projection::{
    DirectMoleculeGraphEndpoint, DirectMoleculeGraphFacts, NonAtomVertexKindV1,
};
use thiserror::Error;

/// A native graph and its exact positional edges; no durable document identity is retained.
pub struct LoweredMoleculeGraph {
    graph: MolGraph,
    edges: Vec<(usize, usize)>,
}

impl LoweredMoleculeGraph {
    /// Consume the result and return its graph and positional edge list in input bond order.
    #[must_use]
    pub fn into_parts(self) -> (MolGraph, Vec<(usize, usize)>) {
        (self.graph, self.edges)
    }
}

/// Closed pure-lowering failures.
#[derive(Debug, Error)]
pub enum MoleculeGraphLoweringError {
    /// The projection supplied no atoms.
    #[error("native chemistry requires a molecule with at least one atom")]
    EmptyMolecule,
    /// A category of non-atom vertices prevents direct graph construction.
    #[error("native chemistry does not yet support {count} {kind} vertices")]
    UnsupportedVertex {
        /// Diagnostic name in precedence order: group, molecule text, then query.
        kind: &'static str,
        /// Number of projected vertices in that category.
        count: usize,
    },
    /// The atom has no authored element symbol.
    #[error("atom {atom_index} has no element for native chemistry")]
    MissingElement {
        /// Zero-based position in the input atom list.
        atom_index: usize,
    },
    /// The atom's element symbol could not be converted to an atomic number.
    #[error("atom {atom_index} element {element:?} is not supported: {source}")]
    InvalidElement {
        /// Zero-based position in the input atom list.
        atom_index: usize,
        /// Authored symbol rejected by the chemistry graph.
        element: String,
        /// Chemistry error explaining the symbol rejection.
        #[source]
        source: MolGraphError,
    },
    /// The atom carries authored semantics outside the direct graph profile.
    #[error("atom {atom_index} has unsupported {fact}")]
    UnsupportedAtomFact {
        /// Zero-based position in the input atom list.
        atom_index: usize,
        /// Name of the first refused authored property on this atom.
        fact: &'static str,
    },
    /// A bond endpoint does not resolve to an input atom position.
    #[error("bond {bond_index} has a non-atom or unresolved endpoint")]
    UnsupportedBondEndpoint {
        /// Zero-based position in the input bond list.
        bond_index: usize,
    },
    /// A bond uses presentation other than an ordinary stroke or unspecified style.
    #[error("bond {bond_index} has a drawing style not supported by native chemistry")]
    UnsupportedBondStyle {
        /// Zero-based position in the input bond list.
        bond_index: usize,
    },
    /// A bond does not specify single, double, or triple order.
    #[error("bond {bond_index} has an unsupported or absent bond order")]
    UnsupportedBondOrder {
        /// Zero-based position in the input bond list.
        bond_index: usize,
    },
    /// The native atom, point, or graph constructor rejected the lowered facts.
    #[error(transparent)]
    Graph(#[from] MolGraphError),
    /// Storage for the graph or its positional edge list could not be reserved.
    #[error("native chemistry graph could not reserve owned storage")]
    ResourceAllocation,
}

/// Failure from lowering with a caller-owned observation of each valid atom.
///
/// The callback runs after the current atom's chemistry facts pass validation.
/// It runs before validation of that atom's coordinates and before any bond
/// validation.
#[derive(Debug)]
pub enum MoleculeGraphLoweringWithAtomError<E> {
    /// Fact validation or graph construction failed.
    Lowering(MoleculeGraphLoweringError),
    /// The caller rejected an atom after its chemistry facts passed validation.
    AtomCallback(E),
}

/// Lower one complete pure fact set. Atom input order defines graph position.
///
/// When requested, coordinates use document X and negated document Y. The Z
/// component is omitted.
///
/// # Examples
///
/// ```
/// use ferrum_document_projection::{
///     DirectMoleculeGraphAtomFact, DirectMoleculeGraphAtomInput, DirectMoleculeGraphFacts, Point3V1,
/// };
/// use ferrum_graph_lowering::lower_direct_molecule_graph;
///
/// let carbon = DirectMoleculeGraphAtomFact::new(DirectMoleculeGraphAtomInput {
///     element: Some("C".to_owned()),
///     position: Point3V1::new(3.0, 2.0, 0.0)?,
///     formal_charge: None,
///     isotope: None,
///     explicit_hydrogens: None,
///     valence: None,
///     multiplicity: None,
///     free_sites: None,
/// });
/// let facts = DirectMoleculeGraphFacts::new(vec![carbon], vec![], vec![], true);
/// let (graph, edges) = lower_direct_molecule_graph(&facts)?.into_parts();
/// assert_eq!(graph.atoms().len(), 1);
/// assert!(edges.is_empty());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns an error if the projection has no atoms, carries unsupported or
/// malformed facts, or cannot be represented by an allocated native graph.
pub fn lower_direct_molecule_graph(
    facts: &DirectMoleculeGraphFacts,
) -> Result<LoweredMoleculeGraph, MoleculeGraphLoweringError> {
    lower_direct_molecule_graph_with_validated_atom(facts, |_| {
        Ok::<(), std::convert::Infallible>(())
    })
    .map_err(|error| match error {
        MoleculeGraphLoweringWithAtomError::Lowering(error) => error,
        MoleculeGraphLoweringWithAtomError::AtomCallback(never) => match never {},
    })
}

/// Lower facts while observing each atom immediately after shared validation.
///
/// The callback receives zero-based atom positions in input order, before
/// validating the current atom's coordinates. Its observations are incremental:
/// a later coordinate, atom, or bond may still prevent production of a graph.
///
/// # Errors
///
/// Returns the first lowering or callback error. Callback errors stop traversal
/// before the current atom's coordinates or any later facts are processed.
pub fn lower_direct_molecule_graph_with_validated_atom<E>(
    facts: &DirectMoleculeGraphFacts,
    mut on_validated_atom: impl FnMut(usize) -> Result<(), E>,
) -> Result<LoweredMoleculeGraph, MoleculeGraphLoweringWithAtomError<E>> {
    if facts.atoms().is_empty() {
        return Err(MoleculeGraphLoweringWithAtomError::Lowering(
            MoleculeGraphLoweringError::EmptyMolecule,
        ));
    }
    for selected_kind in [
        NonAtomVertexKindV1::CompactGroup,
        NonAtomVertexKindV1::MoleculeText,
        NonAtomVertexKindV1::Query,
    ] {
        let count = facts
            .non_atoms()
            .iter()
            .filter(|value| value.kind() == selected_kind)
            .count();
        if count == 0 {
            continue;
        }
        let kind = match selected_kind {
            NonAtomVertexKindV1::CompactGroup => "group",
            NonAtomVertexKindV1::MoleculeText => "molecule text",
            NonAtomVertexKindV1::Query => "query",
        };
        return Err(MoleculeGraphLoweringWithAtomError::Lowering(
            MoleculeGraphLoweringError::UnsupportedVertex { kind, count },
        ));
    }
    let mut atoms = Vec::new();
    atoms.try_reserve_exact(facts.atoms().len()).map_err(|_| {
        MoleculeGraphLoweringWithAtomError::Lowering(MoleculeGraphLoweringError::ResourceAllocation)
    })?;
    let mut points = Vec::new();
    if facts.include_coordinates() {
        points.try_reserve_exact(facts.atoms().len()).map_err(|_| {
            MoleculeGraphLoweringWithAtomError::Lowering(
                MoleculeGraphLoweringError::ResourceAllocation,
            )
        })?;
    }
    for (atom_index, atom) in facts.atoms().iter().enumerate() {
        for (fact, present) in [
            ("authored valence", atom.valence().is_some()),
            ("authored free sites", atom.free_sites().is_some()),
        ] {
            if present {
                return Err(MoleculeGraphLoweringWithAtomError::Lowering(
                    MoleculeGraphLoweringError::UnsupportedAtomFact { atom_index, fact },
                ));
            }
        }
        let element = atom
            .element()
            .ok_or(MoleculeGraphLoweringWithAtomError::Lowering(
                MoleculeGraphLoweringError::MissingElement { atom_index },
            ))?;
        let atomic_number = AtomicNumber::from_symbol(element).map_err(|source| {
            MoleculeGraphLoweringWithAtomError::Lowering(
                MoleculeGraphLoweringError::InvalidElement {
                    atom_index,
                    element: element.to_owned(),
                    source,
                },
            )
        })?;
        let radical_electrons = atom
            .multiplicity()
            .unwrap_or(1)
            .checked_sub(1)
            .and_then(|count| u8::try_from(count).ok())
            .ok_or(MoleculeGraphLoweringWithAtomError::Lowering(
                MoleculeGraphLoweringError::UnsupportedAtomFact {
                    atom_index,
                    fact: "authored multiplicity",
                },
            ))?;
        atoms.push(
            MolAtom::new(
                atomic_number,
                atom.formal_charge(),
                atom.isotope(),
                atom.explicit_hydrogens(),
                false,
            )
            .map_err(|error| {
                MoleculeGraphLoweringWithAtomError::Lowering(MoleculeGraphLoweringError::Graph(
                    error,
                ))
            })?
            .with_radical_electrons(radical_electrons),
        );
        on_validated_atom(atom_index).map_err(MoleculeGraphLoweringWithAtomError::AtomCallback)?;
        if facts.include_coordinates() {
            points.push(
                Point2::new(atom.position().x(), -atom.position().y()).map_err(|error| {
                    MoleculeGraphLoweringWithAtomError::Lowering(MoleculeGraphLoweringError::Graph(
                        error,
                    ))
                })?,
            );
        }
    }
    let mut bonds = Vec::new();
    bonds.try_reserve_exact(facts.bonds().len()).map_err(|_| {
        MoleculeGraphLoweringWithAtomError::Lowering(MoleculeGraphLoweringError::ResourceAllocation)
    })?;
    let mut edges = Vec::new();
    edges.try_reserve_exact(facts.bonds().len()).map_err(|_| {
        MoleculeGraphLoweringWithAtomError::Lowering(MoleculeGraphLoweringError::ResourceAllocation)
    })?;
    for (bond_index, bond) in facts.bonds().iter().enumerate() {
        if bond
            .style()
            .is_some_and(|style| style != &BondStyle::Normal)
        {
            return Err(MoleculeGraphLoweringWithAtomError::Lowering(
                MoleculeGraphLoweringError::UnsupportedBondStyle { bond_index },
            ));
        }
        let endpoint = |endpoint| match endpoint {
            DirectMoleculeGraphEndpoint::Atom(index) if index < facts.atoms().len() => Ok(index),
            _ => Err(MoleculeGraphLoweringWithAtomError::Lowering(
                MoleculeGraphLoweringError::UnsupportedBondEndpoint { bond_index },
            )),
        };
        let start = endpoint(bond.start())?;
        let end = endpoint(bond.end())?;
        let order = match bond.order() {
            Some(BondOrder::Single) => ChemistryBondOrder::Single,
            Some(BondOrder::Double) => ChemistryBondOrder::Double,
            Some(BondOrder::Triple) => ChemistryBondOrder::Triple,
            Some(BondOrder::Aromatic | BondOrder::Other(_)) | None => {
                return Err(MoleculeGraphLoweringWithAtomError::Lowering(
                    MoleculeGraphLoweringError::UnsupportedBondOrder { bond_index },
                ));
            }
        };
        bonds.push(MolBond::new(start, end, order, false));
        edges.push((start, end));
    }
    Ok(LoweredMoleculeGraph {
        graph: MolGraph::new(
            atoms,
            bonds,
            facts
                .include_coordinates()
                .then(|| Coordinates::new(points)),
        )
        .map_err(|error| {
            MoleculeGraphLoweringWithAtomError::Lowering(MoleculeGraphLoweringError::Graph(error))
        })?,
        edges,
    })
}

#[cfg(test)]
#[path = "direct_molecule_graph_tests.rs"]
mod tests;
