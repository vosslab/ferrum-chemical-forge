//! Recognize the marked ring and apply Ferrum's oxygen-first template.

use ferrum_domain::haworth::{
    HAWORTH_ARM, HAWORTH_BOND, RingForm, WedgeEdgeRole, ring_edge_role, ring_template,
};

use super::{HaworthEdge, Point, PoseGraph, ReactionError};

pub(super) fn place_rings(
    graph: &PoseGraph<'_>,
    points: &mut [Point],
    bond_length: f64,
) -> Result<Vec<bool>, ReactionError> {
    let mut placed = vec![false; points.len()];
    for (start, atom) in graph.frame.atoms.iter().enumerate() {
        if placed[start] || atom.element != "O" || graph.marked[start].is_empty() {
            continue;
        }
        let invalid = || {
            ReactionError::Invalid(format!(
                "{} requires a five- or six-membered marked Haworth cycle with a single oxygen and a tapered foreground",
                atom.id
            ))
        };
        let mut ring = vec![start];
        let mut next = graph.marked[start][0].0;
        while next != start {
            if ring.contains(&next) || ring.len() == 6 || graph.frame.atoms[next].element != "C" {
                return Err(invalid());
            }
            let previous = *ring.last().expect("ring starts at oxygen");
            ring.push(next);
            let [(a, _), (b, _)] = graph.marked[next][..] else {
                return Err(invalid());
            };
            next = if a == previous { b } else { a };
        }
        let form = match ring.len() {
            5 => RingForm::Furanose,
            6 => RingForm::Pyranose,
            _ => return Err(invalid()),
        };
        if graph.marked[start].len() != 2 {
            return Err(invalid());
        }
        if !foreground_matches(graph, &ring) {
            ring[1..].reverse();
            if !foreground_matches(graph, &ring) {
                return Err(invalid());
            }
        }
        // Front corners establish left/right and their height relative to the oxygen
        // establishes up/down, including a reflected or half-turned authored ring.
        let front_a = points[ring[2]];
        let front_b = points[ring[3]];
        let horizontal = front_a.x - front_b.x;
        let vertical = (front_a.y + front_b.y) * 0.5 - points[start].y;
        if horizontal == 0.0 || vertical == 0.0 {
            return Err(ReactionError::Invalid(format!(
                "cannot infer the Haworth foreground orientation at {}",
                atom.id
            )));
        }
        let template = ring_template(form);
        let count = ring.len() as f64;
        let scale = bond_length * (HAWORTH_BOND / HAWORTH_ARM);
        let x_scale = horizontal.signum() * scale;
        let y_scale = vertical.signum() * scale;
        let x_offset = ring
            .iter()
            .zip(template)
            .map(|(&i, p)| points[i].x - x_scale * p[0])
            .sum::<f64>()
            / count;
        let y_offset = ring
            .iter()
            .zip(template)
            .map(|(&i, p)| points[i].y - y_scale * p[1])
            .sum::<f64>()
            / count;
        for (&i, &[x, y]) in ring.iter().zip(template) {
            let center = &graph.frame.atoms[i];
            let mut faces = [false; 2];
            for &child in graph.neighbors[i]
                .iter()
                .filter(|child| !ring.contains(child))
            {
                let dy = graph.frame.atoms[child].position.y - center.position.y;
                let face = usize::from(dy > 0.0);
                if dy == 0.0 || faces[face] {
                    return Err(ReactionError::Invalid(format!(
                        "Haworth substituents at {} need distinct up/down faces",
                        center.id
                    )));
                }
                faces[face] = true;
            }
            points[i] = Point {
                x: x_offset + x_scale * x,
                y: y_offset + y_scale * y,
            };
            placed[i] = true;
        }
    }
    if let Some(index) = (0..points.len()).find(|&i| !placed[i] && !graph.marked[i].is_empty()) {
        return Err(ReactionError::Invalid(format!(
            "{} has a marked edge outside an oxygen-containing Haworth ring",
            graph.frame.atoms[index].id
        )));
    }
    Ok(placed)
}

fn foreground_matches(graph: &PoseGraph<'_>, ring: &[usize]) -> bool {
    ring.iter().enumerate().all(|(index, &a)| {
        let b = ring[(index + 1) % ring.len()];
        let expected = match ring_edge_role(index) {
            None => HaworthEdge::Back,
            Some(WedgeEdgeRole::Center) => HaworthEdge::FrontStroke,
            Some(WedgeEdgeRole::LeftShoulder | WedgeEdgeRole::RightShoulder) => {
                HaworthEdge::FrontWedge
            }
        };
        graph.marked[a].contains(&(b, expected))
    })
}
