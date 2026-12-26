//! Undirected selectors and simultaneous edits over one endpoint graph.

use std::collections::{BTreeMap, BTreeSet};

use super::super::{AtomId, BondRef, Edit, FrameBond, ReactionError, ReactionFrame};

pub(super) type BondKey<'a> = (&'a AtomId, &'a AtomId);

pub(super) fn bond_key(bond: &BondRef) -> BondKey<'_> {
    if bond.a <= bond.b {
        (&bond.a, &bond.b)
    } else {
        (&bond.b, &bond.a)
    }
}

pub(in crate::reaction) struct Graph<'a> {
    pub(in crate::reaction) frame: &'a ReactionFrame,
    pub(in crate::reaction) bond_orders: Vec<u32>,
    atoms: BTreeMap<&'a AtomId, usize>,
    bonds: BTreeMap<BondKey<'a>, usize>,
}

impl<'a> Graph<'a> {
    pub(in crate::reaction) fn new(frame: &'a ReactionFrame) -> Result<Self, ReactionError> {
        let mut graph = Self {
            frame,
            bond_orders: vec![0; frame.atoms.len()],
            atoms: BTreeMap::new(),
            bonds: BTreeMap::new(),
        };
        for (index, atom) in frame.atoms.iter().enumerate() {
            if graph.atoms.insert(&atom.id, index).is_some() {
                return Err(ReactionError::Invalid(format!(
                    "duplicate atom identifier {}",
                    atom.id
                )));
            }
        }
        for (index, bond) in frame.bonds.iter().enumerate() {
            let (a, b) = graph.bond_atom_indices(&bond.bond)?;
            validate_order(&bond.bond, bond.order)?;
            if graph.bonds.insert(bond_key(&bond.bond), index).is_some() {
                return Err(ReactionError::Invalid(format!(
                    "duplicate bond {}-{}",
                    bond.bond.a, bond.bond.b
                )));
            }
            graph.bond_orders[a] += u32::from(bond.order);
            graph.bond_orders[b] += u32::from(bond.order);
        }
        Ok(graph)
    }

    pub(in crate::reaction) fn atom_index(&self, atom: &AtomId) -> Result<usize, ReactionError> {
        self.atoms
            .get(atom)
            .copied()
            .ok_or_else(|| ReactionError::Invalid(format!("unknown atom {atom}")))
    }

    pub(super) fn bond_index(&self, bond: &BondRef) -> Result<usize, ReactionError> {
        self.bonds
            .get(&bond_key(bond))
            .copied()
            .ok_or_else(|| ReactionError::Invalid(format!("bond {}-{} is absent", bond.a, bond.b)))
    }

    pub(in crate::reaction) fn existing_bond_order(&self, bond: &BondRef) -> Option<u8> {
        self.bonds
            .get(&bond_key(bond))
            .map(|index| self.frame.bonds[*index].order)
    }

    fn bond_atom_indices(&self, bond: &BondRef) -> Result<(usize, usize), ReactionError> {
        if bond.a == bond.b {
            return Err(ReactionError::Invalid(format!(
                "atom {} cannot bond to itself",
                bond.a
            )));
        }
        Ok((self.atom_index(&bond.a)?, self.atom_index(&bond.b)?))
    }

    pub(super) fn apply_edits(
        &self,
        candidate: &mut ReactionFrame,
        edits: &[Edit],
    ) -> Result<(), ReactionError> {
        let mut edited_bonds = BTreeSet::new();
        let mut edited_charges = BTreeSet::new();
        let mut broken_bonds = BTreeSet::new();
        let mut formed_bonds = Vec::new();

        for edit in edits {
            let bond = match edit {
                Edit::BreakBond { bond }
                | Edit::FormBond { bond, .. }
                | Edit::SetBondOrder { bond, .. } => bond,
                Edit::SetCharge { atom, charge } => {
                    let index = self.atom_index(atom)?;
                    if !edited_charges.insert(index) {
                        return Err(ReactionError::Invalid(format!(
                            "multiple charge edits for atom {atom}"
                        )));
                    }
                    candidate.atoms[index].charge = *charge;
                    continue;
                }
            };
            self.bond_atom_indices(bond)?;
            let key = bond_key(bond);
            if !edited_bonds.insert(key) {
                return Err(ReactionError::Invalid(format!(
                    "multiple edits for bond {}-{}",
                    bond.a, bond.b
                )));
            }

            match edit {
                Edit::BreakBond { .. } => {
                    broken_bonds.insert(self.bond_index(bond)?);
                }
                Edit::FormBond { order, .. } => {
                    validate_order(bond, *order)?;
                    if self.bonds.contains_key(&key) {
                        return Err(ReactionError::Invalid(format!(
                            "bond {}-{} already exists",
                            bond.a, bond.b
                        )));
                    }
                    formed_bonds.push(FrameBond {
                        bond: bond.clone(),
                        order: *order,
                    });
                }
                Edit::SetBondOrder { order, .. } => {
                    validate_order(bond, *order)?;
                    candidate.bonds[self.bond_index(bond)?].order = *order;
                }
                Edit::SetCharge { .. } => unreachable!("charge edits handled before bond edits"),
            }
        }

        let mut index = 0;
        candidate.bonds.retain(|_| {
            let keep = !broken_bonds.contains(&index);
            index += 1;
            keep
        });
        candidate.bonds.extend(formed_bonds);
        Ok(())
    }
}

fn validate_order(bond: &BondRef, order: u8) -> Result<(), ReactionError> {
    if (1..=3).contains(&order) {
        return Ok(());
    }
    Err(ReactionError::Invalid(format!(
        "bond {}-{} has unsupported order {order}. Choose 1, 2, or 3",
        bond.a, bond.b
    )))
}
