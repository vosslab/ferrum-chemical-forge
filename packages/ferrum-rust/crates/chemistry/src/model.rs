use std::collections::BTreeSet;

use thiserror::Error;

/// A supported chemical element, represented by its atomic number.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct AtomicNumber(u8);

impl AtomicNumber {
    /// Return the element's atomic number.
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }

    /// Return the canonical case-sensitive element symbol.
    #[must_use]
    pub fn symbol(self) -> &'static str {
        crate::element::symbol(self.0)
    }

    /// Resolve one canonical case-sensitive element symbol.
    ///
    /// # Errors
    ///
    /// Returns [`MolGraphError::UnsupportedElementSymbol`] for an unknown symbol
    /// or incorrect capitalization.
    pub fn from_symbol(symbol: &str) -> Result<Self, MolGraphError> {
        crate::element::atomic_number(symbol).map(Self)
    }
}

impl TryFrom<u8> for AtomicNumber {
    type Error = MolGraphError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        if !(1..=118).contains(&value) {
            return Err(MolGraphError::UnsupportedAtomicNumber { value });
        }
        Ok(Self(value))
    }
}

/// A Kekule bond order, independent of aromaticity.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum BondOrder {
    /// An authored aromatic bond whose Kekule order is not yet assigned.
    Aromatic,
    /// One shared electron pair.
    Single,
    /// Two shared electron pairs.
    Double,
    /// Three shared electron pairs.
    Triple,
    /// Four shared electron pairs.
    Quadruple,
}

/// Atom chirality carried by the molecular graph.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AtomChirality {
    /// No tetrahedral chirality is specified.
    Unspecified,
    /// RDKit tetrahedral clockwise chirality.
    TetrahedralCw,
    /// RDKit tetrahedral counter-clockwise chirality.
    TetrahedralCcw,
    /// A recognized but not otherwise modeled chirality class.
    Other,
}

/// Geometric stereo assignment on a bond.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BondStereo {
    /// The bond has no assigned stereo.
    None,
    /// Geometric stereo may apply, with either configuration allowed.
    Any,
    /// Higher-priority substituents lie on the same side of the bond.
    Z,
    /// Higher-priority substituents lie on opposite sides of the bond.
    E,
    /// The referenced substituents lie on the same side of the bond.
    Cis,
    /// The referenced substituents lie on opposite sides of the bond.
    Trans,
    /// A native stereo class outside the named Ferrum vocabulary.
    Other,
}

/// Directional annotation relative to a bond's ordered endpoints.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BondDirection {
    /// The bond carries no direction annotation.
    None,
    /// A solid wedge oriented from the starting atom.
    BeginWedge,
    /// A hashed wedge oriented from the starting atom.
    BeginDash,
    /// The ending direction rises in the adapter's drawing convention.
    EndUpRight,
    /// The ending direction falls in the adapter's drawing convention.
    EndDownRight,
    /// A native direction outside the named Ferrum vocabulary.
    Other,
}

impl BondDirection {
    fn allows_bond(self, order: BondOrder, aromatic: bool) -> bool {
        match self {
            Self::BeginWedge | Self::BeginDash => order == BondOrder::Single && !aromatic,
            Self::EndUpRight | Self::EndDownRight => order == BondOrder::Single || aromatic,
            Self::None | Self::Other => true,
        }
    }
}

impl TryFrom<u8> for BondOrder {
    type Error = MolGraphError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Aromatic),
            1 => Ok(Self::Single),
            2 => Ok(Self::Double),
            3 => Ok(Self::Triple),
            4 => Ok(Self::Quadruple),
            _ => Err(MolGraphError::UnsupportedBondOrder { value }),
        }
    }
}

/// One owned atom in [`MolGraph`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MolAtom {
    atomic_number: AtomicNumber,
    formal_charge: Option<i32>,
    isotope: Option<u16>,
    explicit_hydrogens: Option<u16>,
    aromatic: bool,
    chirality: AtomChirality,
    radical_electrons: u8,
    no_implicit: bool,
    atom_map_number: Option<u32>,
}

impl MolAtom {
    /// Create one atom with an optional isotope mass number.
    ///
    /// # Errors
    ///
    /// Returns [`MolGraphError::InvalidIsotope`] if the supplied mass number is zero.
    pub fn new(
        atomic_number: AtomicNumber,
        formal_charge: Option<i32>,
        isotope: Option<u16>,
        explicit_hydrogens: Option<u16>,
        aromatic: bool,
    ) -> Result<Self, MolGraphError> {
        if isotope.is_some_and(|mass_number| mass_number == 0) {
            return Err(MolGraphError::InvalidIsotope);
        }
        Ok(Self {
            atomic_number,
            formal_charge,
            isotope,
            explicit_hydrogens,
            aromatic,
            chirality: AtomChirality::Unspecified,
            radical_electrons: 0,
            no_implicit: false,
            atom_map_number: None,
        })
    }

    /// Return the element.
    #[must_use]
    pub const fn atomic_number(&self) -> AtomicNumber {
        self.atomic_number
    }

    /// Return the formal charge.
    #[must_use]
    pub const fn formal_charge(&self) -> Option<i32> {
        self.formal_charge
    }

    /// Return the optional isotope mass number.
    #[must_use]
    pub const fn isotope(&self) -> Option<u16> {
        self.isotope
    }

    /// Return the authored explicit-hydrogen count, if one was supplied.
    #[must_use]
    pub const fn explicit_hydrogens(&self) -> Option<u16> {
        self.explicit_hydrogens
    }

    /// Report whether this atom is aromatic.
    #[must_use]
    pub const fn is_aromatic(&self) -> bool {
        self.aromatic
    }

    /// Return the decoded chirality fact.
    #[must_use]
    pub const fn chirality(&self) -> AtomChirality {
        self.chirality
    }

    /// Return this atom with the supplied durable chirality assignment.
    ///
    /// The containing [`MolGraph`] validates graph-wide compatibility.  This
    /// builder keeps graph reconstruction independent of native adapter code.
    #[must_use]
    pub const fn with_chirality(mut self, chirality: AtomChirality) -> Self {
        self.chirality = chirality;
        self
    }

    /// Return the exact radical-electron count.
    #[must_use]
    pub const fn radical_electrons(&self) -> u8 {
        self.radical_electrons
    }

    /// Return this atom with an exact unpaired-electron count.
    ///
    /// The graph retains this source fact independently of its formal charge
    /// and explicit-hydrogen count. Boundaries with a narrower radical model
    /// decide which counts they can serialize.
    #[must_use]
    pub const fn with_radical_electrons(mut self, radical_electrons: u8) -> Self {
        self.radical_electrons = radical_electrons;
        self
    }

    /// Report whether RDKit disabled implicit hydrogens for this atom.
    #[must_use]
    pub const fn no_implicit(&self) -> bool {
        self.no_implicit
    }

    /// Return the optional source atom-map number.
    #[must_use]
    pub const fn atom_map_number(&self) -> Option<u32> {
        self.atom_map_number
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn from_native(
        atomic_number: AtomicNumber,
        formal_charge: i32,
        isotope: u16,
        explicit_hydrogens: u16,
        aromatic: bool,
        chirality: AtomChirality,
        radical_electrons: u8,
        no_implicit: bool,
        atom_map_number: u32,
    ) -> Result<Self, MolGraphError> {
        Ok(Self {
            atomic_number,
            formal_charge: Some(formal_charge),
            isotope: (isotope != 0).then_some(isotope),
            explicit_hydrogens: Some(explicit_hydrogens),
            aromatic,
            chirality,
            radical_electrons,
            no_implicit,
            atom_map_number: (atom_map_number != 0).then_some(atom_map_number),
        })
    }

    /// Return this atom with the source graph's stereochemical annotations.
    ///
    /// Kekulization changes aromatic assignments while preserving atom order
    /// and identity. Its compact native wire format therefore carries the
    /// changed atom facts and restores stereo from the checked source graph.
    #[must_use]
    pub(crate) const fn with_stereo_facts_from(mut self, source: &Self) -> Self {
        self.chirality = source.chirality;
        self.radical_electrons = source.radical_electrons;
        self.no_implicit = source.no_implicit;
        self.atom_map_number = source.atom_map_number;
        self
    }
}

/// One owned bond whose endpoints index [`MolGraph::atoms`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MolBond {
    start: usize,
    end: usize,
    order: BondOrder,
    aromatic: bool,
    stereo: BondStereo,
    direction: BondDirection,
    stereo_atoms: Option<(usize, usize)>,
}

/// A directional bond request that cannot be represented by the public model.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum MolBondDirectionError {
    /// A directional constructor needs a direction other than [`BondDirection::None`].
    #[error("a directed bond requires a direction")]
    DirectionRequired,
    /// The public model does not assign semantics to this direction.
    #[error("bond direction {direction:?} is unsupported")]
    UnsupportedDirection {
        /// Rejected direction.
        direction: BondDirection,
    },
    /// A modeled direction cannot annotate this bond kind.
    #[error(
        "bond direction {direction:?} requires a supported carrier, received {order:?} aromatic={aromatic}"
    )]
    InvalidCarrier {
        /// Requested direction.
        direction: BondDirection,
        /// Rejected bond order.
        order: BondOrder,
        /// Rejected aromaticity flag.
        aromatic: bool,
    },
}

impl MolBond {
    /// Create a bond. Endpoint and aromaticity validation occurs with its graph.
    #[must_use]
    pub const fn new(start: usize, end: usize, order: BondOrder, aromatic: bool) -> Self {
        Self {
            start,
            end,
            order,
            aromatic,
            stereo: BondStereo::None,
            direction: BondDirection::None,
            stereo_atoms: None,
        }
    }

    /// Create a public directional bond.
    ///
    /// # Errors
    ///
    /// Returns [`MolBondDirectionError`] for an absent or unsupported direction
    /// or an incompatible bond. Wedges and hashes require non-aromatic single
    /// bonds. E/Z carriers can also be aromatic.
    pub fn directed(
        start: usize,
        end: usize,
        order: BondOrder,
        aromatic: bool,
        direction: BondDirection,
    ) -> Result<Self, MolBondDirectionError> {
        match direction {
            BondDirection::None => return Err(MolBondDirectionError::DirectionRequired),
            BondDirection::Other => {
                return Err(MolBondDirectionError::UnsupportedDirection { direction });
            }
            BondDirection::BeginWedge
            | BondDirection::BeginDash
            | BondDirection::EndUpRight
            | BondDirection::EndDownRight => {}
        }
        if !direction.allows_bond(order, aromatic) {
            return Err(MolBondDirectionError::InvalidCarrier {
                direction,
                order,
                aromatic,
            });
        }
        Ok(Self {
            start,
            end,
            order,
            aromatic,
            stereo: BondStereo::None,
            direction,
            stereo_atoms: None,
        })
    }

    /// Return the first endpoint index.
    #[must_use]
    pub const fn start(&self) -> usize {
        self.start
    }

    /// Return the second endpoint index.
    #[must_use]
    pub const fn end(&self) -> usize {
        self.end
    }

    /// Return the Kekule order, even when the bond is aromatic.
    #[must_use]
    pub const fn order(&self) -> BondOrder {
        self.order
    }

    /// Report whether this bond is aromatic.
    #[must_use]
    pub const fn is_aromatic(&self) -> bool {
        self.aromatic
    }

    /// Return the exact bond stereo fact.
    #[must_use]
    pub const fn stereo(&self) -> BondStereo {
        self.stereo
    }

    /// Return the exact bond direction fact.
    #[must_use]
    pub const fn direction(&self) -> BondDirection {
        self.direction
    }

    /// Return the optional source stereo reference pair.
    #[must_use]
    pub const fn stereo_atoms(&self) -> Option<(usize, usize)> {
        self.stereo_atoms
    }

    /// Return this bond with durable stereo and directional facts.
    ///
    /// The containing [`MolGraph`] validates endpoint references and the
    /// permitted order and direction combinations.
    #[must_use]
    pub const fn with_stereo_facts(
        mut self,
        stereo: BondStereo,
        direction: BondDirection,
        stereo_atoms: Option<(usize, usize)>,
    ) -> Self {
        self.stereo = stereo;
        self.direction = direction;
        self.stereo_atoms = stereo_atoms;
        self
    }

    pub(crate) const fn from_native(
        start: usize,
        end: usize,
        order: BondOrder,
        aromatic: bool,
        stereo: BondStereo,
        direction: BondDirection,
        stereo_atoms: Option<(usize, usize)>,
    ) -> Self {
        Self {
            start,
            end,
            order,
            aromatic,
            stereo,
            direction,
            stereo_atoms,
        }
    }

    /// Return this bond with the source graph's stereochemical annotations.
    ///
    /// Kekulization changes aromatic assignments while preserving bond order
    /// and identity. Its compact native wire format therefore carries the
    /// changed bond facts and restores stereo from the checked source graph.
    #[must_use]
    pub(crate) const fn with_stereo_facts_from(mut self, source: &Self) -> Self {
        self.stereo = source.stereo;
        self.direction = source.direction;
        self.stereo_atoms = source.stereo_atoms;
        self
    }
}

/// One finite two-dimensional atom coordinate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point2 {
    x: f64,
    y: f64,
}

impl Point2 {
    /// Create one finite coordinate.
    ///
    /// # Errors
    ///
    /// Returns [`MolGraphError::NonFiniteCoordinate`] for NaN or infinity.
    pub fn new(x: f64, y: f64) -> Result<Self, MolGraphError> {
        if !x.is_finite() || !y.is_finite() {
            return Err(MolGraphError::NonFiniteCoordinate);
        }
        Ok(Self { x, y })
    }

    /// Return the horizontal coordinate.
    #[must_use]
    pub const fn x(&self) -> f64 {
        self.x
    }

    /// Return the vertical coordinate.
    #[must_use]
    pub const fn y(&self) -> f64 {
        self.y
    }
}

/// A complete, ordered coordinate set for a graph's atoms.
#[derive(Clone, Debug, PartialEq)]
pub struct Coordinates(Vec<Point2>);

impl Coordinates {
    /// Keep coordinates owned and in the same order as the graph's atoms.
    #[must_use]
    pub fn new(points: Vec<Point2>) -> Self {
        Self(points)
    }

    /// Return coordinates in atom order.
    #[must_use]
    pub fn points(&self) -> &[Point2] {
        &self.0
    }
}

/// An immutable molecule graph and its canonical SMILES label.
#[derive(Clone, Debug, PartialEq)]
pub struct SmilesMolecule {
    canonical_smiles: String,
    molecule: MolGraph,
}

impl SmilesMolecule {
    /// Construct a complete engine-independent SMILES result.
    ///
    /// # Errors
    ///
    /// Returns [`MolGraphError::InvalidCanonicalSmiles`] if the label is empty
    /// or contains NUL.
    pub fn new(
        canonical_smiles: impl Into<String>,
        molecule: MolGraph,
    ) -> Result<Self, MolGraphError> {
        let canonical_smiles = canonical_smiles.into();
        if canonical_smiles.is_empty() || canonical_smiles.as_bytes().contains(&0) {
            return Err(MolGraphError::InvalidCanonicalSmiles);
        }
        Ok(Self {
            canonical_smiles,
            molecule,
        })
    }

    /// Return the canonical label produced by the selected native profile.
    #[must_use]
    pub fn canonical_smiles(&self) -> &str {
        &self.canonical_smiles
    }

    /// Return all graph facts and atom-order-aligned coordinates.
    #[must_use]
    pub fn molecule(&self) -> &MolGraph {
        &self.molecule
    }
}

/// An immutable, validated molecular graph.
#[derive(Clone, Debug, PartialEq)]
pub struct MolGraph {
    atoms: Vec<MolAtom>,
    bonds: Vec<MolBond>,
    coordinates: Option<Coordinates>,
}

impl MolGraph {
    /// Construct a graph after validating its structural invariants.
    ///
    /// # Errors
    ///
    /// Returns [`MolGraphError`] for a coordinate-count mismatch, invalid
    /// endpoints, duplicate bonds, or inconsistent aromaticity, direction, or
    /// stereo references.
    pub fn new(
        atoms: Vec<MolAtom>,
        bonds: Vec<MolBond>,
        coordinates: Option<Coordinates>,
    ) -> Result<Self, MolGraphError> {
        if let Some(points) = &coordinates
            && points.points().len() != atoms.len()
        {
            return Err(MolGraphError::IncompleteCoordinates {
                atom_count: atoms.len(),
                coordinate_count: points.points().len(),
            });
        }

        let mut seen_edges = BTreeSet::new();
        for (bond_index, bond) in bonds.iter().enumerate() {
            if bond.start >= atoms.len() || bond.end >= atoms.len() {
                return Err(MolGraphError::EndpointOutOfRange {
                    start: bond.start,
                    end: bond.end,
                    atom_count: atoms.len(),
                });
            }
            if bond.start == bond.end {
                return Err(MolGraphError::SelfBond { atom: bond.start });
            }
            let edge = (bond.start.min(bond.end), bond.start.max(bond.end));
            if !seen_edges.insert(edge) {
                return Err(MolGraphError::DuplicateBond {
                    start: edge.0,
                    end: edge.1,
                });
            }
            if bond.aromatic && (!atoms[bond.start].aromatic || !atoms[bond.end].aromatic) {
                return Err(MolGraphError::AromaticBondNeedsAromaticAtoms {
                    start: bond.start,
                    end: bond.end,
                });
            }
            if !bond.aromatic && bond.order == BondOrder::Aromatic {
                return Err(MolGraphError::AromaticOrderNeedsAromaticBond {
                    start: bond.start,
                    end: bond.end,
                });
            }
            if bond.aromatic && matches!(bond.order, BondOrder::Triple | BondOrder::Quadruple) {
                return Err(MolGraphError::InvalidAromaticBondOrder { order: bond.order });
            }
            if !bond.direction.allows_bond(bond.order, bond.aromatic) {
                return Err(MolGraphError::InvalidDirectionCarrier {
                    bond_index,
                    direction: bond.direction,
                    order: bond.order,
                    aromatic: bond.aromatic,
                });
            }
        }

        // Ligand bonds may follow the double bond in source order.
        let adjacent = |a: usize, b: usize| seen_edges.contains(&(a.min(b), a.max(b)));
        for bond in &bonds {
            if let Some((first, second)) = bond.stereo_atoms {
                if first == second
                    || first == bond.end
                    || second == bond.start
                    || !adjacent(bond.start, first)
                    || !adjacent(bond.end, second)
                {
                    return Err(MolGraphError::InvalidStereoReferences);
                }
            } else if !matches!(bond.stereo, BondStereo::None | BondStereo::Any) {
                return Err(MolGraphError::MissingStereoReferences);
            }
        }

        Ok(Self {
            atoms,
            bonds,
            coordinates,
        })
    }

    /// Return atoms in stable graph order.
    #[must_use]
    pub fn atoms(&self) -> &[MolAtom] {
        &self.atoms
    }

    /// Return bonds in stable graph order.
    #[must_use]
    pub fn bonds(&self) -> &[MolBond] {
        &self.bonds
    }

    /// Return this graph without source atom-map numbers.
    ///
    /// The graph order, coordinates, and stereochemical facts remain unchanged.
    #[must_use]
    pub fn without_atom_maps(mut self) -> Self {
        self.atoms = self
            .atoms
            .into_iter()
            .map(|mut atom| {
                atom.atom_map_number = None;
                atom
            })
            .collect();
        self
    }

    /// Return the complete coordinate set, if the graph has one.
    #[must_use]
    pub fn coordinates(&self) -> Option<&Coordinates> {
        self.coordinates.as_ref()
    }

    /// Return this graph with its atom-order-aligned coordinates replaced.
    ///
    /// This intentionally preserves every atom, bond, aromaticity flag, and
    /// stereochemical fact carried by the parsed graph.
    ///
    /// # Errors
    ///
    /// Returns [`MolGraphError::IncompleteCoordinates`] when the coordinate
    /// count does not match the graph's atom count.
    pub fn with_coordinates(mut self, coordinates: Coordinates) -> Result<Self, MolGraphError> {
        if coordinates.points().len() != self.atoms.len() {
            return Err(MolGraphError::IncompleteCoordinates {
                atom_count: self.atoms.len(),
                coordinate_count: coordinates.points().len(),
            });
        }
        self.coordinates = Some(coordinates);
        Ok(self)
    }

    /// Validate the stricter aromatic form accepted by a kekulization engine.
    ///
    /// [`Self::new`] intentionally also accepts a post-kekulized aromatic graph,
    /// whose aromatic bonds retain their flag while carrying `Single` or `Double`
    /// order. An input graph has not yet made that assignment, so each aromatic
    /// bond must instead carry [`BondOrder::Aromatic`].
    ///
    /// # Errors
    ///
    /// Returns [`MolGraphError`] if an aromatic bond already has a Kekule order
    /// or its order, flag, and endpoints disagree.
    pub fn validate_kekulize_input(&self) -> Result<(), MolGraphError> {
        for bond in &self.bonds {
            if bond.aromatic {
                if bond.order != BondOrder::Aromatic {
                    return Err(MolGraphError::KekulizeInputNeedsAromaticOrder {
                        start: bond.start,
                        end: bond.end,
                        order: bond.order,
                    });
                }
                if !self.atoms[bond.start].aromatic || !self.atoms[bond.end].aromatic {
                    return Err(MolGraphError::AromaticBondNeedsAromaticAtoms {
                        start: bond.start,
                        end: bond.end,
                    });
                }
            } else if bond.order == BondOrder::Aromatic {
                return Err(MolGraphError::AromaticOrderNeedsAromaticBond {
                    start: bond.start,
                    end: bond.end,
                });
            }
        }
        Ok(())
    }
}

/// A rejected value or violated [`MolGraph`] invariant.
#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum MolGraphError {
    /// A canonical SMILES result must be nonempty and contain no NUL byte.
    #[error("canonical SMILES must be nonempty and contain no NUL byte")]
    InvalidCanonicalSmiles,
    /// The value does not identify a supported element.
    #[error("unsupported atomic number: {value}")]
    UnsupportedAtomicNumber {
        /// Atomic number outside the supported 1-118 range.
        value: u8,
    },
    /// The value is not one of the 118 canonical case-sensitive element symbols.
    #[error("unsupported element symbol: {value}")]
    UnsupportedElementSymbol {
        /// Rejected source symbol, including its original capitalization.
        value: String,
    },
    /// The value is not a supported Kekule bond order.
    #[error("unsupported bond order: {value}")]
    UnsupportedBondOrder {
        /// Order code that the conversion could not recognize.
        value: u8,
    },
    /// Isotope mass zero is not meaningful.
    #[error("isotope mass number must be positive")]
    InvalidIsotope,
    /// Coordinates must be finite.
    #[error("coordinate values must be finite")]
    NonFiniteCoordinate,
    /// Coordinates must describe every atom or no atoms.
    #[error("coordinate count {coordinate_count} does not match atom count {atom_count}")]
    IncompleteCoordinates {
        /// Number of graph atoms.
        atom_count: usize,
        /// Number of supplied coordinate pairs.
        coordinate_count: usize,
    },
    /// A bond endpoint does not identify an atom in this graph.
    #[error("bond endpoints {start} and {end} are outside {atom_count} atoms")]
    EndpointOutOfRange {
        /// First endpoint.
        start: usize,
        /// Second endpoint.
        end: usize,
        /// Number of graph atoms.
        atom_count: usize,
    },
    /// A bond may not connect an atom to itself.
    #[error("self bond at atom {atom}")]
    SelfBond {
        /// The atom used at both endpoints.
        atom: usize,
    },
    /// An undirected atom pair has more than one bond.
    #[error("duplicate bond between atoms {start} and {end}")]
    DuplicateBond {
        /// Lower endpoint.
        start: usize,
        /// Higher endpoint.
        end: usize,
    },
    /// Aromatic bonds require aromatic atoms at both endpoints.
    #[error("aromatic bond between atoms {start} and {end} needs aromatic endpoints")]
    AromaticBondNeedsAromaticAtoms {
        /// First endpoint.
        start: usize,
        /// Second endpoint.
        end: usize,
    },
    /// An authored aromatic order requires an aromatic bond flag.
    #[error("aromatic order between atoms {start} and {end} needs an aromatic bond flag")]
    AromaticOrderNeedsAromaticBond {
        /// First endpoint.
        start: usize,
        /// Second endpoint.
        end: usize,
    },
    /// A kekulization input must not contain an already assigned aromatic order.
    #[error("kekulization input bond between atoms {start} and {end} has {order:?} order")]
    KekulizeInputNeedsAromaticOrder {
        /// First endpoint.
        start: usize,
        /// Second endpoint.
        end: usize,
        /// Already assigned order.
        order: BondOrder,
    },
    /// Aromaticity cannot accompany triple or quadruple Kekule bonds.
    #[error("aromatic bond cannot have {order:?} Kekule order")]
    InvalidAromaticBondOrder {
        /// Rejected Kekule order.
        order: BondOrder,
    },
    /// The direction is incompatible with the carrier bond.
    #[error(
        "bond {bond_index} direction {direction:?} requires a supported carrier, received {order:?} aromatic={aromatic}"
    )]
    InvalidDirectionCarrier {
        /// Source-order bond position.
        bond_index: usize,
        /// Rejected native direction.
        direction: BondDirection,
        /// Rejected bond order.
        order: BondOrder,
        /// Rejected aromaticity flag.
        aromatic: bool,
    },
    /// Stereo references must be distinct ligands of the respective bond endpoints.
    #[error("stereo references must name distinct ligands bonded to their respective endpoints")]
    InvalidStereoReferences,
    /// Stereo values other than `None` need a pair of reference atoms.
    #[error("bond stereo requires source atom references")]
    MissingStereoReferences,
}

#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
