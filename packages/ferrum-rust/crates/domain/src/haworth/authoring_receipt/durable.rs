//! Durable-ID rebinding for a checked direct Haworth authoring receipt.

use std::collections::{BTreeMap, BTreeSet};

use ferrum_core::RecordId;

use crate::haworth::{DirectGlycosidicHaworthBondStyleV1, HaworthError, HaworthPoint};

use super::{
    AuthoredDirectGlycosidicHaworthBondRoleV1, AuthoredDirectGlycosidicHaworthBridgeBondV1,
    AuthoredDirectGlycosidicHaworthCanonicalAtomV1, AuthoredDirectGlycosidicHaworthCanonicalBondV1,
    AuthoredDirectGlycosidicHaworthDepictionV1, AuthoredDirectGlycosidicHaworthRingBondV1,
    AuthoredDirectGlycosidicHaworthRingV1, DirectGlycosidicHaworthAuthoringReceiptV1, source,
};

/// Rebind checked receipt facts to durable identities and a finite translation.
pub(super) fn authored_depiction_for_durable_commit_v1(
    receipt: &DirectGlycosidicHaworthAuthoringReceiptV1,
    atoms: &[RecordId],
    bonds: &[RecordId],
    translation: HaworthPoint,
) -> Result<AuthoredDirectGlycosidicHaworthDepictionV1, HaworthError> {
    if !translation.x.is_finite()
        || !translation.y.is_finite()
        || atoms.len() != receipt.atoms_in_canonical_order.len()
        || bonds.len() != receipt.bonds_in_canonical_order.len()
    {
        return Err(HaworthError::InvalidSpec(
            "durable Haworth rebind inputs do not match the checked receipt",
        ));
    }
    if atoms
        .iter()
        .any(|id| id.kind() != ferrum_core::RecordKind::Atom)
        || bonds
            .iter()
            .any(|id| id.kind() != ferrum_core::RecordKind::Bond)
        || atoms.iter().collect::<BTreeSet<_>>().len() != atoms.len()
        || bonds.iter().collect::<BTreeSet<_>>().len() != bonds.len()
    {
        return Err(HaworthError::InvalidSpec(
            "durable Haworth rebind identities must be unique typed atom and bond records",
        ));
    }
    let atom_map: BTreeMap<_, _> = receipt
        .atoms_in_canonical_order
        .iter()
        .zip(atoms)
        .map(|(source, durable)| (source.source_atom_identity().clone(), durable.clone()))
        .collect();
    let bond_map: BTreeMap<_, _> = receipt
        .bonds_in_canonical_order
        .iter()
        .zip(bonds)
        .map(|(source, durable)| (source.source_bond_identity().clone(), durable.clone()))
        .collect();
    if atom_map.len() != atoms.len() || bond_map.len() != bonds.len() {
        return Err(HaworthError::InvalidSpec(
            "durable Haworth receipt canonical identities must be unique",
        ));
    }
    let canonical_atoms = atoms
        .iter()
        .cloned()
        .enumerate()
        .map(|(index, atom)| {
            Ok(AuthoredDirectGlycosidicHaworthCanonicalAtomV1 {
                atom,
                authored_child_order: u32::try_from(index).map_err(|_| {
                    HaworthError::InvalidSpec("authored Haworth child order exceeds u32")
                })?,
            })
        })
        .collect::<Result<Vec<_>, HaworthError>>()?;
    let canonical_bonds = receipt
        .bonds_in_canonical_order
        .iter()
        .zip(bonds)
        .enumerate()
        .map(|(index, (fact, bond))| {
            let role = match fact.haworth_position() {
                Some(_) => AuthoredDirectGlycosidicHaworthBondRoleV1::Ring,
                None => AuthoredDirectGlycosidicHaworthBondRoleV1::Bridge,
            };
            let endpoints = fact.endpoints().each_ref().map(|source| {
                atom_map
                    .get(source)
                    .cloned()
                    .ok_or(HaworthError::InvalidSpec(
                        "durable Haworth endpoint correspondence is incomplete",
                    ))
            });
            let [start, end] = [endpoints[0].clone()?, endpoints[1].clone()?];
            let authored_child_order =
                u32::try_from(receipt.atoms_in_canonical_order.len() + index).map_err(|_| {
                    HaworthError::InvalidSpec("authored Haworth child order exceeds u32")
                })?;
            match role {
                AuthoredDirectGlycosidicHaworthBondRoleV1::Ring => {
                    let source = receipt
                        .source_spec
                        .ring_bonds()
                        .get(fact.source_bond_identity())
                        .ok_or(HaworthError::InvalidSpec(
                            "durable Haworth ring correspondence is incomplete",
                        ))?;
                    if source.endpoints() != fact.endpoints()
                        || source.style() != fact.token()
                        || Some(source.haworth_position()) != fact.haworth_position()
                    {
                        return Err(HaworthError::InvalidSpec(
                            "durable Haworth ring facts disagree with the checked receipt",
                        ));
                    }
                }
                AuthoredDirectGlycosidicHaworthBondRoleV1::Bridge => {
                    let source = receipt
                        .source_spec
                        .bridge_bonds()
                        .get(fact.source_bond_identity())
                        .ok_or(HaworthError::InvalidSpec(
                            "durable Haworth bridge correspondence is incomplete",
                        ))?;
                    if source.endpoints() != fact.endpoints()
                        || fact.token() != DirectGlycosidicHaworthBondStyleV1::N1
                    {
                        return Err(HaworthError::InvalidSpec(
                            "durable Haworth bridge facts disagree with the checked receipt",
                        ));
                    }
                }
            }
            Ok(AuthoredDirectGlycosidicHaworthCanonicalBondV1 {
                bond: bond.clone(),
                endpoints: [start, end],
                role,
                token: fact.token(),
                haworth_position: fact.haworth_position(),
                authored_child_order,
            })
        })
        .collect::<Result<Vec<_>, HaworthError>>()?;
    let mut coordinates = BTreeMap::new();
    for (source, point) in receipt.source_spec.coordinates() {
        let translated = HaworthPoint {
            x: point.x + translation.x,
            y: point.y + translation.y,
        };
        if !translated.x.is_finite() || !translated.y.is_finite() {
            return Err(HaworthError::InvalidSpec(
                "durable Haworth translation is not finite",
            ));
        }
        coordinates.insert(
            atom_map
                .get(source)
                .ok_or(HaworthError::InvalidSpec(
                    "durable Haworth atom correspondence is incomplete",
                ))?
                .clone(),
            translated,
        );
    }
    let bond_child_orders: BTreeMap<_, _> = receipt
        .bonds_in_canonical_order
        .iter()
        .enumerate()
        .map(|(index, fact)| {
            u32::try_from(receipt.atoms_in_canonical_order.len() + index)
                .map(|order| (fact.source_bond_identity().clone(), order))
                .map_err(|_| HaworthError::InvalidSpec("authored Haworth child order exceeds u32"))
        })
        .collect::<Result<_, _>>()?;
    let mut ring_bonds = BTreeMap::new();
    for (source, fact) in receipt.source_spec.ring_bonds() {
        let bond = bond_map
            .get(source)
            .ok_or(HaworthError::InvalidSpec(
                "durable Haworth bond correspondence is incomplete",
            ))?
            .clone();
        let endpoints = fact
            .endpoints()
            .each_ref()
            .map(|id| {
                atom_map
                    .get(id)
                    .ok_or(HaworthError::InvalidSpec(
                        "durable Haworth endpoint correspondence is incomplete",
                    ))
                    .cloned()
            })
            .into_iter()
            .collect::<Result<Vec<_>, _>>()?;
        let [start, end] = endpoints.try_into().map_err(|_| {
            HaworthError::InvalidSpec("durable Haworth endpoint correspondence is incomplete")
        })?;
        let order = *bond_child_orders
            .get(source)
            .ok_or(HaworthError::InvalidSpec(
                "durable Haworth bond correspondence is incomplete",
            ))?;
        ring_bonds.insert(
            bond.clone(),
            AuthoredDirectGlycosidicHaworthRingBondV1 {
                bond,
                endpoints: [start, end],
                style: fact.style(),
                haworth_position: fact.haworth_position(),
                authored_child_order: order,
            },
        );
    }
    let mut bridge_bonds = BTreeMap::new();
    for (source, fact) in receipt.source_spec.bridge_bonds() {
        let bond = bond_map
            .get(source)
            .ok_or(HaworthError::InvalidSpec(
                "durable Haworth bond correspondence is incomplete",
            ))?
            .clone();
        let endpoints = fact
            .endpoints()
            .each_ref()
            .map(|id| {
                atom_map
                    .get(id)
                    .ok_or(HaworthError::InvalidSpec(
                        "durable Haworth endpoint correspondence is incomplete",
                    ))
                    .cloned()
            })
            .into_iter()
            .collect::<Result<Vec<_>, _>>()?;
        let [start, end] = endpoints.try_into().map_err(|_| {
            HaworthError::InvalidSpec("durable Haworth endpoint correspondence is incomplete")
        })?;
        let order = *bond_child_orders
            .get(source)
            .ok_or(HaworthError::InvalidSpec(
                "durable Haworth bond correspondence is incomplete",
            ))?;
        bridge_bonds.insert(
            bond.clone(),
            AuthoredDirectGlycosidicHaworthBridgeBondV1 {
                bond,
                endpoints: [start, end],
                authored_child_order: order,
            },
        );
    }
    let mut authored_rings = Vec::with_capacity(2);
    for ring in receipt.source_spec.rings() {
        authored_rings.push(AuthoredDirectGlycosidicHaworthRingV1 {
            ring_form: ring.ring_form(),
            bonds_in_canonical_cycle_order: ring
                .bonds_in_canonical_cycle_order()
                .iter()
                .map(|id| {
                    bond_map.get(id).cloned().ok_or(HaworthError::InvalidSpec(
                        "durable Haworth cycle correspondence is incomplete",
                    ))
                })
                .collect::<Result<_, _>>()?,
        });
    }
    let rings = authored_rings
        .try_into()
        .map_err(|_| HaworthError::InvalidSpec("durable Haworth receipt must retain two rings"))?;
    let bounds = source::bounds(coordinates.values().copied())?;
    Ok(AuthoredDirectGlycosidicHaworthDepictionV1 {
        rings,
        coordinates,
        ring_bonds,
        bridge_bonds,
        canonical_atoms,
        canonical_bonds,
        bounds,
    })
}
