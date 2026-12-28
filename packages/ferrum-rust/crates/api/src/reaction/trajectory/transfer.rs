//! Plan simultaneous transfers of individually tracked hydrogen atoms.
//! A curved detour is needed when a direct exchange would cross the skeleton.

use std::collections::BTreeMap;

use ferrum_geometry::Point2;

use super::{
    Point, ReactionError, ReactionFrame, ReactionStep, Trajectory, choreography,
    distance_to_segment, point2, smoothstep,
};
use crate::reaction::{AtomId, ReactionBondChange, ReactionCanvas};

/// Position during the free part of the transfer, including the exact endpoints.
pub(super) fn position(start: Point, end: Point, route: Point, fraction: f64) -> Point {
    let t = smoothstep(fraction);
    let travel = smoothstep(t);
    let bend = 4.0 * t * (1.0 - t);
    Point {
        x: start.x + (end.x - start.x) * travel + route.x * bend,
        y: start.y + (end.y - start.y) * travel + route.y * bend,
    }
}

/// One end of a free flight, relative to the moving donor or acceptor.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Attachment {
    pub(super) partner: AtomId,
    offset: Point,
}

impl Attachment {
    pub(super) fn position(&self, partner: Point) -> Point {
        Point {
            x: partner.x + self.offset.x,
            y: partner.y + self.offset.y,
        }
    }
}

fn attachment(frame: &ReactionFrame, hydrogen: &AtomId) -> Option<Attachment> {
    let bond = frame
        .bonds
        .iter()
        .find(|b| &b.bond.a == hydrogen || &b.bond.b == hydrogen)?;
    let partner = if &bond.bond.a == hydrogen {
        &bond.bond.b
    } else {
        &bond.bond.a
    };
    let host = frame
        .atoms
        .iter()
        .find(|a| &a.id == partner && a.element != "H")?;
    let h = frame.atoms.iter().find(|a| &a.id == hydrogen)?;
    Some(Attachment {
        partner: partner.clone(),
        offset: Point {
            x: h.position.x - host.position.x,
            y: h.position.y - host.position.y,
        },
    })
}

pub(super) fn route(
    before: &ReactionFrame,
    after: &ReactionFrame,
    step: &ReactionStep,
    trajectory: &mut Trajectory,
    changes: &[ReactionBondChange],
) -> Result<(), ReactionError> {
    let mut moving = Vec::new();
    for atom in &before.atoms {
        let id = &atom.id;
        if atom.element != "H" || trajectory.paths.contains_key(id) {
            continue;
        }
        let motion = &trajectory.atoms[id];
        let distance = point2(motion.start)?.distance_to(point2(motion.end)?);
        if distance == 0.0 {
            continue;
        }
        // A free proton approaching or leaving a single partner needs the
        // same clearance as a hydrogen exchanged between two partners.
        if changes.iter().any(|c| &c.bond.a == id || &c.bond.b == id) {
            moving.push((distance, id));
        }
    }
    if moving.is_empty() {
        return Ok(());
    }
    // Reserve compact paths first. Each later route has to clear them at
    // the same points in time, even if their curves cross on the page.
    moving.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(b.1)));
    let canvas = &before.canvas;
    let label_size = before.label_size;
    let mut obstacles = Obstacles::sample(before, after, step, trajectory, &moving, label_size)?;
    for (_, id) in moving {
        let motion = trajectory.atoms.get_mut(id).expect("mapped hydrogen");
        let charged = before
            .atoms
            .iter()
            .chain(&after.atoms)
            .any(|atom| &atom.id == id && atom.charge != 0);
        let attachments = attachment(before, id)
            .zip(attachment(after, id))
            .filter(|(from, to)| from.partner != to.partner)
            .map(|(from, to)| [from, to]);
        // Evaluate the moving endpoints once, then try each bend against the
        // same poses. An unobstructed exchange still follows both partners.
        let endpoints: Vec<_> = obstacles
            .poses
            .iter()
            .map(|(_, atoms)| {
                attachments
                    .as_ref()
                    .map_or([motion.start, motion.end], |ends| {
                        ends.each_ref()
                            .map(|a| a.position(super::point(atoms[obstacles.indices[&a.partner]])))
                    })
            })
            .collect();
        if let Some(bend) = obstacles.detour(&endpoints, canvas, label_size, charged)?
            && (attachments.is_some() || bend.x != 0.0 || bend.y != 0.0)
        {
            motion.route = bend;
            motion.transfer = true;
            if let Some(ends) = attachments {
                trajectory.attachments.insert(id.clone(), ends);
            }
        }
        for ((time, points), [start, end]) in obstacles.poses.iter_mut().zip(endpoints) {
            let point = if motion.transfer {
                position(start, end, motion.route, *time)
            } else {
                let progress = step_progress(step, *time);
                super::interpolated_position(motion, progress, smoothstep(progress))?
            };
            points.push(point2(point)?);
        }
    }
    Ok(())
}

fn step_progress(step: &ReactionStep, time: f64) -> f64 {
    let (release, arrival) = choreography::transfer_window(step);
    (f64::from(release) + f64::from(arrival - release) * time) / f64::from(step.duration_ms)
}

struct Obstacles {
    indices: BTreeMap<AtomId, usize>,
    poses: Vec<(f64, Vec<Point2>)>,
    bonds: Vec<(usize, usize)>,
}

impl Obstacles {
    fn sample(
        before: &ReactionFrame,
        after: &ReactionFrame,
        step: &ReactionStep,
        trajectory: &Trajectory,
        moving: &[(f64, &AtomId)],
        label_size: f64,
    ) -> Result<Self, ReactionError> {
        let fixed = before
            .atoms
            .iter()
            .enumerate()
            .filter(|(_, atom)| !moving.iter().any(|&(_, id)| id == &atom.id))
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        let indices = fixed
            .iter()
            .enumerate()
            .map(|(index, &source)| (before.atoms[source].id.clone(), index))
            .collect::<BTreeMap<_, _>>();
        let bonds = before
            .bonds
            .iter()
            .filter_map(|bond| Some((*indices.get(&bond.bond.a)?, *indices.get(&bond.bond.b)?)))
            .collect();

        // Sample at sub-glyph distances, bounded by the distinct milliseconds
        // in transit and the existing playback budget even on a very wide page.
        let distance = moving.last().expect("transfer").0;
        let (release, arrival) = choreography::transfer_window(step);
        let limit = (arrival - release).min(crate::reaction::engine::MAX_FRAMES as u32 - 1);
        let count = ((4.0 * distance / label_size.max(1.0)).ceil() as u32)
            .max(2)
            .min(limit);
        let mut poses = Vec::new();
        let mut pose = before.clone();
        for index in 0..=count {
            let time = f64::from(index) / f64::from(count);
            let ms = release + (time * f64::from(arrival - release)).round() as u32;
            super::apply(trajectory, &mut pose, before, after, step, ms)?;
            let points = fixed
                .iter()
                .map(|&i| point2(pose.atoms[i].position))
                .collect::<Result<_, _>>()?;
            poses.push((time, points));
        }
        Ok(Self {
            poses,
            bonds,
            indices,
        })
    }

    fn detour(
        &self,
        endpoints: &[[Point; 2]],
        canvas: &ReactionCanvas,
        label_size: f64,
        charged: bool,
    ) -> Result<Option<Point>, ReactionError> {
        let width = f64::from(canvas.width);
        let height = f64::from(canvas.height);
        let clear = |bend| -> Result<bool, ReactionError> {
            for ((time, atoms), &[start, end]) in self.poses.iter().zip(endpoints) {
                let p = point2(position(start, end, bend, *time))?;
                if p.x() < label_size * 0.5
                    || p.x() > width - label_size * 0.5
                    || p.y() < label_size * 0.5
                    || p.y() > height - label_size * 0.5
                    // A proton's superscript extends into the upper corner
                    // outside the ordinary H clearance circle.
                    || atoms.iter().any(|atom| {
                        let separation = if charged {
                            (p.x() - atom.x()).abs().max((p.y() - atom.y()).abs())
                        } else {
                            p.distance_to(*atom)
                        };
                        separation < label_size * 1.1
                    })
                    || self
                        .bonds
                        .iter()
                        .any(|&(a, b)| distance_to_segment(p, atoms[a], atoms[b]) < label_size * 0.65)
                {
                    return Ok(false);
                }
            }
            Ok(true)
        };
        let straight = Point { x: 0.0, y: 0.0 };
        if clear(straight)? {
            return Ok(Some(straight));
        }

        // Search by increasing bend so the first clear arc is compact.
        let mut bend = label_size.max(1.0);
        while bend <= width.max(height) {
            for offset in [
                Point { x: bend, y: 0.0 },
                Point { x: -bend, y: 0.0 },
                Point { x: 0.0, y: bend },
                Point { x: 0.0, y: -bend },
            ] {
                if clear(offset)? {
                    return Ok(Some(offset));
                }
            }
            bend += label_size.max(1.0);
        }
        // The geometric screen is conservative. If no arc fits, keep the
        // normal trajectory and let the native ink check decide.
        Ok(None)
    }
}
