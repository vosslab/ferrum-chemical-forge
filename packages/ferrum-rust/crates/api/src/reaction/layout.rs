//! Standard drawing geometry for an authored reaction pose.

use std::collections::{BTreeMap, VecDeque};

use ferrum_geometry::drawing_standard::COVALENT_H_BOND_FRACTION;

use super::{
    FrameStereo, HaworthEdge, Point, ReactionCanvas, ReactionError, ReactionFrame, input, motion,
};

mod haworth;
#[cfg(test)]
mod tests;
mod validation;

/// Place marked Haworth rings and scale their arms, pendant branches, and free acyclic components.
///
/// The returned positions use qualified `molecule/atom` IDs. Each marked ring keeps its center
/// and turns its foreground edge to the bottom. Attached branches turn with the ring,
/// preserving their relative faces and the directions of stereochemical ligands.
/// Ordinary cyclic cores and the chains connecting them retain their geometry.
/// A free acyclic component keeps its centroid.
/// Changed coordinates use five decimal places in points. A coordinate within two rounding
/// increments of the proposed value keeps its authored precision.
///
/// # Errors
///
/// Returns an error for invalid reaction CDML, an ambiguous ring or bond direction, a marked
/// ring joined to another cyclic core, an arm that would turn at an external stereocenter,
/// an invalid bond length, a new atom coincidence, a change to authored stereo marks,
/// or a resulting pose outside the supplied canvas.
pub fn standardize_reaction_pose(
    cdml: &str,
    canvas: &ReactionCanvas,
    bond_length: f64,
) -> Result<BTreeMap<String, [f64; 2]>, ReactionError> {
    if !bond_length.is_finite() || bond_length <= 0.0 {
        return Err(ReactionError::Invalid(
            "ordinary bond length must be positive and finite".into(),
        ));
    }
    let mut stereo = Vec::new();
    let frame = input::frame_with_source_stereo(cdml, canvas, |molecule| stereo.push(molecule))?;
    let graph = PoseGraph::new(&frame);
    let mut positions: Vec<_> = frame.atoms.iter().map(|atom| atom.position).collect();
    let ring_turns = haworth::place_rings(&graph, &mut positions, bond_length)?;
    graph.place_branches(&ring_turns, &mut positions, bond_length)?;
    validation::finalize(&frame, &mut positions, &stereo)?;
    Ok(frame
        .atoms
        .iter()
        .zip(positions)
        .map(|(atom, point)| (atom.id.0.clone(), [point.x, point.y]))
        .collect())
}

struct PoseGraph<'a> {
    frame: &'a ReactionFrame,
    neighbors: Vec<Vec<usize>>,
    marked: Vec<Vec<(usize, HaworthEdge)>>,
}

impl<'a> PoseGraph<'a> {
    fn new(frame: &'a ReactionFrame) -> Self {
        let indices: BTreeMap<_, _> = frame
            .atoms
            .iter()
            .enumerate()
            .map(|(index, atom)| (&atom.id, index))
            .collect();
        let mut neighbors = vec![Vec::new(); indices.len()];
        let mut marked = vec![Vec::new(); indices.len()];
        for bond in &frame.bonds {
            let a = indices[&bond.bond.a];
            let b = indices[&bond.bond.b];
            neighbors[a].push(b);
            neighbors[b].push(a);
            if let Some(role) = bond.haworth {
                marked[a].push((b, role));
                marked[b].push((a, role));
            }
        }
        Self {
            frame,
            neighbors,
            marked,
        }
    }

    fn place_branches(
        &self,
        ring_turns: &[Option<f64>],
        points: &mut [Point],
        bond_length: f64,
    ) -> Result<(), ReactionError> {
        // Peeling leaves gives a parent for every branch and preserves fused cyclic cores.
        let mut degree: Vec<_> = self.neighbors.iter().map(Vec::len).collect();
        let mut leaves: VecDeque<_> = (0..degree.len()).filter(|&i| degree[i] == 1).collect();
        let mut peeled = Vec::new();
        while let Some(child) = leaves.pop_front() {
            if degree[child] == 0 {
                continue;
            }
            let parent = *self.neighbors[child]
                .iter()
                .find(|&&i| degree[i] > 0)
                .expect("leaf has one remaining neighbor");
            peeled.push((parent, child));
            degree[child] = 0;
            degree[parent] -= 1;
            if degree[parent] == 1 {
                leaves.push_back(parent);
            }
        }
        if let Some(i) = degree
            .iter()
            .enumerate()
            .find_map(|(i, &n)| (ring_turns[i].is_some() && n > 2).then_some(i))
        {
            return Err(ReactionError::Invalid(format!(
                "cannot move Haworth ring {} independently of its linked cyclic core",
                self.frame.atoms[i].id
            )));
        }

        let mut roots: Vec<_> = (0..points.len()).collect();
        for &(parent, child) in peeled.iter().rev() {
            roots[child] = roots[parent];
            let a = &self.frame.atoms[parent];
            let b = &self.frame.atoms[child];
            let mut dx = b.position.x - a.position.x;
            let dy = b.position.y - a.position.y;
            if ring_turns[parent].is_some() {
                if dx != 0.0
                    && self.frame.stereo.iter().any(|fact| match fact {
                        FrameStereo::Tetrahedral { center, .. } => *center == b.id,
                        FrameStereo::DoubleBond { bond, .. } => bond.a == b.id || bond.b == b.id,
                    })
                {
                    return Err(ReactionError::Invalid(format!(
                        "cannot straighten a Haworth arm independently of stereochemical center {}",
                        b.id
                    )));
                }
                dx = 0.0;
            }
            let norm = dx.hypot(dy);
            if norm == 0.0 {
                return Err(ReactionError::Invalid(format!(
                    "cannot infer bond direction from {} to {}",
                    a.id, b.id
                )));
            }
            let length = if a.element == "H" || b.element == "H" {
                bond_length * COVALENT_H_BOND_FRACTION
            } else {
                bond_length
            };
            let turn = ring_turns[roots[child]].unwrap_or(1.0);
            points[child] = Point {
                x: points[parent].x + dx / norm * length * turn,
                y: points[parent].y + dy / norm * length * turn,
            };
        }

        // The translation minimizing total squared displacement is the difference of centroids.
        let mut offsets = vec![(0.0, 0.0, 0_usize); points.len()];
        for ((&root, point), atom) in roots.iter().zip(points.iter()).zip(&self.frame.atoms) {
            if degree[root] == 0 {
                let (dx, dy, count) = &mut offsets[root];
                *dx += atom.position.x - point.x;
                *dy += atom.position.y - point.y;
                *count += 1;
            }
        }
        for (root, point) in roots.into_iter().zip(points) {
            let (dx, dy, count) = offsets[root];
            if count > 0 {
                point.x += dx / count as f64;
                point.y += dy / count as f64;
            }
        }
        Ok(())
    }
}
