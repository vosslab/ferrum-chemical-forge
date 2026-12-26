//! Derived geometry checks and deterministic fragment fingerprints.

use std::collections::BTreeMap;

use ferrum_core::RecordId;

use crate::haworth::{BondDepiction, HaworthError, HaworthPoint};

use super::{HaworthLinkGeometry, HaworthLinkTopology, HaworthRingTopology};

pub(super) const CLEARANCE_FACTOR: f64 = 0.32;

pub(super) fn clearance_ok(points: &BTreeMap<RecordId, HaworthPoint>, scale: f64) -> bool {
    let clearance_sq = (scale * CLEARANCE_FACTOR).powi(2);
    let values: Vec<_> = points.values().copied().collect();
    values.iter().enumerate().all(|(index, point)| {
        values[index + 1..].iter().all(|other| {
            let dx = point.x - other.x;
            let dy = point.y - other.y;
            dx.mul_add(dx, dy * dy) >= clearance_sq
        })
    })
}

pub(super) fn fragment_bounds(
    points: &BTreeMap<RecordId, HaworthPoint>,
    links: &BTreeMap<RecordId, HaworthLinkGeometry>,
) -> Result<[HaworthPoint; 2], HaworthError> {
    let mut values: Vec<_> = points.values().copied().collect();
    values.extend(
        links
            .values()
            .flat_map(|link| [link.parent, link.child, link.label_anchor]),
    );
    let Some(first) = values.first().copied() else {
        return Err(HaworthError::Unplaceable("fragment has no points"));
    };
    if values.iter().any(|point| !finite(*point)) {
        return Err(HaworthError::Unplaceable(
            "fragment contains non-finite points",
        ));
    }
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (first.x, first.y, first.x, first.y);
    for point in values {
        min_x = min_x.min(point.x);
        min_y = min_y.min(point.y);
        max_x = max_x.max(point.x);
        max_y = max_y.max(point.y);
    }
    Ok([
        HaworthPoint { x: min_x, y: min_y },
        HaworthPoint { x: max_x, y: max_y },
    ])
}

pub(super) fn finite(point: HaworthPoint) -> bool {
    point.x.is_finite() && point.y.is_finite()
}

pub(super) struct FingerprintFacts<'a> {
    pub(super) points: &'a BTreeMap<RecordId, HaworthPoint>,
    pub(super) bonds: &'a BTreeMap<RecordId, BondDepiction>,
    pub(super) bond_geometry: &'a BTreeMap<RecordId, [HaworthPoint; 2]>,
    pub(super) ring_cycles: &'a [Vec<RecordId>],
    pub(super) ring_topology: &'a [HaworthRingTopology],
    pub(super) ring_edges: &'a BTreeMap<RecordId, [RecordId; 2]>,
    pub(super) links: &'a BTreeMap<RecordId, HaworthLinkGeometry>,
    pub(super) link_topology: &'a BTreeMap<RecordId, HaworthLinkTopology>,
    pub(super) label_anchors: &'a BTreeMap<RecordId, HaworthPoint>,
    pub(super) source_orders: &'a BTreeMap<RecordId, u32>,
}

pub(super) fn fingerprint(facts: FingerprintFacts<'_>) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for value in format!(
        "{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}",
        facts.points,
        facts.bonds,
        facts.bond_geometry,
        facts.ring_cycles,
        facts.ring_topology,
        facts.ring_edges,
        facts.links,
        facts.link_topology,
        facts.label_anchors,
        facts.source_orders
    )
    .bytes()
    {
        hash ^= u64::from(value);
        hash = hash.wrapping_mul(0x100_0000_01b3);
    }
    hash
}
