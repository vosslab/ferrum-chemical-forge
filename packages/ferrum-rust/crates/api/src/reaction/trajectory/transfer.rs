//! Plan simultaneous transfers of individually tracked hydrogen atoms.
//! A curved detour is needed when a direct exchange would cross the skeleton.

use std::collections::BTreeMap;

use ferrum_geometry::Point2;

use super::{
    Point, ReactionError, ReactionFrame, ReactionStep, Trajectory, choreography,
    distance_to_segment, point2, smoothstep,
};
use crate::reaction::{AtomId, ReactionBondChange, ReactionCanvas};

/// The mid-flight excursion and lateral spread of its two cubic controls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Flight {
    bend: Point,
    spread: Point,
}

const ZERO: Point = Point { x: 0.0, y: 0.0 };
const STRAIGHT: Flight = Flight {
    bend: ZERO,
    spread: ZERO,
};

impl Flight {
    fn offset(self, fraction: f64) -> Point {
        let t = smoothstep(fraction);
        let weight = 4.0 * t * (1.0 - t);
        // Linear blending selects the departure control (bend - spread)
        // and arrival control (bend + spread). Both vanish at the endpoints.
        let side = 2.0 * t - 1.0;
        Point {
            x: (self.bend.x + side * self.spread.x) * weight,
            y: (self.bend.y + side * self.spread.y) * weight,
        }
    }

    pub(super) fn position(self, start: Point, end: Point, fraction: f64) -> Point {
        // Quintic easing gives H time to clear the donor before a faster mid-flight jump.
        let t = smoothstep(fraction);
        let travel = t * t * t * (t * (6.0 * t - 15.0) + 10.0);
        let offset = self.offset(fraction);
        Point {
            x: start.x + (end.x - start.x) * travel + offset.x,
            y: start.y + (end.y - start.y) * travel + offset.y,
        }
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
        trajectory.poses = super::super::effects::prepare(before, after, step, changes, trajectory);
        return Ok(());
    }
    // Reserve compact paths first. Each later route has to clear them at
    // the same points in time, even if their curves cross on the page.
    moving.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(b.1)));
    // Try each hydrogen on the release/arrival clock before creating poses.
    // A clear one-sided flight keeps the ordinary fragment interpolation.
    for &(_, id) in &moving {
        trajectory
            .atoms
            .get_mut(id)
            .expect("mapped hydrogen")
            .flight = Some(STRAIGHT);
        if let Some((donor, acceptor)) = attachment(before, id).zip(attachment(after, id))
            && donor.partner != acceptor.partner
        {
            trajectory.attachments.insert(id.clone(), [donor, acceptor]);
        }
    }
    select_bends(before, after, step, trajectory, &moving, true)?;
    // Release and arrival clocks determine the energetic poses. Once the
    // clocks are fixed, check the bends against the actual retimed motion.
    trajectory.poses = super::super::effects::prepare(before, after, step, changes, trajectory);
    if !trajectory.poses.is_empty()
        && moving
            .iter()
            .any(|(_, id)| trajectory.atoms[*id].flight.is_some())
    {
        select_bends(before, after, step, trajectory, &moving, false)?;
    }
    Ok(())
}

fn select_bends(
    before: &ReactionFrame,
    after: &ReactionFrame,
    step: &ReactionStep,
    trajectory: &mut Trajectory,
    moving: &[(f64, &AtomId)],
    select_timing: bool,
) -> Result<(), ReactionError> {
    let mut obstacles = Obstacles::sample(before, after, step, trajectory, moving)?;
    for &(_, id) in moving {
        let motion = trajectory.atoms.get_mut(id).expect("mapped hydrogen");
        let mut track = obstacles.tracks.remove(id).expect("sampled hydrogen");
        if let Some(flight) = motion.flight {
            // Remove only the analytic bend from the sampled final positions.
            // This centerline includes the host motion and the H's own recoil.
            let straight = track
                .iter()
                .zip(&obstacles.poses)
                .map(|(p, (time, _))| {
                    let offset = flight.offset(*time);
                    Point {
                        x: p.x - offset.x,
                        y: p.y - offset.y,
                    }
                })
                .collect::<Vec<_>>();
            let charged = before
                .atoms
                .iter()
                .chain(&after.atoms)
                .any(|a| &a.id == id && a.charge != 0);
            let exchange = trajectory.attachments.contains_key(id);
            let bend = obstacles.detour(
                &straight,
                &before.canvas,
                before.label_size,
                charged,
                exchange,
            )?;
            if let Some(bend) = bend
                && (!select_timing || exchange || bend != STRAIGHT)
            {
                motion.flight = Some(bend);
                for ((p, center), (time, _)) in track.iter_mut().zip(straight).zip(&obstacles.poses)
                {
                    let offset = bend.offset(*time);
                    *p = Point {
                        x: center.x + offset.x,
                        y: center.y + offset.y,
                    };
                }
            } else if select_timing {
                motion.flight = None;
                trajectory.attachments.remove(id);
                for (p, (time, _)) in track.iter_mut().zip(&obstacles.poses) {
                    let progress = step_progress(step, *time);
                    *p = super::interpolated_position(motion, progress, smoothstep(progress))?;
                }
            }
        }
        for (point, (_, atoms)) in track.into_iter().zip(&mut obstacles.poses) {
            atoms.push(point2(point)?);
        }
    }
    Ok(())
}

fn step_progress(step: &ReactionStep, time: f64) -> f64 {
    let (release, arrival) = choreography::transfer_window(step);
    (f64::from(release) + f64::from(arrival - release) * time) / f64::from(step.duration_ms)
}

struct Obstacles {
    tracks: BTreeMap<AtomId, Vec<Point>>,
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
        let count = ((4.0 * distance / before.label_size.max(1.0)).ceil() as u32)
            .max(2)
            .min(limit);
        let mut poses = Vec::new();
        let mut pose = before.clone();
        let mut tracks = BTreeMap::<AtomId, Vec<Point>>::new();
        for index in 0..=count {
            let time = f64::from(index) / f64::from(count);
            let ms = release + (time * f64::from(arrival - release)).round() as u32;
            super::apply(trajectory, &mut pose, before, after, step, ms)?;
            for atom in &pose.atoms {
                if !indices.contains_key(&atom.id) {
                    tracks
                        .entry(atom.id.clone())
                        .or_default()
                        .push(atom.position);
                }
            }
            let time = f64::from(ms - release) / f64::from(arrival - release);
            let points = fixed
                .iter()
                .map(|&i| point2(pose.atoms[i].position))
                .collect::<Result<_, _>>()?;
            poses.push((time, points));
        }
        Ok(Self {
            poses,
            tracks,
            bonds,
        })
    }

    fn detour(
        &self,
        centerline: &[Point],
        canvas: &ReactionCanvas,
        label_size: f64,
        charged: bool,
        exchange: bool,
    ) -> Result<Option<Flight>, ReactionError> {
        let width = f64::from(canvas.width);
        let height = f64::from(canvas.height);
        let clear = |flight: Flight| -> Result<bool, ReactionError> {
            for ((time, atoms), center) in self.poses.iter().zip(centerline) {
                let offset = flight.offset(*time);
                let p = point2(Point {
                    x: center.x + offset.x,
                    y: center.y + offset.y,
                })?;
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
        // A simple dissociation or association keeps its authored stroke timing.
        let direct = clear(STRAIGHT)?;
        if direct && !exchange {
            return Ok(Some(STRAIGHT));
        }
        // Give H a visible leap proportional to its travel when either side is clear.
        let start = centerline[0];
        let end = centerline[centerline.len() - 1];
        for side in [0.25, -0.25] {
            let flight = Flight {
                bend: Point {
                    x: (start.y - end.y) * side,
                    y: (end.x - start.x) * side,
                },
                spread: ZERO,
            };
            if clear(flight)? {
                return Ok(Some(flight));
            }
        }
        if direct {
            return Ok(Some(STRAIGHT));
        }
        // Prefer compact single bends. If both ends of a branch obstruct
        // the same arc, depart on one side and approach on the other.
        for spreads in [&[0.0][..], &[0.5, -0.5, 1.0, -1.0][..]] {
            let increment = label_size.max(1.0);
            let mut amount = increment;
            while amount <= width.max(height) {
                for bend in [
                    Point { x: amount, y: 0.0 },
                    Point { x: -amount, y: 0.0 },
                    Point { x: 0.0, y: amount },
                    Point { x: 0.0, y: -amount },
                ] {
                    for &spread in spreads {
                        let flight = Flight {
                            bend,
                            spread: Point {
                                x: -bend.y * spread,
                                y: bend.x * spread,
                            },
                        };
                        if clear(flight)? {
                            return Ok(Some(flight));
                        }
                    }
                }
                amount += increment;
            }
        }
        // The geometric screen is conservative. If no arc fits, keep the
        // normal trajectory and let the native ink check decide.
        Ok(None)
    }
}
