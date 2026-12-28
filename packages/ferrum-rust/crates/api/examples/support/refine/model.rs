//! Native endpoints and geometry for the offline layout search.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;

use ferrum_api::reaction::{
    AnimationStyle, AtomId, FrameLigand, FrameStereo, Motion, MotionAtoms, Point, PreparedReaction,
    ReactionFrame, ReactionStep, StructureSource,
};

type Position = [f64; 2];
type Edge = [usize; 2];
type Indices<'a> = BTreeMap<&'a str, usize>;

/// Poses and absolute Bézier control points in units of two label heights.
#[derive(Clone, Debug, PartialEq)]
pub struct Pose {
    /// Coordinates in the input CDML drawing.
    pub initial: Vec<Position>,
    /// Coordinates at the start of the refined step.
    pub before: Vec<Position>,
    /// Coordinates at the end of the refined step.
    pub end: Vec<Position>,
    /// Absolute travel controls for each atom.
    pub controls: Vec<Position>,
}

/// Geometry and constrained parameters for the final energetic cleavage.
pub struct Layout {
    pub hero: Edge,
    pub radii: Vec<f64>,
    pub hidden: Vec<bool>,
    pub viewport: Position,
    pub(crate) earlier: Vec<EarlierEndpoint>,
    pub before_edges: BTreeSet<Edge>,
    pub end_edges: BTreeSet<Edge>,
    pub step: usize,
    pub scale: f64,
    pub initial_groups: Vec<Vec<usize>>,
    pub end_groups: Vec<Vec<usize>>,
    pub anchors: Vec<usize>,
    original: Pose,
    rigid: Vec<Vec<usize>>,
    hinges: Vec<(usize, Vec<usize>)>,
    travel: Vec<Travel>,
    landing_order: Vec<usize>,
}

#[derive(PartialEq)]
pub(crate) struct EarlierEndpoint {
    pub(crate) positions: Vec<Position>,
    pub(crate) edges: BTreeSet<Edge>,
}

struct Travel {
    hydrogen: bool,
    atoms: Vec<usize>,
    anchor: usize,
    delta: Position,
    control_offset: Position,
    landing: Option<Landing>,
}

struct Landing {
    receiver: usize,
    vector: Position,
}

struct TravelOrder {
    owner: Vec<Option<usize>>,
    landings: Vec<usize>,
}

impl Layout {
    /// Read admitted states and constrain authored motion to length-preserving changes.
    ///
    /// # Errors
    ///
    /// The search requires a CDML initial drawing and a final energetic step with
    /// a heavy-atom break, authored translations or single-atom moves, and
    /// compatible hinges and landings.
    pub fn new(prepared: &PreparedReaction, swings: &[String]) -> Result<Self, Box<dyn Error>> {
        let document = prepared.input();
        if !matches!(document.initial, StructureSource::Cdml { .. }) {
            return Err("layout refinement requires a CDML initial drawing".into());
        }
        let step = document.steps.iter().rposition(|step| {
            step.to.is_some()
                || !step.motions.is_empty()
                || !step.paths.is_empty()
                || !step.edits.is_empty()
        });
        let Some(step) = step else {
            return Err(UNSUPPORTED_STEP.into());
        };
        let selected = &document.steps[step];
        if selected.animation.style != AnimationStyle::Energetic
            || selected.motions.is_empty()
            || selected.to.is_some()
            || !selected.paths.is_empty()
        {
            return Err(UNSUPPORTED_STEP.into());
        }

        let frames = prepared.endpoints();
        let first = &frames[0];
        let count = first.atoms.len();
        let indices: Indices<'_> = first
            .atoms
            .iter()
            .enumerate()
            .map(|(index, atom)| (atom.id.as_str(), index))
            .collect();
        let initial_edges = edges(first, &indices);
        let before_edges = edges(&frames[step], &indices);
        let end_edges = edges(&frames[step + 1], &indices);
        let shared: BTreeSet<_> = before_edges.intersection(&end_edges).copied().collect();
        let joins: Vec<_> = end_edges.difference(&before_edges).copied().collect();
        let hero = before_edges
            .difference(&end_edges)
            .copied()
            .filter(|edge| edge.iter().all(|&i| first.atoms[i].element != "H"))
            .min_by_key(|&[a, b]| {
                let a = &first.atoms[a].id;
                let b = &first.atoms[b].id;
                (a.min(b), a.max(b))
            })
            .ok_or(UNSUPPORTED_STEP)?;
        let scale = 2.0 * prepared.label_size();
        let positions = |frame: &ReactionFrame| {
            let mut result = vec![[0.0; 2]; count];
            for atom in &frame.atoms {
                result[indices[atom.id.as_str()]] = normalize(atom.position, scale);
            }
            result
        };
        let before = positions(&frames[step]);
        let end = positions(&frames[step + 1]);
        let controls = midpoints(&before, &end);
        let mut original = Pose {
            initial: positions(first),
            before,
            end,
            controls,
        };
        let travel = resolve_travel(selected, first, &indices, &original, scale, &shared, &joins)?;
        let TravelOrder { owner, landings } = travel_order(&travel, count)?;
        for path in &travel {
            for &atom in &path.atoms {
                original.controls[atom] = add(original.controls[atom], path.control_offset);
            }
        }
        let initial_graph = adjacency(count, &initial_edges);
        let initial_groups = components(&initial_graph);
        let end_groups = components(&adjacency(count, &end_edges));
        let substrate = initial_groups
            .iter()
            .max_by_key(|group| {
                let stationary = group
                    .iter()
                    .filter(|&&index| owner[index].is_none())
                    .count();
                (stationary, std::cmp::Reverse(group[0]))
            })
            .expect("admitted reactions have atoms");

        let protected = protected_atoms(frames, &indices);
        let fixed = earlier_motion_atoms(&document.steps[..step], &indices);
        let mut fixed_edges: BTreeSet<_> = frames[..=step]
            .iter()
            .flat_map(|frame| edges(frame, &indices))
            .collect();
        // A new bond between stationary atoms has no adjustable landing.
        fixed_edges.extend(
            joins
                .iter()
                .copied()
                .filter(|&[a, b]| owner[a].is_none() && owner[b].is_none()),
        );
        let can_transform = |group: &[usize], pivot: Option<usize>| {
            group
                .iter()
                .all(|atom| !protected.contains(atom) && !fixed.contains(atom))
                && pivot.is_none_or(|atom| !fixed.contains(&atom))
                && fixed_edges.iter().all(|&[a, b]| {
                    group.binary_search(&a).is_ok() == group.binary_search(&b).is_ok()
                        || pivot == Some(a)
                        || pivot == Some(b)
                })
        };
        let rigid = initial_groups
            .iter()
            .filter(|group| group.len() > 1 && *group != substrate && can_transform(group, None))
            .cloned()
            .collect();
        let singles: BTreeSet<_> = first
            .bonds
            .iter()
            .filter(|bond| bond.order == 1)
            .map(|bond| edge(&indices, &bond.bond.a, &bond.bond.b))
            .collect();
        let mut hinges = Vec::new();
        let mut swung = BTreeSet::new();
        for swing in swings {
            let (pivot, branch) = swing
                .split_once(':')
                .and_then(|(a, b)| Some((*indices.get(a)?, *indices.get(b)?)))
                .ok_or_else(|| {
                    format!("swing {swing:?} requires two known PIVOT:BRANCH atom IDs")
                })?;
            let bond = ordered(pivot, branch);
            let group = component(branch, &initial_graph, Some(bond));
            if !swung.insert(bond)
                || !singles.contains(&bond)
                || group.binary_search(&pivot).is_ok()
                || !can_transform(&group, Some(pivot))
            {
                return Err(format!(
                    "swing {swing:?} must use a distinct acyclic single bond and preserve earlier poses and protected geometry"
                )
                .into());
            }
            hinges.push((pivot, group));
        }

        let mut earlier = Vec::new();
        for frame in &frames[..step] {
            let endpoint = EarlierEndpoint {
                positions: positions(frame),
                edges: edges(frame, &indices),
            };
            if (endpoint.positions != original.before || endpoint.edges != before_edges)
                && !earlier.contains(&endpoint)
            {
                earlier.push(endpoint);
            }
        }
        let (radii, hidden) = footprints(first, &indices);
        let anchors = travel.iter().map(|path| path.anchor).collect();
        Ok(Self {
            hero,
            radii,
            hidden,
            viewport: [
                f64::from(document.canvas.width) / scale,
                f64::from(document.canvas.height) / scale,
            ],
            earlier,
            before_edges,
            end_edges,
            step,
            scale,
            initial_groups,
            end_groups,
            anchors,
            original,
            rigid,
            hinges,
            travel,
            landing_order: landings,
        })
    }

    /// Search bounds in parameter order for rigid placements, hinges, and travel.
    pub fn bounds(&self) -> Vec<(f64, f64)> {
        let mut bounds = Vec::new();
        for _ in &self.rigid {
            bounds.extend([(-2.7, 2.7), (-2.35, 2.35), (-0.32, 0.32)]);
        }
        bounds.extend(std::iter::repeat_n((-0.85, 0.85), self.hinges.len()));
        for path in &self.travel {
            if path.hydrogen {
                // A lone H can land on either side of its partner or cross the drawing.
                if path.landing.is_some() {
                    bounds.push((-std::f64::consts::PI, std::f64::consts::PI));
                } else {
                    let end = self.original.end[path.anchor];
                    bounds.extend([0, 1].map(|i| (-end[i], self.viewport[i] - end[i])));
                }
            } else if path.landing.is_some() {
                bounds.push((-1.05, 1.05));
            } else if path.atoms.len() == 1 {
                bounds.extend([(-1.45, 1.45), (-1.45, 1.45)]);
            } else {
                bounds.extend([(-0.25, 1.8), (-0.63, 0.63)]);
            }
            let bend = if path.hydrogen {
                self.viewport[0].min(self.viewport[1])
            } else {
                2.05
            };
            bounds.push((-bend, bend));
        }
        bounds
    }

    /// Generate a pose from parameters in the order returned by `bounds`.
    ///
    /// # Panics
    ///
    /// The search must supply one parameter for each bound.
    pub fn pose(&self, parameters: &[f64]) -> Pose {
        if parameters.iter().all(|&parameter| parameter == 0.0) {
            return self.original();
        }
        let mut values = parameters.iter().copied();
        let mut next = || {
            values
                .next()
                .expect("the search supplies one value per bound")
        };
        let mut initial = self.original.initial.clone();
        for group in &self.rigid {
            let shift = [next(), next()];
            let center = multiply(
                group
                    .iter()
                    .fold([0.0; 2], |sum, &atom| add(sum, initial[atom])),
                1.0 / group.len() as f64,
            );
            turn(&mut initial, group, center, next(), shift);
        }
        for (pivot, group) in &self.hinges {
            let center = initial[*pivot];
            turn(&mut initial, group, center, next(), [0.0; 2]);
        }
        let before: Vec<_> = self
            .positions_after_initial_edit(&initial, &self.original.before)
            .collect();
        let mut end = before.clone();
        let mut curves = Vec::with_capacity(self.travel.len());
        for path in &self.travel {
            let angle = if path.landing.is_none() {
                let mut adjustment = [next(), next()];
                if path.atoms.len() > 1 {
                    let axis = unit(path.delta).unwrap_or([1.0, 0.0]);
                    adjustment = add(
                        multiply(axis, adjustment[0]),
                        multiply(normal(axis), adjustment[1]),
                    );
                }
                translate(&mut end, &path.atoms, add(path.delta, adjustment));
                0.0
            } else {
                next()
            };
            curves.push((angle, next()));
        }
        for &index in &self.landing_order {
            let path = &self.travel[index];
            let landing = path
                .landing
                .as_ref()
                .expect("landing order only contains attachments");
            let goal = add(
                end[landing.receiver],
                rotate(landing.vector, curves[index].0.sin_cos()),
            );
            let shift = subtract(goal, end[path.anchor]);
            translate(&mut end, &path.atoms, shift);
        }
        let mut controls = midpoints(&before, &end);
        for (path, (_, bend)) in self.travel.iter().zip(curves) {
            let delta = subtract(end[path.anchor], before[path.anchor]);
            let transverse = unit(delta).map_or([0.0; 2], normal);
            let offset = add(path.control_offset, multiply(transverse, bend));
            translate(&mut controls, &path.atoms, offset);
        }
        Pose {
            initial,
            before,
            end,
            controls,
        }
    }

    /// Return the original admitted endpoints and authored control points.
    pub fn original(&self) -> Pose {
        self.original.clone()
    }

    pub(crate) fn positions_after_initial_edit<'a>(
        &'a self,
        initial: &'a [Position],
        endpoint: &'a [Position],
    ) -> impl Iterator<Item = Position> + 'a {
        // Only atoms untouched by earlier motions can shift in the initial drawing.
        initial
            .iter()
            .zip(&self.original.initial)
            .zip(endpoint)
            .map(|((&new, &old), &position)| add(position, subtract(new, old)))
    }
}

const UNSUPPORTED_STEP: &str =
    "expected the final changing step to be an energetic heavy-atom cleavage with authored motions";

fn resolve_travel(
    step: &ReactionStep,
    first: &ReactionFrame,
    indices: &Indices<'_>,
    original: &Pose,
    scale: f64,
    shared: &BTreeSet<Edge>,
    joins: &[Edge],
) -> Result<Vec<Travel>, Box<dyn Error>> {
    let single_moves: BTreeSet<_> = step
        .motions
        .iter()
        .filter_map(|motion| match motion {
            Motion::MoveAtom { atom, .. } => Some(indices[atom.as_str()]),
            Motion::TranslateGroup { .. } | Motion::RotateGroup { .. } => None,
        })
        .collect();
    let mut travel = Vec::new();
    for motion in &step.motions {
        let (control, relative) = match motion {
            Motion::MoveAtom { control, .. } => (*control, false),
            Motion::TranslateGroup { control, .. } => (*control, true),
            Motion::RotateGroup { .. } => {
                return Err(
                    "the refined step supports translations and individual atom moves".into(),
                );
            }
        };
        let mut atoms: Vec<_> = motion_atoms(motion)
            .iter()
            .map(|atom| indices[atom.as_str()])
            .collect();
        let mut anchor = atoms[0];
        atoms.sort_unstable();
        let contains = |atom| atoms.binary_search(&atom).is_ok();
        if shared.iter().any(|&[a, b]| contains(a) != contains(b)) {
            return Err(
                "an adjustable motion must carry each conserved bonded fragment intact".into(),
            );
        }
        let mut attachments = joins.iter().filter_map(|&[a, b]| {
            let (moving, receiver) = match (contains(a), contains(b)) {
                (true, false) => (a, b),
                (false, true) => (b, a),
                _ => return None,
            };
            // An individual transfer lands on the translated group after it has moved.
            (!relative || !single_moves.contains(&receiver)).then_some((moving, receiver))
        });
        let landing = attachments.next().map(|(moving, receiver)| {
            anchor = moving;
            Landing {
                receiver,
                vector: subtract(original.end[moving], original.end[receiver]),
            }
        });
        if attachments.next().is_some() {
            return Err("a moving fragment can land at only one newly formed bond".into());
        }
        let from = original.before[anchor];
        let to = original.end[anchor];
        let delta = subtract(to, from);
        let control_offset = control.map_or([0.0; 2], |control| {
            let point = normalize(control, scale);
            let absolute = if relative { add(from, point) } else { point };
            subtract(absolute, multiply(add(from, to), 0.5))
        });
        travel.push(Travel {
            hydrogen: atoms.len() == 1 && first.atoms[anchor].element == "H",
            atoms,
            anchor,
            delta,
            control_offset,
            landing,
        });
    }
    Ok(travel)
}

fn travel_order(travel: &[Travel], count: usize) -> Result<TravelOrder, Box<dyn Error>> {
    let mut owner = vec![None; count];
    let mut pending = BTreeSet::new();
    for (index, path) in travel.iter().enumerate() {
        for &atom in &path.atoms {
            owner[atom] = Some(index);
        }
        if path.landing.is_some() {
            pending.insert(index);
        }
    }
    let mut order = Vec::with_capacity(pending.len());
    while !pending.is_empty() {
        let Some(ready) = pending.iter().copied().find(|&index| {
            let landing = travel[index]
                .landing
                .as_ref()
                .expect("pending paths have landings");
            owner[landing.receiver].is_none_or(|receiver| !pending.contains(&receiver))
        }) else {
            return Err("moving fragments have circular landing dependencies".into());
        };
        pending.remove(&ready);
        order.push(ready);
    }
    Ok(TravelOrder {
        owner,
        landings: order,
    })
}

fn earlier_motion_atoms(steps: &[ReactionStep], indices: &Indices<'_>) -> BTreeSet<usize> {
    if steps.iter().any(|step| step.to.is_some()) {
        // A targeted pose is absolute, so initial placement cannot propagate through it.
        return (0..indices.len()).collect();
    }
    steps
        .iter()
        .flat_map(|step| {
            step.paths
                .iter()
                .map(|path| &path.atom)
                .chain(step.motions.iter().flat_map(motion_atoms))
        })
        .map(|atom| indices[atom.as_str()])
        .collect()
}

fn motion_atoms(motion: &Motion) -> &[AtomId] {
    match motion {
        Motion::MoveAtom { atom, .. } => std::slice::from_ref(atom),
        Motion::TranslateGroup { atoms, .. } | Motion::RotateGroup { atoms, .. } => match atoms {
            MotionAtoms::Atoms(atoms) => atoms,
            MotionAtoms::Fragment { .. } => unreachable!("preparation expands fragment selectors"),
        },
    }
}

fn protected_atoms(frames: &[ReactionFrame], indices: &Indices<'_>) -> BTreeSet<usize> {
    let mut protected = BTreeSet::new();
    for frame in frames {
        for bond in &frame.bonds {
            if bond.haworth.is_some() {
                protected.extend(edge(indices, &bond.bond.a, &bond.bond.b));
            }
        }
        for stereo in &frame.stereo {
            match stereo {
                FrameStereo::Tetrahedral {
                    center, ligands, ..
                } => {
                    protected.insert(indices[center.as_str()]);
                    protected.extend(ligands.iter().filter_map(|ligand| {
                        if let FrameLigand::Atom(atom) = ligand {
                            Some(indices[atom.as_str()])
                        } else {
                            None
                        }
                    }));
                }
                FrameStereo::DoubleBond {
                    bond,
                    start_ligand,
                    end_ligand,
                    ..
                } => {
                    protected.extend(edge(indices, &bond.a, &bond.b));
                    protected.extend(edge(indices, start_ligand, end_ligand));
                }
            }
        }
    }
    protected
}

fn footprints(frame: &ReactionFrame, indices: &Indices<'_>) -> (Vec<f64>, Vec<bool>) {
    let mut radii: Vec<_> = frame
        .atoms
        .iter()
        .map(|atom| {
            if atom.charge != 0 || atom.hydrogen_side.is_some() {
                0.31
            } else if atom.element == "C" {
                0.055
            } else {
                0.21
            }
        })
        .collect();
    let mut hidden = vec![false; radii.len()];
    for entity in &frame.entities {
        radii[indices[entity.anchor.as_str()]] = 0.64;
        for member in &entity.members {
            let index = indices[member.as_str()];
            hidden[index] = true;
            radii[index] = 0.0;
        }
    }
    (radii, hidden)
}

fn edges(frame: &ReactionFrame, indices: &Indices<'_>) -> BTreeSet<Edge> {
    frame
        .bonds
        .iter()
        .map(|bond| edge(indices, &bond.bond.a, &bond.bond.b))
        .collect()
}

fn edge(indices: &Indices<'_>, a: &AtomId, b: &AtomId) -> Edge {
    ordered(indices[a.as_str()], indices[b.as_str()])
}

fn ordered(a: usize, b: usize) -> Edge {
    [a.min(b), a.max(b)]
}

fn adjacency(count: usize, edges: &BTreeSet<Edge>) -> Vec<Vec<usize>> {
    let mut neighbors = vec![Vec::new(); count];
    for &[a, b] in edges {
        neighbors[a].push(b);
        neighbors[b].push(a);
    }
    neighbors
}

fn component(anchor: usize, neighbors: &[Vec<usize>], excluded: Option<Edge>) -> Vec<usize> {
    let mut found = BTreeSet::from([anchor]);
    let mut pending = vec![anchor];
    while let Some(atom) = pending.pop() {
        for &next in &neighbors[atom] {
            if excluded != Some(ordered(atom, next)) && found.insert(next) {
                pending.push(next);
            }
        }
    }
    found.into_iter().collect()
}

fn components(neighbors: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut remaining: BTreeSet<_> = (0..neighbors.len()).collect();
    let mut groups = Vec::new();
    while let Some(&first) = remaining.first() {
        let group = component(first, neighbors, None);
        for atom in &group {
            remaining.remove(atom);
        }
        groups.push(group);
    }
    groups
}

fn normalize(point: Point, scale: f64) -> Position {
    [point.x / scale, point.y / scale]
}

fn translate(points: &mut [Position], atoms: &[usize], shift: Position) {
    for &atom in atoms {
        points[atom] = add(points[atom], shift);
    }
}

fn turn(points: &mut [Position], atoms: &[usize], center: Position, angle: f64, shift: Position) {
    if angle == 0.0 {
        translate(points, atoms, shift);
        return;
    }
    let rotation = angle.sin_cos();
    for &atom in atoms {
        points[atom] = add(
            add(center, rotate(subtract(points[atom], center), rotation)),
            shift,
        );
    }
}

fn midpoints(before: &[Position], end: &[Position]) -> Vec<Position> {
    before
        .iter()
        .zip(end)
        .map(|(&a, &b)| multiply(add(a, b), 0.5))
        .collect()
}

fn add(a: Position, b: Position) -> Position {
    [a[0] + b[0], a[1] + b[1]]
}

fn subtract(a: Position, b: Position) -> Position {
    [a[0] - b[0], a[1] - b[1]]
}

fn multiply(point: Position, scale: f64) -> Position {
    [point[0] * scale, point[1] * scale]
}

fn rotate([x, y]: Position, (sine, cosine): (f64, f64)) -> Position {
    [x * cosine - y * sine, x * sine + y * cosine]
}

fn normal([x, y]: Position) -> Position {
    [-y, x]
}

fn unit(point: Position) -> Option<Position> {
    let magnitude = point[0].hypot(point[1]);
    (magnitude > 1e-10).then(|| multiply(point, 1.0 / magnitude))
}
