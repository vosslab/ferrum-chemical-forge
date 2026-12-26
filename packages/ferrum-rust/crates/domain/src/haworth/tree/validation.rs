//! Tree admission, indexing, and immutable selected-graph proof.

use std::collections::{BTreeMap, BTreeSet};

use ferrum_core::{BondOrder, RecordId, RecordKind, VertexRef};

use crate::haworth::HaworthError;

use super::{GlycosidicLink, HaworthRingNode, HaworthTreeRequest};

pub(super) fn index_rings(
    rings: &[HaworthRingNode],
) -> Result<BTreeMap<u32, &HaworthRingNode>, HaworthError> {
    let mut result = BTreeMap::new();
    for ring in rings {
        if result.insert(ring.node_id, ring).is_some() {
            return Err(HaworthError::InvalidSpec(
                "tree ring node ids must be unique",
            ));
        }
    }
    Ok(result)
}

pub(super) fn validate_tree<'a>(
    request: &'a HaworthTreeRequest,
    rings: &BTreeMap<u32, &'a HaworthRingNode>,
) -> Result<BTreeMap<u32, Vec<&'a GlycosidicLink>>, HaworthError> {
    if request.links.len() + 1 != rings.len() {
        return Err(HaworthError::UnsupportedTopology(
            "tree must have exactly one fewer link than rings",
        ));
    }
    let mut children = BTreeMap::<u32, Vec<&GlycosidicLink>>::new();
    let mut incoming = BTreeSet::new();
    let mut used_attachment = BTreeSet::new();
    let mut bonds = BTreeSet::new();
    let ring_bonds: BTreeSet<_> = rings
        .values()
        .flat_map(|ring| ring.topology.bond_ids().iter().cloned())
        .collect();
    for link in &request.links {
        if link.bond.kind() != RecordKind::Bond
            || ring_bonds.contains(&link.bond)
            || !bonds.insert(link.bond.clone())
        {
            return Err(HaworthError::InvalidSpec(
                "tree links require unique non-ring bond identities",
            ));
        }
        if link.parent.node_id == link.child.node_id {
            return Err(HaworthError::UnsupportedTopology(
                "tree links cannot join a ring to itself",
            ));
        }
        for attachment in [&link.parent, &link.child] {
            let Some(ring) = rings.get(&attachment.node_id) else {
                return Err(HaworthError::StaleTopology(
                    "link names an absent ring node",
                ));
            };
            if attachment.atom.kind() != RecordKind::Atom
                || !ring
                    .topology
                    .vertices()
                    .iter()
                    .any(|vertex| vertex.atom == attachment.atom)
            {
                return Err(HaworthError::StaleTopology(
                    "link attachment is not a selected ring atom",
                ));
            }
            if !used_attachment.insert((attachment.node_id, attachment.atom.clone())) {
                return Err(HaworthError::UnsupportedTopology(
                    "attachment vertices cannot be reused",
                ));
            }
        }
        if !incoming.insert(link.child.node_id) {
            return Err(HaworthError::UnsupportedTopology(
                "each child ring requires one parent",
            ));
        }
        children.entry(link.parent.node_id).or_default().push(link);
    }
    validate_selected_graph(request, rings, &bonds)?;
    if incoming.contains(&request.root) || incoming.len() + 1 != rings.len() {
        return Err(HaworthError::UnsupportedTopology(
            "tree must have one explicit root and one parent per child",
        ));
    }
    for links in children.values_mut() {
        links.sort_by_key(|link| (link.child.node_id, link.bond.clone()));
    }
    Ok(children)
}

/// Prove that declarations describe all and only inter-ring snapshot bonds.
pub(super) fn validate_selected_graph(
    request: &HaworthTreeRequest,
    rings: &BTreeMap<u32, &HaworthRingNode>,
    declared_links: &BTreeSet<RecordId>,
) -> Result<(), HaworthError> {
    let by_identity: BTreeMap<_, _> = request
        .molecule
        .bonds()
        .iter()
        .map(|bond| (bond.identity().clone(), bond))
        .collect();
    let mut atom_nodes = BTreeMap::new();
    let mut declared_ring_bonds = BTreeSet::new();
    for (node, ring) in rings {
        for vertex in ring.topology.vertices() {
            if atom_nodes.insert(vertex.atom.clone(), *node).is_some() {
                return Err(HaworthError::UnsupportedTopology(
                    "rings cannot share atom identities",
                ));
            }
        }
        for (index, bond_id) in ring.topology.bond_ids().iter().enumerate() {
            let Some(bond) = by_identity.get(bond_id) else {
                return Err(HaworthError::StaleTopology(
                    "selected ring bond is absent from molecule snapshot",
                ));
            };
            let start = &ring.topology.vertices()[index].atom;
            let end = &ring.topology.vertices()[(index + 1) % ring.topology.vertices().len()].atom;
            if !matches!(
                (bond.start(), bond.end()),
                (VertexRef::Atom(actual_start), VertexRef::Atom(actual_end))
                    if (actual_start == start && actual_end == end)
                        || (actual_start == end && actual_end == start)
            ) || bond.order() != Some(BondOrder::Single)
                || bond.aromatic() != Some(false)
                || !declared_ring_bonds.insert(bond_id.clone())
            {
                return Err(HaworthError::StaleTopology(
                    "selected ring edge does not match molecule snapshot",
                ));
            }
        }
    }
    let mut actual_links = BTreeSet::new();
    for bond in request.molecule.bonds() {
        let (VertexRef::Atom(start), VertexRef::Atom(end)) = (bond.start(), bond.end()) else {
            continue;
        };
        let (Some(start_node), Some(end_node)) = (atom_nodes.get(start), atom_nodes.get(end))
        else {
            continue;
        };
        if start_node == end_node {
            if !declared_ring_bonds.contains(bond.identity()) {
                return Err(HaworthError::StaleTopology(
                    "molecule has an undeclared selected-ring bond",
                ));
            }
            continue;
        }
        if bond.order() != Some(BondOrder::Single) || bond.aromatic() != Some(false) {
            return Err(HaworthError::UnsupportedTopology(
                "inter-ring links must be explicit non-aromatic single bonds",
            ));
        }
        actual_links.insert(bond.identity().clone());
        let declared = request
            .links
            .iter()
            .find(|link| link.bond == *bond.identity())
            .ok_or(HaworthError::StaleTopology(
                "molecule has an undeclared inter-ring bond",
            ))?;
        let endpoints_match = matches!(
            (bond.start(), bond.end()),
            (VertexRef::Atom(a), VertexRef::Atom(b))
                if (a == &declared.parent.atom && b == &declared.child.atom)
                    || (a == &declared.child.atom && b == &declared.parent.atom)
        );
        if !endpoints_match {
            return Err(HaworthError::StaleTopology(
                "declared link endpoints do not match graph bond",
            ));
        }
    }
    if &actual_links != declared_links {
        return Err(HaworthError::StaleTopology(
            "declared links do not match complete selected graph topology",
        ));
    }
    Ok(())
}
