//! Authored atom and group motion for one reaction-step pose.

use std::collections::BTreeMap;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use super::{AtomId, Motion, Point, ReactionCanvas, ReactionError, ReactionFrame, ReactionStep};

/// Apply a step's authored pose relative to its preceding endpoint.
///
/// Positions and mark offsets are staged before the frame changes so a rejected
/// motion leaves its input untouched.
pub(super) fn apply(
    frame: &mut ReactionFrame,
    step: &ReactionStep,
    progress: f64,
) -> Result<(), ReactionError> {
    apply_at(frame, step, |_| progress)
}

pub(super) fn apply_at(
    frame: &mut ReactionFrame,
    step: &ReactionStep,
    time: impl Fn(&AtomId) -> f64,
) -> Result<(), ReactionError> {
    if step.motions.is_empty() {
        return Ok(());
    }

    let atom_indices = frame
        .atoms
        .iter()
        .enumerate()
        .map(|(index, atom)| (&atom.id, index))
        .collect::<BTreeMap<_, _>>();
    let mut positions = BTreeMap::new();
    for motion in &step.motions {
        let atoms = match motion {
            Motion::MoveAtom { atom, .. } => std::slice::from_ref(atom),
            Motion::TranslateGroup { atoms, .. } | Motion::RotateGroup { atoms, .. } => {
                atoms.explicit().ok_or_else(|| {
                    ReactionError::Invalid(
                        "motion fragment was not expanded during preparation".to_owned(),
                    )
                })?
            }
        };
        if atoms.is_empty() {
            return Err(ReactionError::Invalid(
                "motion group must contain at least one atom".to_owned(),
            ));
        }
        let progress = time(&atoms[0]);
        if !(0.0..=1.0).contains(&progress) {
            return Err(ReactionError::Invalid(
                "motion progress must be between 0 and 1".to_owned(),
            ));
        }
        for id in atoms {
            let Some(&index) = atom_indices.get(id) else {
                return Err(ReactionError::Invalid(format!(
                    "motion refers to unknown atom {id}"
                )));
            };
            let std::collections::btree_map::Entry::Vacant(pose) = positions.entry(index) else {
                return Err(ReactionError::Invalid(format!(
                    "atom {id} occurs more than once in step motions"
                )));
            };
            let atom = &frame.atoms[index];
            let path = AtomPath::for_motion(motion, atom.position);
            path.validate(&frame.canvas, id)?;
            let position = path.position_at(progress);
            check_canvas_position(position, &frame.canvas, id)?;
            let mark_offsets = match path {
                AtomPath::Rotation { degrees, .. } => {
                    let rotation = Rotation::new(degrees * progress);
                    atom.marks
                        .iter()
                        .map(|mark| rotation.apply(mark.offset))
                        .collect()
                }
                AtomPath::Curve { .. } => Vec::new(),
            };
            for offset in &mark_offsets {
                check_finite(*offset, id)?;
            }
            pose.insert((position, mark_offsets));
        }
    }
    for (index, (position, mark_offsets)) in positions {
        let atom = &mut frame.atoms[index];
        atom.position = position;
        for (mark, offset) in atom.marks.iter_mut().zip(mark_offsets) {
            mark.offset = offset;
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum AtomPath {
    Curve {
        from: Point,
        to: Point,
        control: Option<Point>,
    },
    Rotation {
        from: Point,
        center: Point,
        degrees: f64,
    },
}

impl AtomPath {
    fn for_motion(motion: &Motion, from: Point) -> Self {
        match *motion {
            Motion::MoveAtom { to, control, .. } => Self::Curve { from, to, control },
            Motion::TranslateGroup { by, control, .. } => Self::Curve {
                from,
                to: add(from, by),
                control: control.map(|offset| add(from, offset)),
            },
            Motion::RotateGroup {
                center, degrees, ..
            } => Self::Rotation {
                from,
                center,
                degrees,
            },
        }
    }

    fn position_at(self, progress: f64) -> Point {
        match self {
            Self::Curve { from, to, control } => match (progress, control) {
                (0.0, _) => from,
                (1.0, _) => to,
                (_, Some(control)) => interpolate(
                    interpolate(from, control, progress),
                    interpolate(control, to, progress),
                    progress,
                ),
                (_, None) => interpolate(from, to, progress),
            },
            Self::Rotation {
                from,
                center,
                degrees,
            } => {
                let angle = (degrees * progress) % 360.0;
                if angle == 0.0 {
                    return from;
                }
                let offset = Point {
                    x: from.x - center.x,
                    y: from.y - center.y,
                };
                add(center, Rotation::new(angle).apply(offset))
            }
        }
    }

    fn validate(self, canvas: &ReactionCanvas, id: &AtomId) -> Result<(), ReactionError> {
        match self {
            Self::Curve { from, to, control } => {
                check_canvas_position(from, canvas, id)?;
                check_canvas_position(to, canvas, id)?;
                if let Some(control) = control {
                    check_finite(control, id)?;
                    let extrema = [
                        quadratic_extremum(from.x, control.x, to.x),
                        quadratic_extremum(from.y, control.y, to.y),
                    ];
                    for progress in extrema.into_iter().flatten() {
                        check_canvas_position(self.position_at(progress), canvas, id)?;
                    }
                }
            }
            Self::Rotation {
                from,
                center,
                degrees,
            } => {
                check_canvas_position(from, canvas, id)?;
                check_finite(center, id)?;
                if !degrees.is_finite() {
                    return Err(ReactionError::Invalid(format!(
                        "rotation angle for atom {id} must be finite"
                    )));
                }
                check_canvas_position(self.position_at(1.0), canvas, id)?;
                check_rotation_extrema(from, center, degrees, canvas, id)?;
            }
        }
        Ok(())
    }
}

fn quadratic_extremum(from: f64, control: f64, to: f64) -> Option<f64> {
    let scale = from.abs().max(control.abs()).max(to.abs()).max(1.0);
    let first = control / scale - from / scale;
    let second = to / scale - control / scale;
    let progress = first / (first - second);
    (progress > 0.0 && progress < 1.0).then_some(progress)
}

fn check_rotation_extrema(
    from: Point,
    center: Point,
    degrees: f64,
    canvas: &ReactionCanvas,
    id: &AtomId,
) -> Result<(), ReactionError> {
    let delta_x = from.x - center.x;
    let delta_y = from.y - center.y;
    let radius = delta_x.hypot(delta_y);
    let start_angle = delta_y.atan2(delta_x);
    let sweep = degrees.abs().to_radians();
    let direction = degrees.signum();
    for (angle, offset) in [
        (0.0, Point { x: radius, y: 0.0 }),
        (FRAC_PI_2, Point { x: 0.0, y: radius }),
        (PI, Point { x: -radius, y: 0.0 }),
        (-FRAC_PI_2, Point { x: 0.0, y: -radius }),
    ] {
        let distance = ((angle - start_angle) * direction).rem_euclid(TAU);
        if distance < sweep {
            check_canvas_position(add(center, offset), canvas, id)?;
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct Rotation {
    sin: f64,
    cos: f64,
}

impl Rotation {
    fn new(degrees: f64) -> Self {
        let (sin, cos) = match degrees % 360.0 {
            0.0 => (0.0, 1.0),
            90.0 | -270.0 => (1.0, 0.0),
            180.0 | -180.0 => (0.0, -1.0),
            270.0 | -90.0 => (-1.0, 0.0),
            angle => angle.to_radians().sin_cos(),
        };
        Self { sin, cos }
    }

    fn apply(self, offset: Point) -> Point {
        Point {
            x: self.cos.mul_add(offset.x, -self.sin * offset.y),
            y: self.sin.mul_add(offset.x, self.cos * offset.y),
        }
    }
}

fn interpolate(from: Point, to: Point, progress: f64) -> Point {
    let remaining = 1.0 - progress;
    Point {
        x: remaining * from.x + progress * to.x,
        y: remaining * from.y + progress * to.y,
    }
}

fn add(point: Point, offset: Point) -> Point {
    Point {
        x: point.x + offset.x,
        y: point.y + offset.y,
    }
}

fn check_finite(point: Point, id: &AtomId) -> Result<(), ReactionError> {
    if !point.x.is_finite() || !point.y.is_finite() {
        return Err(ReactionError::Invalid(format!(
            "geometry for atom {id} must have finite coordinates"
        )));
    }
    Ok(())
}

pub(super) fn check_canvas_position(
    point: Point,
    canvas: &ReactionCanvas,
    id: &AtomId,
) -> Result<(), ReactionError> {
    check_finite(point, id)?;
    if !(0.0..=f64::from(canvas.width)).contains(&point.x)
        || !(0.0..=f64::from(canvas.height)).contains(&point.y)
    {
        return Err(ReactionError::Invalid(format!(
            "atom {id} at ({}, {}) is outside the {} x {} canvas",
            point.x, point.y, canvas.width, canvas.height
        )));
    }
    Ok(())
}
