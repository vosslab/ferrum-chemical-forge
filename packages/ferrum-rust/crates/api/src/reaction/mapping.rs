//! Persistent atom correspondence between independently authored keyframes.

use std::collections::{BTreeMap, BTreeSet};

use super::{AtomId, ReactionError, ReactionFrame};

/// Put a target keyframe into the preceding keyframe's stable identity and
/// atom order.
///
/// `atom_map` maps a preceding atom ID to its target atom ID. An empty map
/// selects identity matching. The complete one-to-one mapping is intentionally
/// checked here, before chemistry and trajectory code see the target frame.
pub(super) fn normalize_target(
    before: &ReactionFrame,
    mut target: ReactionFrame,
    atom_map: &BTreeMap<AtomId, AtomId>,
) -> Result<ReactionFrame, ReactionError> {
    let target_indices = target
        .atoms
        .iter()
        .enumerate()
        .map(|(index, atom)| (atom.id.clone(), index))
        .collect::<BTreeMap<_, _>>();
    if target_indices.len() != target.atoms.len() {
        return Err(ReactionError::Invalid(
            "target structure contains duplicate atom identifiers".to_owned(),
        ));
    }

    let before_ids = before
        .atoms
        .iter()
        .map(|atom| atom.id.clone())
        .collect::<BTreeSet<_>>();
    if before_ids.len() != before.atoms.len() {
        return Err(ReactionError::Invalid(
            "starting structure contains duplicate atom identifiers".to_owned(),
        ));
    }

    let resolved = resolve_mapping(&before_ids, &target_indices, atom_map)?;
    let target_to_stable = resolved
        .iter()
        .map(|(stable, target)| (target.clone(), stable.clone()))
        .collect::<BTreeMap<_, _>>();

    for descriptor in &mut target.stereo {
        descriptor.remap(&target_to_stable);
    }
    for bond in &mut target.bonds {
        bond.bond.a = target_to_stable.get(&bond.bond.a).cloned().ok_or_else(|| {
            ReactionError::Invalid(format!(
                "target bond refers to unmapped atom {}",
                bond.bond.a
            ))
        })?;
        bond.bond.b = target_to_stable.get(&bond.bond.b).cloned().ok_or_else(|| {
            ReactionError::Invalid(format!(
                "target bond refers to unmapped atom {}",
                bond.bond.b
            ))
        })?;
    }

    let original_atoms = target.atoms;
    let mut by_stable = BTreeMap::new();
    for (target_id, index) in &target_indices {
        let stable = target_to_stable
            .get(target_id)
            .expect("target mapping is complete");
        let mut atom = original_atoms[*index].clone();
        atom.id.clone_from(stable);
        by_stable.insert(stable.clone(), atom);
    }

    let mut atoms = Vec::with_capacity(before.atoms.len());
    for before_atom in &before.atoms {
        let target_atom = by_stable
            .remove(&before_atom.id)
            .expect("mapping covers each stable atom");
        validate_atom_identity(before_atom, &target_atom)?;
        atoms.push(target_atom);
    }
    target.atoms = atoms;
    Ok(target)
}

/// Equivalent Kekule drawings can alternate the other way around a ring.
/// Keep the previous drawing only if it satisfies every target aromatic
/// atom's bond-order sum. Real additions and valence changes remain edits.
pub(super) fn align_aromatic_orders(
    before: &super::engine::Graph<'_>,
    target: &mut ReactionFrame,
    aromatic: &[usize],
) {
    let mut changes = Vec::new();
    let mut balance = BTreeMap::new();
    for &index in aromatic {
        let bond = &target.bonds[index];
        let Some(old @ (1 | 2)) = before.existing_bond_order(&bond.bond) else {
            continue;
        };
        if old != bond.order {
            for atom in [&bond.bond.a, &bond.bond.b] {
                *balance.entry(atom).or_insert(0) += i32::from(old) - i32::from(bond.order);
            }
            changes.push((index, old));
        }
    }
    if balance.values().all(|&sum| sum == 0) {
        for (index, order) in changes {
            target.bonds[index].order = order;
        }
    }
}

fn resolve_mapping(
    before_ids: &BTreeSet<AtomId>,
    target_indices: &BTreeMap<AtomId, usize>,
    atom_map: &BTreeMap<AtomId, AtomId>,
) -> Result<BTreeMap<AtomId, AtomId>, ReactionError> {
    let resolved = if atom_map.is_empty() {
        before_ids
            .iter()
            .map(|id| (id.clone(), id.clone()))
            .collect()
    } else {
        atom_map.clone()
    };
    let mapped_before = resolved.keys().cloned().collect::<BTreeSet<_>>();
    if mapped_before != *before_ids {
        return Err(ReactionError::Invalid(
            "atom mapping must cover every atom in the starting structure exactly once".to_owned(),
        ));
    }
    let mapped_target = resolved.values().cloned().collect::<BTreeSet<_>>();
    if mapped_target.len() != resolved.len() {
        return Err(ReactionError::Invalid(
            "atom mapping assigns more than one starting atom to a target atom".to_owned(),
        ));
    }
    let target_ids = target_indices.keys().cloned().collect::<BTreeSet<_>>();
    if mapped_target != target_ids {
        return Err(ReactionError::Invalid(
            "atom mapping must cover every atom in the target structure exactly once".to_owned(),
        ));
    }
    Ok(resolved)
}

fn validate_atom_identity(
    before: &super::FrameAtom,
    target: &super::FrameAtom,
) -> Result<(), ReactionError> {
    if before.element != target.element
        || before.isotope != target.isotope
        || before.explicit_hydrogens != target.explicit_hydrogens
    {
        return Err(ReactionError::Invalid(format!(
            "mapped atom {} changes element, isotope, or authored hydrogen count",
            before.id
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reaction::{BondRef, FrameAtom, FrameBond, FrameBounds, Point, ReactionCanvas};

    fn frame(ids: &[&str]) -> ReactionFrame {
        ReactionFrame {
            at_ms: 0,
            label_size: ferrum_geometry::drawing_standard::LABEL_SIZE_PT,
            canvas: ReactionCanvas::default(),
            atoms: ids
                .iter()
                .enumerate()
                .map(|(index, id)| FrameAtom {
                    id: AtomId((*id).to_owned()),
                    element: "C".to_owned(),
                    explicit_hydrogens: None,
                    charge: 0,
                    isotope: None,
                    position: Point {
                        x: index as f64,
                        y: 0.0,
                    },
                    marks: Vec::new(),
                    hydrogen_side: None,
                    entity_attachment: None,
                })
                .collect(),
            bonds: Vec::new(),
            stereo: Vec::new(),
            transitions: Vec::new(),
            entities: Vec::new(),
            molecule_names: Vec::new(),
            accents: Vec::new(),
            highlights: Vec::new(),
            arrows: Vec::new(),
            bounds: FrameBounds {
                min: Point { x: 0.0, y: 0.0 },
                max: Point { x: 1.0, y: 1.0 },
            },
        }
    }

    #[test]
    fn explicit_map_rewrites_target_bond_and_atom_order() {
        let before = frame(&["left/a", "right/b"]);
        let mut target = frame(&["product/b2", "product/a2"]);
        target.bonds.push(FrameBond {
            haworth: None,
            bond: BondRef {
                a: AtomId("product/b2".to_owned()),
                b: AtomId("product/a2".to_owned()),
            },
            order: 1,
        });
        let map = BTreeMap::from([
            (AtomId("left/a".to_owned()), AtomId("product/a2".to_owned())),
            (
                AtomId("right/b".to_owned()),
                AtomId("product/b2".to_owned()),
            ),
        ]);
        let mapped = normalize_target(&before, target, &map).expect("complete map");
        assert_eq!(mapped.atoms[0].id.as_str(), "left/a");
        assert_eq!(mapped.atoms[1].id.as_str(), "right/b");
        assert_eq!(mapped.bonds[0].bond.a.as_str(), "right/b");
        assert_eq!(mapped.bonds[0].bond.b.as_str(), "left/a");
    }

    #[test]
    fn incomplete_map_is_rejected() {
        let before = frame(&["a", "b"]);
        let target = frame(&["c", "d"]);
        let map = BTreeMap::from([(AtomId("a".to_owned()), AtomId("c".to_owned()))]);
        let error = normalize_target(&before, target, &map).expect_err("partial map accepted");
        assert!(error.to_string().contains("cover every atom"));
    }
}
