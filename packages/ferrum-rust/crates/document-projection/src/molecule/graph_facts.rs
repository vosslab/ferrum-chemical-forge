//! Capability-free, complete molecule facts for pure chemistry lowering.

use ferrum_core::{BondOrder, BondStyle};
use serde::Serialize;
use thiserror::Error;

use crate::Point3V1;

/// Closed inventory of non-atom vertices that makes absence a chemistry fact.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NonAtomVertexKindV1 {
    /// A compact-group vertex with its own catalog identity.
    CompactGroup,
    /// A text vertex owned by the molecule.
    MoleculeText,
    /// A graph query retained as a non-elemental vertex.
    Query,
}

/// A retained non-atom's topology category only; it intentionally carries no identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NonAtomVertexFact {
    kind: NonAtomVertexKindV1,
    source_order: u32,
}
impl NonAtomVertexFact {
    /// Record a non-atom topology category at its molecule-child position.
    #[must_use]
    pub const fn new(kind: NonAtomVertexKindV1, source_order: u32) -> Self {
        Self { kind, source_order }
    }
    /// Return the topology category to report during graph lowering.
    #[must_use]
    pub const fn kind(self) -> NonAtomVertexKindV1 {
        self.kind
    }
    /// Return the absolute source position within the molecule.
    #[must_use]
    pub const fn source_order(self) -> u32 {
        self.source_order
    }
}

/// One atom input in the exact graph-position order.
#[derive(Clone, Debug, PartialEq)]
pub struct DirectMoleculeGraphAtomFact {
    element: Option<String>,
    position: Point3V1,
    formal_charge: Option<i32>,
    isotope: Option<u16>,
    explicit_hydrogens: Option<u16>,
    valence: Option<u16>,
    multiplicity: Option<u16>,
    free_sites: Option<u16>,
}

/// Complete authored atom facts in the lowerer's graph-position order.
#[derive(Clone, Debug, PartialEq)]
pub struct DirectMoleculeGraphAtomInput {
    /// Authored element token, when present.
    pub element: Option<String>,
    /// Finite Cartesian coordinates supplied by the source projection.
    pub position: Point3V1,
    /// Authored signed formal charge, when present.
    pub formal_charge: Option<i32>,
    /// Authored isotope mass number, when present.
    pub isotope: Option<u16>,
    /// Authored explicit hydrogen count, when present.
    pub explicit_hydrogens: Option<u16>,
    /// Authored valence override, when present.
    pub valence: Option<u16>,
    /// Authored multiplicity, when present.
    pub multiplicity: Option<u16>,
    /// Authored count of free sites, when present.
    pub free_sites: Option<u16>,
}
impl DirectMoleculeGraphAtomFact {
    /// Capture complete atom inputs while preserving unset chemistry fields.
    #[must_use]
    pub fn new(input: DirectMoleculeGraphAtomInput) -> Self {
        Self {
            element: input.element,
            position: input.position,
            formal_charge: input.formal_charge,
            isotope: input.isotope,
            explicit_hydrogens: input.explicit_hydrogens,
            valence: input.valence,
            multiplicity: input.multiplicity,
            free_sites: input.free_sites,
        }
    }
    /// Return the source element token for interpretation by the graph lowerer.
    #[must_use]
    pub fn element(&self) -> Option<&str> {
        self.element.as_deref()
    }
    /// Return the source position regardless of the coordinate inclusion policy.
    #[must_use]
    pub const fn position(&self) -> Point3V1 {
        self.position
    }
    /// Return the authored charge. Absence preserves the distinction from authored zero.
    #[must_use]
    pub const fn formal_charge(&self) -> Option<i32> {
        self.formal_charge
    }
    /// Return the isotope mass number if the source selects an isotope.
    #[must_use]
    pub const fn isotope(&self) -> Option<u16> {
        self.isotope
    }
    /// Return the authored hydrogen count without inferring implicit hydrogens.
    #[must_use]
    pub const fn explicit_hydrogens(&self) -> Option<u16> {
        self.explicit_hydrogens
    }
    /// Return the authored valence override without inferring it from bonds.
    #[must_use]
    pub const fn valence(&self) -> Option<u16> {
        self.valence
    }
    /// Return the authored multiplicity.
    #[must_use]
    pub const fn multiplicity(&self) -> Option<u16> {
        self.multiplicity
    }
    /// Return the authored free-site count.
    #[must_use]
    pub const fn free_sites(&self) -> Option<u16> {
        self.free_sites
    }
}

/// Closed endpoint category without a durable identifier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DirectMoleculeGraphEndpoint {
    /// An index into the atom facts of the same molecule.
    Atom(usize),
    /// A reference resolved to a retained non-atom vertex.
    NonAtom,
    /// An authored endpoint token did not resolve.
    Unknown,
    /// The bond record omitted the endpoint attribute.
    Missing,
}

/// One chemistry bond input in source order.
#[derive(Clone, Debug, PartialEq)]
pub struct DirectMoleculeGraphBondFact {
    start: DirectMoleculeGraphEndpoint,
    end: DirectMoleculeGraphEndpoint,
    order: Option<BondOrder>,
    style: Option<BondStyle>,
}
impl DirectMoleculeGraphBondFact {
    /// Record the ordered endpoints and any recognized bond order and style.
    #[must_use]
    pub const fn new(
        start: DirectMoleculeGraphEndpoint,
        end: DirectMoleculeGraphEndpoint,
        order: Option<BondOrder>,
        style: Option<BondStyle>,
    ) -> Self {
        Self {
            start,
            end,
            order,
            style,
        }
    }
    /// Return the first endpoint, preserving the stored bond direction.
    #[must_use]
    pub const fn start(&self) -> DirectMoleculeGraphEndpoint {
        self.start
    }
    /// Return the second endpoint, preserving the stored bond direction.
    #[must_use]
    pub const fn end(&self) -> DirectMoleculeGraphEndpoint {
        self.end
    }
    /// Return the recognized bond order when the source type maps to one.
    #[must_use]
    pub const fn order(&self) -> Option<BondOrder> {
        self.order
    }
    /// Return the recognized directional or display style, when mapped.
    #[must_use]
    pub fn style(&self) -> Option<&BondStyle> {
        self.style.as_ref()
    }
}

/// Complete, capability-free input to the shared native graph lowerer.
#[derive(Clone, Debug, PartialEq)]
pub struct DirectMoleculeGraphFacts {
    atoms: Vec<DirectMoleculeGraphAtomFact>,
    bonds: Vec<DirectMoleculeGraphBondFact>,
    non_atoms: Vec<NonAtomVertexFact>,
    include_coordinates: bool,
}
impl DirectMoleculeGraphFacts {
    /// Assemble ordered inputs with endpoints indexed into the supplied atom list.
    #[must_use]
    pub const fn new(
        atoms: Vec<DirectMoleculeGraphAtomFact>,
        bonds: Vec<DirectMoleculeGraphBondFact>,
        non_atoms: Vec<NonAtomVertexFact>,
        include_coordinates: bool,
    ) -> Self {
        Self {
            atoms,
            bonds,
            non_atoms,
            include_coordinates,
        }
    }
    /// Return atoms in the positional order used by bond endpoints.
    #[must_use]
    pub fn atoms(&self) -> &[DirectMoleculeGraphAtomFact] {
        &self.atoms
    }
    /// Return bonds in source order.
    #[must_use]
    pub fn bonds(&self) -> &[DirectMoleculeGraphBondFact] {
        &self.bonds
    }
    /// Return the non-atom inventory for rejecting unsupported graph topology.
    #[must_use]
    pub fn non_atoms(&self) -> &[NonAtomVertexFact] {
        &self.non_atoms
    }
    /// Return whether the lowerer is asked to retain source coordinates.
    #[must_use]
    pub const fn include_coordinates(&self) -> bool {
        self.include_coordinates
    }
}

/// Closed conversion refusal for projection-to-facts adaptation.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum DirectMoleculeGraphFactsError {
    /// A projected atom endpoint does not identify an atom in the same molecule.
    #[error("bond endpoint cannot be resolved against molecule atoms")]
    UnresolvedEndpoint,
}

#[cfg(test)]
mod tests {
    use super::NonAtomVertexKindV1;

    #[test]
    fn non_atom_vertex_kinds_use_stable_snake_case_wire_spelling() {
        for (kind, expected) in [
            (NonAtomVertexKindV1::CompactGroup, "\"compact_group\""),
            (NonAtomVertexKindV1::MoleculeText, "\"molecule_text\""),
            (NonAtomVertexKindV1::Query, "\"query\""),
        ] {
            assert_eq!(
                serde_json::to_string(&kind).expect("kind serializes"),
                expected
            );
        }
    }
}
