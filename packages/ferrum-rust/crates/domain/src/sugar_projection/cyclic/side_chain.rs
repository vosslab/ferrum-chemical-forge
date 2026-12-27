//! Place configured CHOH units between a ring and its terminal methylol.

use super::{
    BOND, HAWORTH_ARM, METHYLOL_OXYGEN_OFFSET, RingPose, add, is_terminal_methylol_oxygen,
    signed_substituent_sign, subtract,
};
use crate::sugar_projection::{SideChainWedge, clockwise, element, neighbors};
use ferrum_chemistry::MolGraph;

struct Branch {
    previous: usize,
    center: usize,
    oxygen: usize,
    next: usize,
}

/// Trace the whole chain first so that bridges stay with linked-ring placement.
fn chain(
    graph: &MolGraph,
    mut previous: usize,
    mut center: usize,
) -> Result<Option<(Vec<Branch>, usize)>, String> {
    let mut branches = Vec::new();
    while element(graph, center)? == 6 {
        let mut children = neighbors(graph, center)?;
        children.retain(|&child| child != previous);
        if let [end] = children.as_slice()
            && !branches.is_empty()
            && is_terminal_methylol_oxygen(graph, *end, center)?
        {
            return Ok(Some((branches, *end)));
        }
        let &[first, second] = children.as_slice() else {
            break;
        };
        let (oxygen, next) = match (element(graph, first)?, element(graph, second)?) {
            (8, 6) => (first, second),
            (6, 8) => (second, first),
            _ => break,
        };
        if neighbors(graph, oxygen)?.len() != 1
            || branches
                .iter()
                .any(|branch: &Branch| branch.center == center)
        {
            break;
        }
        branches.push(Branch {
            previous,
            center,
            oxygen,
            next,
        });
        previous = center;
        center = next;
    }
    Ok(None)
}

/// Relative to the vertical arm, in units of the standard ring bond. Keep
/// the terminal methylol pointing into free space and stagger successive OH
/// groups. Compute the stereo direction only after placing the branch.
fn branch_vectors(inward: bool, lower: bool, index: usize, length: usize) -> ([f64; 2], [f64; 2]) {
    if inward {
        // Fan under the back edge, leaving the OH to the left of the junction.
        ([-0.36, 0.49], [0.61, 0.42])
    } else if lower && index == 0 {
        // Follow the left shoulder outside its downward hydroxyl corridor.
        ([-0.72, -0.10], [-0.19, 0.71])
    } else if length == 1 {
        ([0.60, 0.44], [-0.60, 0.44])
    } else if index.is_multiple_of(2) {
        ([-0.66, 0.32], [0.56, 0.60])
    } else if lower {
        ([-0.66, 0.23], [0.52, 0.61])
    } else {
        ([0.68, -0.13], [-0.33, 0.65])
    }
}

pub(super) fn place(
    graph: &MolGraph,
    cycles: &[Vec<usize>],
    poses: &[RingPose],
    points: &mut [Option<[f64; 2]>],
) -> Result<Vec<SideChainWedge>, String> {
    let mut wedges = Vec::new();
    for (cycle, pose) in cycles.iter().zip(poses) {
        let last = cycle.len() - 1;
        let closure = cycle[last];
        for first in neighbors(graph, closure)? {
            if points[first].is_some() {
                continue;
            }
            let Some((branches, end)) = chain(graph, closure, first)? else {
                continue;
            };
            let sign = signed_substituent_sign(
                graph,
                first,
                (closure, cycle[last - 1], cycle[0], pose.half_turn),
            )?;
            let forward = if pose.half_turn { -1.0 } else { 1.0 };
            let lower = sign == forward;
            let inward = cycle.len() == 6 && lower;
            if branches.len() > 2 || (inward && branches.len() > 1) {
                return Err(
                    "Haworth side chain extends beyond the supported heptose layout".into(),
                );
            }
            // A branch under the back edge needs room for an entire Y above
            // the opposing OH row. Preserve the silhouette and stroke widths.
            if inward {
                for &atom in cycle {
                    let point = points[atom].ok_or("missing ring point")?;
                    let local = subtract(point, pose.translation);
                    points[atom] = Some(add(pose.translation, local.map(|v| v * 1.5)));
                }
            }
            let arm = if inward {
                HAWORTH_ARM * 0.75
            } else if lower {
                1.25 * HAWORTH_ARM
            } else {
                HAWORTH_ARM
            };
            let mut previous = points[closure].ok_or("missing closure point")?;
            let mut center = add(previous, [0.0, sign * arm]);
            points[first] = Some(center);
            for (index, branch) in branches.iter().enumerate() {
                let (oh, continuation) = branch_vectors(inward, lower, index, branches.len());
                let locate = |[x, y]: [f64; 2]| add(center, [forward * BOND * x, sign * BOND * y]);
                let oxygen = locate(oh);
                let next = locate(continuation);
                points[branch.oxygen] = Some(oxygen);
                points[branch.next] = Some(next);
                let [ax, ay] = subtract(oxygen, previous);
                let [bx, by] = subtract(next, previous);
                // In y-down coordinates a positive determinant is clockwise.
                // Bringing OH toward the reader puts the implicit H behind.
                let clockwise_on_page = ax * by > ay * bx;
                let stereo = clockwise(
                    graph,
                    branch.center,
                    [
                        Some(branch.previous),
                        Some(branch.oxygen),
                        Some(branch.next),
                        None,
                    ],
                )?;
                wedges.push(SideChainWedge {
                    center: branch.center,
                    oxygen: branch.oxygen,
                    toward: stereo == clockwise_on_page,
                });
                previous = center;
                center = next;
            }
            points[end] = Some(add(
                center,
                [
                    METHYLOL_OXYGEN_OFFSET.copysign(center[0] - previous[0]),
                    0.0,
                ],
            ));
        }
    }
    Ok(wedges)
}
