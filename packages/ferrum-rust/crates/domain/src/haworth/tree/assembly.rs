//! Deterministic traversal helpers and fragment construction.

use std::collections::{BTreeMap, BTreeSet};

use ferrum_core::RecordId;

use crate::haworth::{
    HaworthDepiction, HaworthError, HaworthPoint, HaworthRingNode, HaworthTreeRequest,
};

use super::{
    GlycosidicLink, HaworthFragment, HaworthLinkGeometry, HaworthLinkTopology, HaworthRingTopology,
    integrity,
};

pub(super) fn point_for(
    depiction: &HaworthDepiction,
    atom: &RecordId,
) -> Result<HaworthPoint, HaworthError> {
    depiction
        .coordinates()
        .get(atom)
        .copied()
        .ok_or(HaworthError::StaleTopology(
            "attachment coordinate is absent",
        ))
}

pub(super) fn assemble_fragment(
    request: &HaworthTreeRequest,
    rings: &BTreeMap<u32, &HaworthRingNode>,
    placements: &BTreeMap<u32, (f64, f64)>,
) -> Result<HaworthFragment, HaworthError> {
    let mut coordinates = BTreeMap::new();
    let mut ring_bonds = BTreeMap::new();
    let mut bond_geometry = BTreeMap::new();
    let mut ring_cycles = Vec::new();
    let mut ring_topology = Vec::new();
    let mut ring_edges = BTreeMap::new();
    for (id, ring) in rings {
        let depiction =
            crate::haworth::placement::placed_depiction(ring, request.scale, placements[id])?;
        for (atom, point) in depiction.coordinates() {
            if coordinates.insert(atom.clone(), *point).is_some() {
                return Err(HaworthError::UnsupportedTopology(
                    "rings cannot share atom identities",
                ));
            }
        }
        for (index, bond) in ring.topology.bond_ids().iter().enumerate() {
            let start = depiction.coordinates()[&ring.topology.vertices()[index].atom];
            let end = depiction.coordinates()
                [&ring.topology.vertices()[(index + 1) % ring.topology.vertices().len()].atom];
            ring_bonds.insert(bond.clone(), depiction.bonds()[bond]);
            bond_geometry.insert(bond.clone(), [start, end]);
            ring_edges.insert(
                bond.clone(),
                [
                    ring.topology.vertices()[index].atom.clone(),
                    ring.topology.vertices()[(index + 1) % ring.topology.vertices().len()]
                        .atom
                        .clone(),
                ],
            );
        }
        ring_cycles.push(ring.topology.bond_ids().to_vec());
        ring_topology.push(HaworthRingTopology {
            node_id: *id,
            ring_form: ring.topology.ring_form(),
            oxygen_atom: ring.topology.vertices()[0].atom.clone(),
            anomeric_atom: ring.topology.vertices()[ring.topology.vertices().len() - 1]
                .atom
                .clone(),
            atoms: ring
                .topology
                .vertices()
                .iter()
                .map(|vertex| vertex.atom.clone())
                .collect(),
            bonds: ring.topology.bond_ids().to_vec(),
        });
    }
    if !integrity::clearance_ok(&coordinates, request.scale) {
        return Err(HaworthError::Unplaceable(
            "nonbonded ring atoms violate the tree clearance",
        ));
    }
    let mut links = BTreeMap::new();
    let mut link_topology = BTreeMap::new();
    let mut label_anchors = BTreeMap::new();
    let selected_bonds: BTreeSet<_> = ring_bonds
        .keys()
        .chain(request.links.iter().map(|link| &link.bond))
        .cloned()
        .collect();
    let source_orders = request
        .molecule
        .bonds()
        .iter()
        .enumerate()
        .filter_map(|(index, bond)| {
            selected_bonds
                .contains(bond.identity())
                .then_some((bond.identity().clone(), index as u32))
        })
        .collect::<BTreeMap<_, _>>();
    if source_orders.len() != selected_bonds.len() {
        return Err(HaworthError::StaleTopology(
            "selected bond is absent from molecule snapshot",
        ));
    }
    for link in &request.links {
        insert_link_facts(
            link,
            &coordinates,
            &mut links,
            &mut link_topology,
            &mut label_anchors,
        )?;
    }
    let bounds = integrity::fragment_bounds(&coordinates, &links)?;
    if !crate::haworth::wire_validation::validate_fragment_topology(
        crate::haworth::wire_validation::WireTopologyFacts {
            coordinates: &coordinates,
            bonds: &ring_bonds,
            geometry: &bond_geometry,
            cycles: &ring_cycles,
            edges: &ring_edges,
            rings: &ring_topology,
            links: &links,
            link_topology: &link_topology,
        },
    ) {
        return Err(HaworthError::InvalidSpec(
            "assembled Haworth face or geometry semantics are invalid",
        ));
    }
    Ok(HaworthFragment {
        graph_fingerprint: integrity::fingerprint(integrity::FingerprintFacts {
            points: &coordinates,
            bonds: &ring_bonds,
            bond_geometry: &bond_geometry,
            ring_cycles: &ring_cycles,
            ring_topology: &ring_topology,
            ring_edges: &ring_edges,
            links: &links,
            link_topology: &link_topology,
            label_anchors: &label_anchors,
            source_orders: &source_orders,
        }),
        coordinates,
        ring_bonds,
        ring_cycles,
        ring_topology,
        ring_edges,
        bond_geometry,
        links,
        link_topology,
        label_anchors,
        source_orders,
        bounds,
    })
}

fn insert_link_facts(
    link: &GlycosidicLink,
    coordinates: &BTreeMap<RecordId, HaworthPoint>,
    links: &mut BTreeMap<RecordId, HaworthLinkGeometry>,
    link_topology: &mut BTreeMap<RecordId, HaworthLinkTopology>,
    label_anchors: &mut BTreeMap<RecordId, HaworthPoint>,
) -> Result<(), HaworthError> {
    let parent = coordinates[&link.parent.atom];
    let child = coordinates[&link.child.atom];
    let anchor = HaworthPoint {
        x: (parent.x + child.x) / 2.0,
        y: (parent.y + child.y) / 2.0,
    };
    if !integrity::finite(parent) || !integrity::finite(child) || !integrity::finite(anchor) {
        return Err(HaworthError::Unplaceable(
            "tree link geometry is not finite",
        ));
    }
    links.insert(
        link.bond.clone(),
        HaworthLinkGeometry {
            parent,
            child,
            label_anchor: anchor,
        },
    );
    link_topology.insert(
        link.bond.clone(),
        HaworthLinkTopology {
            parent_ring: link.parent.node_id,
            child_ring: link.child.node_id,
            parent_atom: link.parent.atom.clone(),
            child_atom: link.child.atom.clone(),
        },
    );
    label_anchors.insert(link.bond.clone(), anchor);
    Ok(())
}
