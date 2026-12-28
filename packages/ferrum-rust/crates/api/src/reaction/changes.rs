//! Net chemical changes between two endpoints, independent of their positions.

use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::Serialize;

use super::{AtomId, BondRef, ReactionFrame};

/// The change in order or presence of one bond at a step boundary.
#[derive(Clone, Debug, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionBondChange {
    /// Canonical undirected pair in atom identity order.
    pub bond: BondRef,
    /// Previous bond order, or null when the step forms the bond.
    pub before: Option<u8>,
    /// Published bond order, or null when the step breaks the bond.
    pub after: Option<u8>,
}

/// The change in formal charge of one atom at a step boundary.
#[derive(Clone, Debug, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionChargeChange {
    /// Persistent identity of the atom.
    pub atom: AtomId,
    /// Formal charge entering the step.
    pub before: i32,
    /// Formal charge after the step commits.
    pub after: i32,
}

/// Bond and charge differences in stable atom order, shared by all frames of a step.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct StepChanges {
    pub(super) bonds: Vec<ReactionBondChange>,
    pub(super) charges: Vec<ReactionChargeChange>,
}

impl StepChanges {
    pub(super) fn between(before: &ReactionFrame, after: &ReactionFrame) -> Self {
        Self {
            bonds: bond_changes(before, after),
            charges: charge_changes(before, after),
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.bonds.is_empty() && self.charges.is_empty()
    }

    pub(super) fn affected_atoms(&self) -> BTreeSet<&AtomId> {
        self.bonds
            .iter()
            .flat_map(|change| [&change.bond.a, &change.bond.b])
            .chain(self.charges.iter().map(|change| &change.atom))
            .collect()
    }
}

pub(super) fn bond_changes(
    previous: &ReactionFrame,
    state: &ReactionFrame,
) -> Vec<ReactionBondChange> {
    let mut orders = BTreeMap::<_, (Option<u8>, Option<u8>)>::new();
    for bond in &previous.bonds {
        orders.entry(bond.bond.key()).or_default().0 = Some(bond.order);
    }
    for bond in &state.bonds {
        orders.entry(bond.bond.key()).or_default().1 = Some(bond.order);
    }
    orders
        .into_iter()
        .filter(|(_, (before, after))| before != after)
        .map(|((a, b), (before, after))| ReactionBondChange {
            bond: BondRef {
                a: a.clone(),
                b: b.clone(),
            },
            before,
            after,
        })
        .collect()
}

fn charge_changes(previous: &ReactionFrame, state: &ReactionFrame) -> Vec<ReactionChargeChange> {
    let old: BTreeMap<_, _> = previous
        .atoms
        .iter()
        .map(|atom| (&atom.id, atom.charge))
        .collect();
    let mut changes: Vec<_> = state
        .atoms
        .iter()
        .filter_map(|atom| {
            let before = *old.get(&atom.id)?;
            (before != atom.charge).then(|| ReactionChargeChange {
                atom: atom.id.clone(),
                before,
                after: atom.charge,
            })
        })
        .collect();
    changes.sort_unstable_by(|left, right| left.atom.cmp(&right.atom));
    changes
}
