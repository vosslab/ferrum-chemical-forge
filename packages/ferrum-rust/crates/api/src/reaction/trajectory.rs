//! Deterministic position interpolation for prepared reaction steps.

mod transfer;

use std::{
    collections::{BTreeMap, BTreeSet},
    f64::consts::{PI, TAU},
};

use ferrum_geometry::{Point2, Vector2, fit_rigid_transform};

use super::{
    AtomId, AtomPath, BondRef, FrameAtom, Point, ReactionError, ReactionFrame, ReactionStep,
    Waypoint, choreography,
};

/// Prepared geometry for one reaction-step pose.
#[derive(Clone, Debug, PartialEq, Default)]
pub(crate) struct Trajectory {
    atoms: BTreeMap<AtomId, AtomTrajectory>,
    paths: BTreeMap<AtomId, Vec<Waypoint>>,
    poses: BTreeMap<AtomId, super::effects::Poses>,
    attachments: BTreeMap<AtomId, [transfer::Attachment; 2]>,
}

#[derive(Clone, Debug, PartialEq)]
struct AtomTrajectory {
    start: Point,
    end: Point,
    source_center: Point,
    target_center: Point,
    radians: f64,
    residual: Point,
    route: Point,
    flight: Option<transfer::Flight>,
}

impl Trajectory {
    /// Delay a forming stroke or finish a breaking stroke early while a
    /// hydrogen travels. This changes the ink only, never the graph commit.
    pub(super) fn stroke_time(&self, step: &ReactionStep, bond: &BondRef, forming: bool) -> u32 {
        if [&bond.a, &bond.b].iter().any(|id| {
            self.atoms
                .get(*id)
                .is_some_and(|motion| motion.flight.is_some())
        }) {
            let (release, arrival) = choreography::transfer_window(step);
            if forming { arrival } else { release }
        } else {
            step.commit_ms()
        }
    }
}

/// Prepare the position interpolation from one admitted endpoint to another.
pub(super) fn prepare(
    before: &ReactionFrame,
    after: &ReactionFrame,
    step: &ReactionStep,
    changes: &[super::ReactionBondChange],
) -> Result<Trajectory, ReactionError> {
    let before_atoms = atom_index(before)?;
    let after_atoms = atom_index(after)?;
    if before_atoms.keys().collect::<Vec<_>>() != after_atoms.keys().collect::<Vec<_>>() {
        return Err(ReactionError::Invalid(
            "reaction endpoints must retain the same persistent atoms".to_owned(),
        ));
    }

    let paths = prepare_paths(&step.paths, &before_atoms, &after_atoms, step.duration_ms)?;
    let mut trajectory = Trajectory {
        paths,
        ..Trajectory::default()
    };
    if step.to.is_none() {
        trajectory.poses = super::effects::prepare(before, after, step, changes, &trajectory);
        return Ok(trajectory);
    }
    let components = conserved_components(before, after);
    let mut atoms = BTreeMap::new();
    for component in components {
        let source = component
            .iter()
            .map(|id| point2(before_atoms[id].position))
            .collect::<Result<Vec<_>, _>>()?;
        let target = component
            .iter()
            .map(|id| point2(after_atoms[id].position))
            .collect::<Result<Vec<_>, _>>()?;
        let fit = fit_rigid_transform(&source, &target).map_err(geometry_error)?;
        let source_center = centroid(&source)?;
        let target_center = centroid(&target)?;
        let route = automatic_component_route(
            source_center,
            target_center,
            &component,
            &before_atoms,
            &after_atoms,
            &before.canvas,
        )?;
        for id in &component {
            let start = before_atoms[id].position;
            let end = after_atoms[id].position;
            let rigid_end = rotate_about(start, source_center, target_center, fit.radians())?;
            atoms.insert(
                id.clone(),
                AtomTrajectory {
                    start,
                    end,
                    source_center: point(source_center),
                    target_center: point(target_center),
                    radians: fit.radians(),
                    residual: Point {
                        x: end.x - rigid_end.x,
                        y: end.y - rigid_end.y,
                    },
                    route,
                    flight: None,
                },
            );
        }
    }
    trajectory.atoms = atoms;
    if step.animation.style != super::AnimationStyle::Instant {
        transfer::route(before, after, step, &mut trajectory, changes)?;
    }
    Ok(trajectory)
}

/// Apply a prepared trajectory at the elapsed step time.
pub(super) fn apply(
    trajectory: &Trajectory,
    frame: &mut ReactionFrame,
    before: &ReactionFrame,
    after: &ReactionFrame,
    step: &ReactionStep,
    elapsed_ms: u32,
) -> Result<(), ReactionError> {
    if elapsed_ms > step.duration_ms {
        return Err(ReactionError::Invalid(
            "trajectory elapsed time exceeds the step duration".to_owned(),
        ));
    }
    let progress = f64::from(elapsed_ms) / f64::from(step.duration_ms.max(1));
    let travel = |id: &AtomId| {
        trajectory.poses.get(id).map_or(progress, |poses| {
            poses.progress(elapsed_ms, step.duration_ms)
        })
    };
    let offset = |atom: &mut FrameAtom| {
        if let Some(poses) = trajectory.poses.get(&atom.id) {
            let delta = poses.offset(elapsed_ms, step.duration_ms);
            atom.position.x += delta.x;
            atom.position.y += delta.y;
        }
    };
    let before_atoms = atom_index(before)?;
    let after_atoms = atom_index(after)?;
    if step.to.is_none() {
        let mut pose = before.clone();
        super::motion::apply_at(&mut pose, step, travel)?;
        let pose_atoms = atom_index(&pose)?;
        for atom in &mut frame.atoms {
            let source = pose_atoms.get(&atom.id).ok_or_else(|| {
                ReactionError::Invalid(format!("motion pose omitted atom {}", atom.id))
            })?;
            atom.position = source.position;
            let source_marks = source
                .marks
                .iter()
                .map(|mark| (mark.id.as_str(), mark))
                .collect::<BTreeMap<_, _>>();
            for mark in &mut atom.marks {
                if let Some(source_mark) = source_marks.get(mark.id.as_str()) {
                    mark.offset = source_mark.offset;
                }
            }
            if let Some(waypoints) = trajectory.paths.get(&atom.id) {
                atom.position = waypoint_position(
                    before_atoms[&atom.id].position,
                    after_atoms[&atom.id].position,
                    waypoints,
                    elapsed_ms,
                    step.duration_ms,
                )?;
            }
            offset(atom);
        }
        return Ok(());
    }
    for atom in &mut frame.atoms {
        let progress = travel(&atom.id);
        let eased = smoothstep(progress);
        let motion = trajectory.atoms.get(&atom.id).ok_or_else(|| {
            ReactionError::Invalid(format!("trajectory omitted atom {}", atom.id))
        })?;
        let generated = if let Some(flight) = motion.flight {
            let (release, arrival) = choreography::transfer_window(step);
            let time = f64::from(elapsed_ms.saturating_sub(release))
                / f64::from((arrival - release).max(1));
            flight.position(motion.start, motion.end, time.clamp(0.0, 1.0))
        } else {
            interpolated_position(motion, progress, eased)?
        };
        atom.position = trajectory
            .paths
            .get(&atom.id)
            .map(|waypoints| {
                waypoint_position(
                    motion.start,
                    motion.end,
                    waypoints,
                    elapsed_ms,
                    step.duration_ms,
                )
            })
            .transpose()?
            .unwrap_or(generated);
        if !trajectory.attachments.contains_key(&atom.id) {
            offset(atom);
        }
        interpolate_marks(
            atom,
            before_atoms[&atom.id],
            after_atoms[&atom.id],
            eased,
            motion.radians,
        )?;
    }
    // Follow the donor through release and the acceptor after arrival. During
    // transit, use the same moving endpoints used to select the clear arc.
    if !trajectory.attachments.is_empty() {
        let positions = atom_index(frame)?;
        let (release, arrival) = choreography::transfer_window(step);
        let time = (f64::from(elapsed_ms.saturating_sub(release))
            / f64::from((arrival - release).max(1)))
        .min(1.0);
        let mut attached = BTreeMap::new();
        for (id, ends) in &trajectory.attachments {
            let [start, end] = ends
                .each_ref()
                .map(|a| a.position(positions[&a.partner].position));
            attached.insert(
                id,
                trajectory.atoms[id]
                    .flight
                    .expect("attached hydrogen flight")
                    .position(start, end, time),
            );
        }
        for atom in &mut frame.atoms {
            if let Some(position) = attached.get(&atom.id) {
                atom.position = *position;
                offset(atom);
            }
        }
    }
    Ok(())
}

/// Register generated coordinates before interpolation. Equivalent SMILES can
/// lay out the same fragment on opposite sides of an axis. Choose the closer
/// drawing, then project wedges from the unchanged chemical parity.
pub(super) fn register_smiles(
    before: &ReactionFrame,
    after: &mut ReactionFrame,
) -> Result<(), ReactionError> {
    let before_atoms = atom_index(before)?;
    // Anchor the fit on the largest unchanged bonded fragment. With no
    // retained bonds the complete shared atom set is the best reference.
    let anchor = shared_components(before, after, |a, b| a == b)
        .into_iter()
        .filter(|group| group.len() > 1)
        .min_by(|a, b| b.len().cmp(&a.len()).then(a.cmp(b)));
    let shared = after
        .atoms
        .iter()
        .filter(|atom| before_atoms.contains_key(&atom.id))
        .filter(|atom| {
            anchor
                .as_ref()
                .is_none_or(|ids| ids.binary_search(&atom.id).is_ok())
        })
        .collect::<Vec<_>>();
    if shared.is_empty() {
        return Ok(());
    }
    let target = shared
        .iter()
        .map(|atom| point2(before_atoms[&atom.id].position))
        .collect::<Result<Vec<_>, _>>()?;
    let register = |sign: f64| {
        let source = shared
            .iter()
            .map(|atom| Point2::new(sign * atom.position.x, atom.position.y))
            .collect::<Result<Vec<_>, _>>()?;
        let fit = fit_rigid_transform(&source, &target)?;
        let mut error = 0.0;
        for (from, &to) in source.into_iter().zip(&target) {
            error += fit.apply(from)?.distance_to(to).powi(2);
        }
        Ok::<_, ferrum_geometry::GeometryError>((fit, error))
    };
    let (mut fit, error) = register(1.0).map_err(geometry_error)?;
    let mut sign = 1.0;
    if shared.len() >= 3 {
        let (reflected, residual) = register(-1.0).map_err(geometry_error)?;
        if residual < error {
            fit = reflected;
            sign = -1.0;
        }
    }
    for atom in &mut after.atoms {
        atom.position.x *= sign;
        atom.position = point(fit.apply(point2(atom.position)?).map_err(geometry_error)?);
    }
    Ok(())
}

fn atom_index(frame: &ReactionFrame) -> Result<BTreeMap<AtomId, &FrameAtom>, ReactionError> {
    let mut index = BTreeMap::new();
    for atom in &frame.atoms {
        if index.insert(atom.id.clone(), atom).is_some() {
            return Err(ReactionError::Invalid(format!(
                "reaction frame repeats atom {}",
                atom.id
            )));
        }
    }
    Ok(index)
}

/// Fragments that stay connected during the change, including order changes.
pub(super) fn conserved_components(
    before: &ReactionFrame,
    after: &ReactionFrame,
) -> Vec<Vec<AtomId>> {
    shared_components(before, after, |_, _| true)
}

fn shared_components(
    before: &ReactionFrame,
    after: &ReactionFrame,
    keep: impl Fn(u8, u8) -> bool,
) -> Vec<Vec<AtomId>> {
    let after_bonds = after
        .bonds
        .iter()
        .map(|bond| (bond.bond.key(), bond.order))
        .collect::<BTreeMap<_, _>>();
    components(before, |bond| {
        after_bonds
            .get(&bond.bond.key())
            .is_some_and(|&order| keep(bond.order, order))
    })
}

/// Connected groups of admitted atoms, retaining only the selected bonds.
pub(super) fn components(
    frame: &ReactionFrame,
    keep: impl Fn(&super::FrameBond) -> bool,
) -> Vec<Vec<AtomId>> {
    let mut neighbours = frame
        .atoms
        .iter()
        .map(|atom| (atom.id.clone(), Vec::new()))
        .collect::<BTreeMap<_, _>>();
    for bond in &frame.bonds {
        if keep(bond) {
            neighbours
                .get_mut(&bond.bond.a)
                .expect("all bond atoms admitted")
                .push(bond.bond.b.clone());
            neighbours
                .get_mut(&bond.bond.b)
                .expect("all bond atoms admitted")
                .push(bond.bond.a.clone());
        }
    }
    let mut unvisited = neighbours.keys().cloned().collect::<BTreeSet<_>>();
    let mut components = Vec::new();
    while let Some(first) = unvisited.first().cloned() {
        let mut stack = vec![first];
        let mut component = Vec::new();
        while let Some(id) = stack.pop() {
            if !unvisited.remove(&id) {
                continue;
            }
            component.push(id.clone());
            stack.extend(neighbours[&id].iter().rev().cloned());
        }
        component.sort();
        components.push(component);
    }
    components
}

fn automatic_component_route(
    start: Point2,
    end: Point2,
    component: &[AtomId],
    before_atoms: &BTreeMap<AtomId, &FrameAtom>,
    after_atoms: &BTreeMap<AtomId, &FrameAtom>,
    canvas: &super::ReactionCanvas,
) -> Result<Point, ReactionError> {
    let direction = end - start;
    // A stationary retained fragment is the obstacle that establishes the
    // route. Moving it as well would create a new collision and defeats a
    // caller's authored endpoint pose.
    if direction.length() == 0.0 {
        return Ok(Point { x: 0.0, y: 0.0 });
    }
    // Atom centers alone understate the clearance required by outlined labels.
    // A route therefore reserves approximately one ordinary depiction bond
    // length. This is especially important for an unbonded mapped proton that
    // approaches an atom to form a bond.
    let clearance = (f64::from(canvas.width.min(canvas.height)) * 0.10).clamp(24.0, 48.0);
    let route_limit = clearance * 2.0;
    let mut nearest: Option<(f64, Point2, Point2)> = None;
    let mut relative_paths = Vec::new();
    for (other_id, atom) in before_atoms {
        if component.binary_search(other_id).is_ok() {
            continue;
        }
        let after_atom = after_atoms.get(other_id).ok_or_else(|| {
            ReactionError::Invalid(format!("trajectory endpoint omits atom {other_id}"))
        })?;
        let relative_start = start - point2(atom.position)?;
        let relative_end = end - point2(after_atom.position)?;
        let relative_start_point =
            Point2::new(relative_start.x(), relative_start.y()).map_err(geometry_error)?;
        let relative_end_point =
            Point2::new(relative_end.x(), relative_end.y()).map_err(geometry_error)?;
        relative_paths.push((relative_start_point, relative_end_point));
        let origin = Point2::new(0.0, 0.0).expect("zero is finite");
        let relative_distance =
            distance_to_segment(origin, relative_start_point, relative_end_point);
        if relative_distance < clearance
            && nearest.is_none_or(|(best, _, _)| relative_distance < best)
        {
            nearest = Some((relative_distance, relative_start_point, relative_end_point));
        }
    }
    let Some((distance, relative_start, relative_end)) = nearest else {
        return Ok(Point { x: 0.0, y: 0.0 });
    };
    let relative_direction = relative_end - relative_start;
    let route_direction = if relative_direction.length() == 0.0 {
        direction
    } else {
        relative_direction
    };
    if route_direction.length() == 0.0 {
        return Ok(Point { x: 0.0, y: 0.0 });
    }
    let perpendicular = route_direction
        .perpendicular_left()
        .normalized()
        .map_err(geometry_error)?;
    let amount = (clearance - distance + 1.0).min(route_limit);
    let sign = route_sign(&relative_paths, perpendicular, amount);
    Ok(Point {
        x: perpendicular.x() * amount * sign,
        y: perpendicular.y() * amount * sign,
    })
}

/// Choose the side that leaves the widest center clearance through the route.
/// This deterministic comparison avoids using the shortest side when it sends
/// a moving mapped atom through the label of another retained atom.
fn route_sign(paths: &[(Point2, Point2)], perpendicular: Vector2, amount: f64) -> f64 {
    let clearance_for = |sign: f64| {
        paths
            .iter()
            .flat_map(|(start, end)| {
                [0.25, 0.5, 0.75].into_iter().map(move |progress| {
                    let direct = Point2::new(
                        start.x() + (end.x() - start.x()) * progress,
                        start.y() + (end.y() - start.y()) * progress,
                    )
                    .expect("finite route interpolation");
                    let envelope = 4.0 * progress * (1.0 - progress);
                    let routed = Point2::new(
                        direct.x() + perpendicular.x() * amount * sign * envelope,
                        direct.y() + perpendicular.y() * amount * sign * envelope,
                    )
                    .expect("finite route candidate");
                    routed.distance_to(Point2::new(0.0, 0.0).expect("finite origin"))
                })
            })
            .fold(f64::INFINITY, f64::min)
    };
    let positive = clearance_for(1.0);
    let negative = clearance_for(-1.0);
    if positive >= negative { 1.0 } else { -1.0 }
}

fn prepare_paths(
    paths: &[AtomPath],
    before: &BTreeMap<AtomId, &FrameAtom>,
    after: &BTreeMap<AtomId, &FrameAtom>,
    duration_ms: u32,
) -> Result<BTreeMap<AtomId, Vec<Waypoint>>, ReactionError> {
    let mut result = BTreeMap::new();
    for path in paths {
        if !before.contains_key(&path.atom) || !after.contains_key(&path.atom) {
            return Err(ReactionError::Invalid(format!(
                "path references unknown atom {}",
                path.atom
            )));
        }
        let mut waypoints = path.waypoints.clone();
        waypoints.sort_by_key(|waypoint| waypoint.at_ms);
        if waypoints
            .iter()
            .any(|waypoint| waypoint.at_ms == 0 || waypoint.at_ms >= duration_ms)
        {
            return Err(ReactionError::Invalid(format!(
                "path for atom {} has a waypoint outside the open step interval",
                path.atom
            )));
        }
        if waypoints
            .windows(2)
            .any(|pair| pair[0].at_ms == pair[1].at_ms)
        {
            return Err(ReactionError::Invalid(format!(
                "path for atom {} repeats a waypoint timestamp",
                path.atom
            )));
        }
        if !waypoints
            .iter()
            .all(|waypoint| waypoint.x.is_finite() && waypoint.y.is_finite())
        {
            return Err(ReactionError::Invalid(format!(
                "path for atom {} has non-finite coordinates",
                path.atom
            )));
        }
        if result.insert(path.atom.clone(), waypoints).is_some() {
            return Err(ReactionError::Invalid(format!(
                "reaction step repeats a path for atom {}",
                path.atom
            )));
        }
    }
    Ok(result)
}

fn interpolated_position(
    motion: &AtomTrajectory,
    progress: f64,
    eased: f64,
) -> Result<Point, ReactionError> {
    if progress == 0.0 {
        return Ok(motion.start);
    }
    if progress == 1.0 {
        return Ok(motion.end);
    }
    let source_center = point2(motion.source_center)?;
    let target_center = point2(motion.target_center)?;
    let partial_center = Point2::new(
        source_center.x() + (target_center.x() - source_center.x()) * eased,
        source_center.y() + (target_center.y() - source_center.y()) * eased,
    )
    .map_err(geometry_error)?;
    let rigid = rotate_about(
        motion.start,
        source_center,
        partial_center,
        motion.radians * eased,
    )?;
    Ok(Point {
        x: rigid.x + motion.residual.x * eased + motion.route.x * 4.0 * progress * (1.0 - progress),
        y: rigid.y + motion.residual.y * eased + motion.route.y * 4.0 * progress * (1.0 - progress),
    })
}

fn waypoint_position(
    start: Point,
    end: Point,
    waypoints: &[Waypoint],
    elapsed_ms: u32,
    duration_ms: u32,
) -> Result<Point, ReactionError> {
    if elapsed_ms == duration_ms {
        return Ok(end);
    }
    let mut points = Vec::with_capacity(waypoints.len() + 2);
    points.push((0, start));
    points.extend(waypoints.iter().map(|waypoint| {
        (
            waypoint.at_ms,
            Point {
                x: waypoint.x,
                y: waypoint.y,
            },
        )
    }));
    points.push((duration_ms, end));
    let index = points
        .partition_point(|(at_ms, _)| *at_ms <= elapsed_ms)
        .saturating_sub(1);
    let (start_ms, from) = points[index];
    let (end_ms, to) = points[index + 1];
    let local = f64::from(elapsed_ms - start_ms) / f64::from(end_ms - start_ms);
    let eased = smoothstep(local);
    Ok(Point {
        x: from.x + (to.x - from.x) * eased,
        y: from.y + (to.y - from.y) * eased,
    })
}

fn interpolate_marks(
    atom: &mut FrameAtom,
    before: &FrameAtom,
    after: &FrameAtom,
    progress: f64,
    _component_rotation: f64,
) -> Result<(), ReactionError> {
    let after_marks = after
        .marks
        .iter()
        .map(|mark| (mark.id.as_str(), mark))
        .collect::<BTreeMap<_, _>>();
    for mark in &mut atom.marks {
        if let Some(target) = after_marks.get(mark.id.as_str()) {
            let source = before.marks.iter().find(|source| source.id == mark.id);
            if let Some(source) = source {
                mark.offset =
                    polar_offset(source.offset, target.offset, progress, _component_rotation);
            }
        }
    }
    Ok(())
}

fn polar_offset(start: Point, end: Point, progress: f64, rotation: f64) -> Point {
    if progress == 0.0 || progress == 1.0 {
        return if progress == 0.0 { start } else { end };
    }
    let first_radius = start.x.hypot(start.y);
    let second_radius = end.x.hypot(end.y);
    if first_radius == 0.0 || second_radius == 0.0 {
        return Point {
            x: start.x + (end.x - start.x) * progress,
            y: start.y + (end.y - start.y) * progress,
        };
    }
    let first_angle = start.y.atan2(start.x);
    let mut delta = (end.y.atan2(end.x) - first_angle + PI).rem_euclid(TAU) - PI;
    if (delta.abs() - PI).abs() < 1e-12 {
        delta = if rotation < 0.0 { -PI } else { PI };
    }
    let radius = first_radius + (second_radius - first_radius) * progress;
    let angle = first_angle + delta * progress;
    Point {
        x: radius * angle.cos(),
        y: radius * angle.sin(),
    }
}

fn centroid(points: &[Point2]) -> Result<Point2, ReactionError> {
    let count = points.len() as f64;
    Point2::new(
        points.iter().map(|point| point.x()).sum::<f64>() / count,
        points.iter().map(|point| point.y()).sum::<f64>() / count,
    )
    .map_err(geometry_error)
}

fn rotate_about(
    point: Point,
    source_center: Point2,
    target_center: Point2,
    radians: f64,
) -> Result<Point, ReactionError> {
    let offset_x = point.x - source_center.x();
    let offset_y = point.y - source_center.y();
    let (sine, cosine) = radians.sin_cos();
    let x = cosine.mul_add(offset_x, -sine * offset_y) + target_center.x();
    let y = sine.mul_add(offset_x, cosine * offset_y) + target_center.y();
    if !x.is_finite() || !y.is_finite() {
        return Err(ReactionError::Invalid(
            "trajectory coordinate is not finite".to_owned(),
        ));
    }
    Ok(Point { x, y })
}

fn point2(point: Point) -> Result<Point2, ReactionError> {
    Point2::new(point.x, point.y).map_err(geometry_error)
}

fn point(point: Point2) -> Point {
    Point {
        x: point.x(),
        y: point.y(),
    }
}

fn distance_to_segment(point: Point2, start: Point2, end: Point2) -> f64 {
    let segment = end - start;
    let squared_length = segment.dot(segment);
    if squared_length == 0.0 {
        return point.distance_to(start);
    }
    let offset = point - start;
    let parameter = (offset.dot(segment) / squared_length).clamp(0.0, 1.0);
    let nearest = Point2::new(
        start.x() + segment.x() * parameter,
        start.y() + segment.y() * parameter,
    )
    .expect("finite interpolated segment point");
    point.distance_to(nearest)
}

fn smoothstep(value: f64) -> f64 {
    let clamped = value.clamp(0.0, 1.0);
    clamped * clamped * (3.0 - 2.0 * clamped)
}

fn geometry_error(error: ferrum_geometry::GeometryError) -> ReactionError {
    ReactionError::Invalid(format!("trajectory geometry failed: {error}"))
}

#[cfg(test)]
mod tests;
