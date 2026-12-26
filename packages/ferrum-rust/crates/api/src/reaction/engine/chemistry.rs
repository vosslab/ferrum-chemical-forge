//! Valence and conservation checks for the supported electron-pair model.

use super::super::{FrameAtom, ReactionError};
use super::graph::Graph;

struct Valence {
    electrons: i64,
    orders: &'static [u32],
}

struct AtomState {
    valence_gap: u32,
    nonbonding_electrons: i64,
}

pub(super) fn validate_initial(graph: &Graph<'_>) -> Result<(), ReactionError> {
    for (atom, bond_order) in graph.frame.atoms.iter().zip(&graph.bond_orders) {
        validate_atom_marks(atom, atom_state(atom, *bond_order)?)?;
    }
    Ok(())
}

pub(super) fn validate_marks(
    atoms: &[FrameAtom],
    bond_orders: &[u32],
) -> Result<(), ReactionError> {
    for (atom, bond_order) in atoms.iter().zip(bond_orders) {
        if !atom.marks.is_empty() {
            validate_atom_marks(atom, atom_state(atom, *bond_order)?)?;
        }
    }
    Ok(())
}

fn validate_atom_marks(atom: &FrameAtom, state: Option<AtomState>) -> Result<(), ReactionError> {
    let available = state.map_or(0, |state| state.nonbonding_electrons / 2);
    if atom.marks.len() as i64 > available {
        return Err(ReactionError::Invalid(format!(
            "atom {} displays {} electron-pair marks but valence permits {available}. Name the spent mark in the donating arrow or remove the excess source mark",
            atom.id,
            atom.marks.len()
        )));
    }
    Ok(())
}

pub(super) fn validate_transition(
    before: &Graph<'_>,
    after: &Graph<'_>,
) -> Result<(), ReactionError> {
    let before_charge = total_charge(before);
    let after_charge = total_charge(after);
    if before_charge != after_charge {
        return Err(ReactionError::Invalid(format!(
            "total formal charge changes from {before_charge} to {after_charge}"
        )));
    }

    // The edit vocabulary preserves atom order, identity, element, isotope, and authored H.
    for (index, atom) in after.frame.atoms.iter().enumerate() {
        let old_atom = &before.frame.atoms[index];
        let old_bond_order = before.bond_orders[index];
        let new_bond_order = after.bond_orders[index];
        if old_atom.charge == atom.charge && old_bond_order == new_bond_order {
            continue;
        }
        let old_state = atom_state(old_atom, old_bond_order)?;
        let new_state = atom_state(atom, new_bond_order)?;
        match (old_state, new_state) {
            (Some(old), Some(new)) if old.valence_gap == new.valence_gap => {}
            (Some(old), Some(new)) => {
                let detail = if atom.explicit_hydrogens.is_none() {
                    "would change its implicit hydrogen count. Map the transferring H explicitly"
                } else {
                    "would change its valence with the authored hydrogen count"
                };
                return Err(ReactionError::Invalid(format!(
                    "atom {} {detail} (valence gap {} to {})",
                    atom.id, old.valence_gap, new.valence_gap
                )));
            }
            _ => {
                return Err(ReactionError::Invalid(format!(
                    "atom {} ({}) is outside the supported reactive valence model",
                    atom.id, atom.element
                )));
            }
        }
    }
    Ok(())
}

pub(in crate::reaction) fn nonbonding_electrons(
    atom: &FrameAtom,
    bond_order_sum: u32,
) -> Result<Option<i64>, ReactionError> {
    Ok(atom_state(atom, bond_order_sum)?.map(|state| state.nonbonding_electrons))
}

fn total_charge(graph: &Graph<'_>) -> i64 {
    graph
        .frame
        .atoms
        .iter()
        .map(|atom| i64::from(atom.charge))
        .sum()
}

fn atom_state(atom: &FrameAtom, bond_order: u32) -> Result<Option<AtomState>, ReactionError> {
    let hydrogens = atom.explicit_hydrogens.unwrap_or(0);
    if !(-8..=8).contains(&atom.charge) || hydrogens > 8 {
        return Err(ReactionError::Invalid(format!(
            "atom {} has an unsupported formal charge or hydrogen count",
            atom.id
        )));
    }

    let demand = bond_order + hydrogens;
    let Some(profile) = valence(&atom.element, atom.charge) else {
        if demand == 0 {
            // An isolated counterion can remain on the canvas throughout the timeline.
            return Ok(None);
        }
        return Err(ReactionError::Invalid(format!(
            "atom {} ({}, charge {}) has no supported covalent valence",
            atom.id, atom.element, atom.charge
        )));
    };
    let Some(order) = profile
        .orders
        .iter()
        .copied()
        .find(|order| *order >= demand)
    else {
        return Err(ReactionError::Invalid(format!(
            "atom {} ({}, charge {}) exceeds supported valence with order sum {demand}",
            atom.id, atom.element, atom.charge
        )));
    };
    if atom.element == "H" && (hydrogens != 0 || demand != order) {
        return Err(ReactionError::Invalid(format!(
            "hydrogen atom {} must be a bound H or an isolated ion",
            atom.id
        )));
    }

    let valence_gap = order - demand;
    let electron_demand = if atom.explicit_hydrogens.is_none() {
        order
    } else {
        demand
    };
    let nonbonding_electrons =
        profile.electrons - i64::from(atom.charge) - i64::from(electron_demand);
    Ok(Some(AtomState {
        valence_gap,
        nonbonding_electrons,
    }))
}

// Supported closed-shell valences, in order of the implicit H completion used in skeletal input.
fn valence(element: &str, charge: i32) -> Option<Valence> {
    let (electrons, orders): (i64, &[u32]) = match (element, charge) {
        ("H", -1 | 1) => (1, &[0]),
        ("H", 0) => (1, &[1]),
        ("B", -1) => (3, &[4]),
        ("B", 0) => (3, &[3]),
        ("B", 1) => (3, &[2]),
        ("C" | "Si", -1 | 1) => (4, &[3]),
        ("C" | "Si", 0) => (4, &[4]),
        ("N", -1) => (5, &[2]),
        ("N", 0) => (5, &[3]),
        ("N", 1) => (5, &[4]),
        ("O", -1) => (6, &[1]),
        ("O", 0) => (6, &[2]),
        ("O", 1) => (6, &[3]),
        ("P", -1) => (5, &[2, 4, 6]),
        ("P", 0) => (5, &[3, 5]),
        ("P", 1) => (5, &[4]),
        ("S", -1) => (6, &[1, 3, 5]),
        ("S", 0) => (6, &[2, 4, 6]),
        ("S", 1) => (6, &[3, 5]),
        ("F" | "Cl" | "Br" | "I", -1) => (7, &[0]),
        ("F" | "Cl" | "Br" | "I", 0) => (7, &[1]),
        _ => return None,
    };
    Some(Valence { electrons, orders })
}
