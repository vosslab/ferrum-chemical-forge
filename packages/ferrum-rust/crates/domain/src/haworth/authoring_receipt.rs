//! Closed-source authoring facts for one direct-glycosidic Haworth molecule.

use std::collections::BTreeMap;

use ferrum_core::{Molecule, RecordId};

use crate::haworth::{
    DirectGlycosidicHaworthBondStyleV1, DirectGlycosidicHaworthDepictionSpecV1,
    DirectGlycosidicHaworthPositionV1, DirectGlycosidicHaworthTopologyV1, HaworthError,
    HaworthPoint,
};

type DurableRingBondComponentsV1 = (
    RecordId,
    [RecordId; 2],
    DirectGlycosidicHaworthBondStyleV1,
    DirectGlycosidicHaworthPositionV1,
    u32,
);
type DurableCanonicalBondComponentsV1 = (
    RecordId,
    [RecordId; 2],
    AuthoredDirectGlycosidicHaworthBondRoleV1,
    DirectGlycosidicHaworthBondStyleV1,
    Option<DirectGlycosidicHaworthPositionV1>,
    u32,
);

/// The only atom elements authored by the closed direct Haworth profile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DirectGlycosidicHaworthAuthoringAtomElementV1 {
    /// Carbon.
    Carbon,
    /// Oxygen.
    Oxygen,
}

mod durable;
mod source;

/// One source atom selected into the detached authoring receipt.
#[derive(Clone, Debug, PartialEq)]
pub struct DirectGlycosidicHaworthSelectedAtomFactV1 {
    source_atom_identity: RecordId,
    element: DirectGlycosidicHaworthAuthoringAtomElementV1,
    local: HaworthPoint,
}

impl DirectGlycosidicHaworthSelectedAtomFactV1 {
    /// Return the source identity used only for later durable-ID allocation.
    #[must_use]
    pub const fn source_atom_identity(&self) -> &RecordId {
        &self.source_atom_identity
    }

    /// Return the exact selected C/O element retained while authority was live.
    #[must_use]
    pub const fn element(&self) -> DirectGlycosidicHaworthAuthoringAtomElementV1 {
        self.element
    }

    /// Return the receipt-local Haworth coordinate.
    #[must_use]
    pub const fn local(&self) -> HaworthPoint {
        self.local
    }
}

/// One source bond selected into the detached authoring receipt.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DirectGlycosidicHaworthSelectedBondFactV1 {
    source_bond_identity: RecordId,
    endpoints: [RecordId; 2],
    token: DirectGlycosidicHaworthBondStyleV1,
    haworth_position: Option<DirectGlycosidicHaworthPositionV1>,
}

impl DirectGlycosidicHaworthSelectedBondFactV1 {
    /// Return the source bond identity used only for later durable-ID allocation.
    #[must_use]
    pub const fn source_bond_identity(&self) -> &RecordId {
        &self.source_bond_identity
    }

    /// Return the canonical ordered endpoints.
    #[must_use]
    pub const fn endpoints(&self) -> &[RecordId; 2] {
        &self.endpoints
    }

    /// Return the closed `q1`, `w1`, or `n1` token.
    #[must_use]
    pub const fn token(&self) -> DirectGlycosidicHaworthBondStyleV1 {
        self.token
    }

    /// Return front/back only for ring edges.
    #[must_use]
    pub const fn haworth_position(&self) -> Option<DirectGlycosidicHaworthPositionV1> {
        self.haworth_position
    }
}

/// Immutable, detached facts for authoring one closed direct Haworth molecule.
///
/// This receipt deliberately omits source coordinates and all optional source
/// chemistry. Its private fields make the checked factory its normal boundary.
#[derive(Clone, Debug, PartialEq)]
pub struct DirectGlycosidicHaworthAuthoringReceiptV1 {
    atoms_in_canonical_order: Vec<DirectGlycosidicHaworthSelectedAtomFactV1>,
    bonds_in_canonical_order: Vec<DirectGlycosidicHaworthSelectedBondFactV1>,
    bounds: [HaworthPoint; 2],
    local_scale: f64,
    source_spec: DirectGlycosidicHaworthDepictionSpecV1,
}

/// Checked direct-Haworth depiction rebound to newly authored durable records.
#[derive(Clone, Debug, PartialEq)]
pub struct AuthoredDirectGlycosidicHaworthDepictionV1 {
    rings: [AuthoredDirectGlycosidicHaworthRingV1; 2],
    coordinates: std::collections::BTreeMap<RecordId, HaworthPoint>,
    ring_bonds: std::collections::BTreeMap<RecordId, AuthoredDirectGlycosidicHaworthRingBondV1>,
    bridge_bonds: std::collections::BTreeMap<RecordId, AuthoredDirectGlycosidicHaworthBridgeBondV1>,
    canonical_atoms: Vec<AuthoredDirectGlycosidicHaworthCanonicalAtomV1>,
    canonical_bonds: Vec<AuthoredDirectGlycosidicHaworthCanonicalBondV1>,
    bounds: [HaworthPoint; 2],
}

/// One durable atom retained in the checked authoring canonical order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthoredDirectGlycosidicHaworthCanonicalAtomV1 {
    atom: RecordId,
    authored_child_order: u32,
}

/// The direct-Haworth role of one durable bond.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuthoredDirectGlycosidicHaworthBondRoleV1 {
    /// A ring-cycle bond with an explicit Haworth depth.
    Ring,
    /// One of the two ordinary exterior-oxygen bridge bonds.
    Bridge,
}

/// One durable bond retained in the checked authoring canonical order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthoredDirectGlycosidicHaworthCanonicalBondV1 {
    bond: RecordId,
    endpoints: [RecordId; 2],
    role: AuthoredDirectGlycosidicHaworthBondRoleV1,
    token: DirectGlycosidicHaworthBondStyleV1,
    haworth_position: Option<DirectGlycosidicHaworthPositionV1>,
    authored_child_order: u32,
}

/// One checked Haworth ring with its durable bonds in canonical cycle order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthoredDirectGlycosidicHaworthRingV1 {
    ring_form: crate::haworth::RingForm,
    bonds_in_canonical_cycle_order: Vec<RecordId>,
}
/// One durable ring-cycle bond with its authored Haworth presentation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthoredDirectGlycosidicHaworthRingBondV1 {
    bond: RecordId,
    endpoints: [RecordId; 2],
    style: DirectGlycosidicHaworthBondStyleV1,
    haworth_position: DirectGlycosidicHaworthPositionV1,
    authored_child_order: u32,
}
/// An ordinary durable bond connecting a ring to the exterior bridge oxygen.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthoredDirectGlycosidicHaworthBridgeBondV1 {
    bond: RecordId,
    endpoints: [RecordId; 2],
    authored_child_order: u32,
}

impl AuthoredDirectGlycosidicHaworthDepictionV1 {
    pub(super) fn from_durable_profile(
        rings: [(crate::haworth::RingForm, Vec<RecordId>); 2],
        coordinates: BTreeMap<RecordId, HaworthPoint>,
        ring_bonds: Vec<DurableRingBondComponentsV1>,
        bridge_bonds: Vec<(RecordId, [RecordId; 2], u32)>,
        canonical_atoms: Vec<(RecordId, u32)>,
        canonical_bonds: Vec<DurableCanonicalBondComponentsV1>,
    ) -> Result<Self, HaworthError> {
        let bounds = source::bounds(coordinates.values().copied())?;
        let rings = rings.map(|(ring_form, bonds_in_canonical_cycle_order)| {
            AuthoredDirectGlycosidicHaworthRingV1 {
                ring_form,
                bonds_in_canonical_cycle_order,
            }
        });
        let ring_bonds = ring_bonds
            .into_iter()
            .map(
                |(bond, endpoints, style, haworth_position, authored_child_order)| {
                    (
                        bond.clone(),
                        AuthoredDirectGlycosidicHaworthRingBondV1 {
                            bond,
                            endpoints,
                            style,
                            haworth_position,
                            authored_child_order,
                        },
                    )
                },
            )
            .collect();
        let bridge_bonds = bridge_bonds
            .into_iter()
            .map(|(bond, endpoints, authored_child_order)| {
                (
                    bond.clone(),
                    AuthoredDirectGlycosidicHaworthBridgeBondV1 {
                        bond,
                        endpoints,
                        authored_child_order,
                    },
                )
            })
            .collect();
        let canonical_atoms = canonical_atoms
            .into_iter()
            .map(
                |(atom, authored_child_order)| AuthoredDirectGlycosidicHaworthCanonicalAtomV1 {
                    atom,
                    authored_child_order,
                },
            )
            .collect();
        let canonical_bonds = canonical_bonds
            .into_iter()
            .map(
                |(bond, endpoints, role, token, haworth_position, authored_child_order)| {
                    AuthoredDirectGlycosidicHaworthCanonicalBondV1 {
                        bond,
                        endpoints,
                        role,
                        token,
                        haworth_position,
                        authored_child_order,
                    }
                },
            )
            .collect();
        Ok(Self {
            rings,
            coordinates,
            ring_bonds,
            bridge_bonds,
            canonical_atoms,
            canonical_bonds,
            bounds,
        })
    }

    /// Borrow the two ring receipts in canonical depiction order.
    #[must_use]
    pub const fn rings(&self) -> &[AuthoredDirectGlycosidicHaworthRingV1; 2] {
        &self.rings
    }
    /// Borrow the authored coordinates keyed by durable atom identity.
    #[must_use]
    pub fn coordinates(&self) -> &std::collections::BTreeMap<RecordId, HaworthPoint> {
        &self.coordinates
    }
    /// Borrow the ring-cycle bonds keyed by durable bond identity.
    #[must_use]
    pub fn ring_bonds(
        &self,
    ) -> &std::collections::BTreeMap<RecordId, AuthoredDirectGlycosidicHaworthRingBondV1> {
        &self.ring_bonds
    }
    /// Borrow the two exterior oxygen bridge bonds keyed by durable bond identity.
    #[must_use]
    pub fn bridge_bonds(
        &self,
    ) -> &std::collections::BTreeMap<RecordId, AuthoredDirectGlycosidicHaworthBridgeBondV1> {
        &self.bridge_bonds
    }
    /// Return durable atoms in the original checked canonical authoring order.
    ///
    /// This sequence is retained at rebind time and is never recovered from the
    /// identity-keyed coordinate map.
    #[must_use]
    pub fn canonical_atoms(&self) -> &[AuthoredDirectGlycosidicHaworthCanonicalAtomV1] {
        &self.canonical_atoms
    }
    /// Return durable bonds in the original checked canonical authoring order.
    ///
    /// This sequence is retained at rebind time and is never recovered from the
    /// identity-keyed ring or bridge maps.
    #[must_use]
    pub fn canonical_bonds(&self) -> &[AuthoredDirectGlycosidicHaworthCanonicalBondV1] {
        &self.canonical_bonds
    }
    /// Return the authored bounding box as the componentwise minimum and maximum.
    #[must_use]
    pub const fn bounds(&self) -> [HaworthPoint; 2] {
        self.bounds
    }
}
impl AuthoredDirectGlycosidicHaworthCanonicalAtomV1 {
    /// Return the durable atom identity.
    #[must_use]
    pub const fn atom(&self) -> &RecordId {
        &self.atom
    }
    /// Return the authored molecule-child position.
    #[must_use]
    pub const fn authored_child_order(&self) -> u32 {
        self.authored_child_order
    }
}
impl AuthoredDirectGlycosidicHaworthCanonicalBondV1 {
    /// Return the durable bond identity.
    #[must_use]
    pub const fn bond(&self) -> &RecordId {
        &self.bond
    }
    /// Return the exact directed durable endpoints.
    #[must_use]
    pub const fn endpoints(&self) -> &[RecordId; 2] {
        &self.endpoints
    }
    /// Return whether this is a ring or bridge bond.
    #[must_use]
    pub const fn role(&self) -> AuthoredDirectGlycosidicHaworthBondRoleV1 {
        self.role
    }
    /// Return the closed `q1`, `w1`, or `n1` token.
    #[must_use]
    pub const fn token(&self) -> DirectGlycosidicHaworthBondStyleV1 {
        self.token
    }
    /// Return front/back for ring bonds, or `None` for bridge bonds.
    #[must_use]
    pub const fn haworth_position(&self) -> Option<DirectGlycosidicHaworthPositionV1> {
        self.haworth_position
    }
    /// Return the authored molecule-child position.
    #[must_use]
    pub const fn authored_child_order(&self) -> u32 {
        self.authored_child_order
    }
}
impl AuthoredDirectGlycosidicHaworthRingV1 {
    /// Return the chemical ring form of this depicted cycle.
    #[must_use]
    pub const fn ring_form(&self) -> crate::haworth::RingForm {
        self.ring_form
    }
    /// Borrow the durable ring bond IDs in checked cycle order.
    #[must_use]
    pub fn bonds_in_canonical_cycle_order(&self) -> &[RecordId] {
        &self.bonds_in_canonical_cycle_order
    }
}
impl AuthoredDirectGlycosidicHaworthRingBondV1 {
    /// Borrow this ring bond's durable identity.
    #[must_use]
    pub const fn bond(&self) -> &RecordId {
        &self.bond
    }
    /// Borrow the durable endpoints in authored start-to-end order.
    #[must_use]
    pub const fn endpoints(&self) -> &[RecordId; 2] {
        &self.endpoints
    }
    /// Return the exact bond presentation required for this ring edge.
    #[must_use]
    pub const fn style(&self) -> DirectGlycosidicHaworthBondStyleV1 {
        self.style
    }
    /// Return the front or back position of the edge in the depiction.
    #[must_use]
    pub const fn haworth_position(&self) -> DirectGlycosidicHaworthPositionV1 {
        self.haworth_position
    }
    /// Return this bond's position among the authored molecule children.
    #[must_use]
    pub const fn authored_child_order(&self) -> u32 {
        self.authored_child_order
    }
}
impl AuthoredDirectGlycosidicHaworthBridgeBondV1 {
    /// Borrow this bridge bond's durable identity.
    #[must_use]
    pub const fn bond(&self) -> &RecordId {
        &self.bond
    }
    /// Borrow the durable endpoints in authored start-to-end order.
    #[must_use]
    pub const fn endpoints(&self) -> &[RecordId; 2] {
        &self.endpoints
    }
    /// Return this bridge bond's position among the authored molecule children.
    #[must_use]
    pub const fn authored_child_order(&self) -> u32 {
        self.authored_child_order
    }
}

impl DirectGlycosidicHaworthAuthoringReceiptV1 {
    /// Return the checked source depiction used for detached rendering.
    #[must_use]
    pub const fn source_spec(&self) -> &DirectGlycosidicHaworthDepictionSpecV1 {
        &self.source_spec
    }

    /// Rebind checked facts to durable IDs in the receipt's atom and bond order.
    ///
    /// # Errors
    ///
    /// Returns an error when ID arrays do not match the receipt's lengths,
    /// kinds, or uniqueness requirements, or when translation or reconstructed
    /// depiction facts fail validation.
    pub fn authored_depiction_for_durable_commit_v1(
        &self,
        atoms: &[RecordId],
        bonds: &[RecordId],
        translation: HaworthPoint,
    ) -> Result<AuthoredDirectGlycosidicHaworthDepictionV1, HaworthError> {
        durable::authored_depiction_for_durable_commit_v1(self, atoms, bonds, translation)
    }
    /// Return selected atoms in ring-zero, ring-one, then bridge-oxygen order.
    #[must_use]
    pub fn atoms_in_canonical_order(&self) -> &[DirectGlycosidicHaworthSelectedAtomFactV1] {
        &self.atoms_in_canonical_order
    }

    /// Return ring-cycle then bridge bonds in canonical authoring order.
    #[must_use]
    pub fn bonds_in_canonical_order(&self) -> &[DirectGlycosidicHaworthSelectedBondFactV1] {
        &self.bonds_in_canonical_order
    }

    /// Return finite receipt-local bounds.
    #[must_use]
    pub const fn bounds(&self) -> [HaworthPoint; 2] {
        self.bounds
    }

    /// Return the one positive finite local geometry scale.
    #[must_use]
    pub const fn local_scale(&self) -> f64 {
        self.local_scale
    }
}

/// Build detached authoring facts from one complete closed C/O source molecule.
///
/// # Errors
///
/// Returns [`HaworthError`] when the supplied classification is stale or mixed,
/// the source graph is not exactly the closed profile, or local layout fails.
pub fn direct_glycosidic_haworth_authoring_receipt_v1(
    molecule: &Molecule,
    classification: DirectGlycosidicHaworthTopologyV1,
    local_scale: f64,
) -> Result<DirectGlycosidicHaworthAuthoringReceiptV1, HaworthError> {
    source::direct_glycosidic_haworth_authoring_receipt_v1(molecule, classification, local_scale)
}
