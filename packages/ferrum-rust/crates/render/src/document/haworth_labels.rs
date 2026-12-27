//! Per-ring presentation preferences for Haworth substituents.

use super::condensed_hydroxymethyl::{CondensedHydroxymethylV1, atom_endpoints};
use crate::glyph_metrics::HydrogenLabelSide;
use ferrum_document_projection::{DocumentObjectIdV1 as Id, MoleculeProjectionV1};
use std::collections::HashMap;

const CROWDED_LABEL_SCALE: f64 = 0.90;
const INWARD_TWO_CARBON_LABEL_SCALE: f64 = 0.75;

#[derive(Default)]
pub(super) struct HaworthLabels {
    pub(super) scales: HashMap<Id, f64>,
    pub(super) preferred: HashMap<Id, HydrogenLabelSide>,
}

/// Walk only the marked polygon. Bridges cannot merge adjacent rings.
fn ring_from<'a>(start: &'a Id, edges: &HashMap<&'a Id, Vec<&'a Id>>) -> Option<Vec<&'a Id>> {
    let mut ring = vec![start];
    let mut previous = start;
    let mut vertex = start;
    loop {
        let &[a, b] = edges.get(vertex)?.as_slice() else {
            return None;
        };
        let next = if a == previous { b } else { a };
        if next == start {
            return (5..=6).contains(&ring.len()).then_some(ring);
        }
        if ring.len() == 6 || ring.contains(&next) {
            return None;
        }
        ring.push(next);
        previous = vertex;
        vertex = next;
    }
}

fn inside([x, y]: [f64; 2], polygon: &[[f64; 2]]) -> bool {
    let mut odd = false;
    for (&[ax, ay], &[bx, by]) in polygon.iter().zip(polygon.iter().cycle().skip(1)) {
        if (ay > y) != (by > y) && x < ax + (bx - ax) * (y - ay) / (by - ay) {
            odd = !odd;
        }
    }
    odd
}

pub(super) fn haworth_labels(
    molecule: &MoleculeProjectionV1,
    condensed: &[CondensedHydroxymethylV1],
) -> HaworthLabels {
    let mut labels = HaworthLabels::default();
    if !molecule
        .bonds()
        .iter()
        .any(|bond| bond.haworth_position().is_some())
    {
        return labels;
    }
    let mut edges = HashMap::<_, Vec<_>>::new();
    let mut neighbors = HashMap::<_, Vec<_>>::new();
    for bond in molecule.bonds() {
        let Ok((a, b)) = atom_endpoints(bond) else {
            continue;
        };
        for (start, end) in [(a, b), (b, a)] {
            neighbors.entry(start).or_default().push(end);
            if bond.haworth_position().is_some() {
                edges.entry(start).or_default().push(end);
            }
        }
    }
    let atoms: HashMap<_, _> = molecule
        .atoms()
        .iter()
        .map(|a| (a.document_object_id(), a))
        .collect();
    let pairs: HashMap<_, _> = condensed.iter().map(|p| (p.carbon(), p.oxygen())).collect();
    for oxygen in molecule.atoms().iter().filter(|a| a.element() == Some("O")) {
        let Some(ring) = ring_from(oxygen.document_object_id(), &edges) else {
            continue;
        };
        if !ring[1..]
            .iter()
            .all(|id| atoms.get(id).is_some_and(|a| a.element() == Some("C")))
        {
            continue;
        }
        let polygon: Vec<_> = ring
            .iter()
            .map(|id| {
                let point = atoms[id].position();
                [point.x(), point.y()]
            })
            .collect();
        let mid_x = polygon.iter().map(|p| p[0]).sum::<f64>() / polygon.len() as f64;
        let mut groups = Vec::new();
        let mut roots = Vec::new();
        let mut two_carbon_arm = false;
        // An inward CHOH-CH2OH arm has a bare junction at the ring.
        // Its visible OH and CH2OH groups are one bond farther out.
        for &id in ring[1..].iter().flat_map(|root| &neighbors[root]) {
            if ring.contains(&id) {
                continue;
            }
            let Some(atom) = atoms.get(id) else { continue };
            let position = atom.position();
            if atom.element() == Some("C")
                && !pairs.contains_key(id)
                && inside([position.x(), position.y()], &polygon)
                && neighbors[id]
                    .iter()
                    .any(|carbon| pairs.contains_key(carbon))
            {
                two_carbon_arm = true;
                roots.extend(
                    neighbors[id]
                        .iter()
                        .copied()
                        .filter(|id| !ring.contains(id)),
                );
            } else {
                roots.push(id);
            }
        }
        for id in roots {
            let Some(atom) = atoms.get(id) else { continue };
            if atom.label_font().is_some() {
                continue;
            }
            let point = atom.position();
            let inner = inside([point.x(), point.y()], &polygon);
            if let Some(&end) = pairs.get(id) {
                if inner && atoms[end].label_font().is_none() {
                    groups.push(vec![id.clone(), end.clone()]);
                }
            } else if atom.element() == Some("O")
                && atom.explicit_hydrogens() == Some(1)
                && neighbors[id].len() == 1
            {
                // Exterior H points away from the ring. Interior H points
                // away from the shoulders. The joint placement can override it.
                let preferred = if (point.x() < mid_x) != inner {
                    HydrogenLabelSide::Left
                } else {
                    HydrogenLabelSide::Right
                };
                labels.preferred.insert(id.clone(), preferred);
                if inner {
                    groups.push(vec![id.clone()]);
                }
            }
        }
        if two_carbon_arm || groups.len() >= 2 {
            let scale = if two_carbon_arm {
                INWARD_TWO_CARBON_LABEL_SCALE
            } else {
                CROWDED_LABEL_SCALE
            };
            labels
                .scales
                .extend(groups.into_iter().flatten().map(|id| (id, scale)));
        }
    }
    labels
}
