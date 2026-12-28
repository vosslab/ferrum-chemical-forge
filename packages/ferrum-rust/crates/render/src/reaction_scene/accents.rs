//! Short-lived bond accents in a local coordinate system aligned to the bond.

mod helix;
mod lightning;
mod tnt;

use super::{
    ReactionAccent, ReactionBlast, ReactionScene, ReactionSceneError, ReactionSceneHighlight,
};
use crate::{
    DocumentVectorOpV1, MoleculeRenderPlanV4, PathCommandV1, RenderBatchContentV4, RenderError,
    RenderPaintV3, RenderPoint, Rgb24,
};

pub(super) fn lower(
    scene: &ReactionScene,
    plan: &MoleculeRenderPlanV4,
) -> Result<Vec<DocumentVectorOpV1>, ReactionSceneError> {
    let position = |id: &str| {
        scene
            .atoms
            .iter()
            .find(|atom| atom.id == id)
            .map(|atom| atom.position)
            .ok_or_else(|| {
                ReactionSceneError::InvalidScene(format!("unknown bond accent atom {id}"))
            })
    };
    let background = [0..2, 2..4, 4..6].map(|range| {
        u8::from_str_radix(&scene.background.as_str()[range], 16)
            .expect("validated RGB background has hexadecimal channels")
    });
    let mut operations = Vec::new();
    for highlight in &scene.highlights {
        let ReactionSceneHighlight::Accent {
            first,
            second,
            phase,
            intensity,
            blast,
        } = highlight
        else {
            continue;
        };
        let progress = match *phase {
            ReactionAccent::Burst(t) | ReactionAccent::Gather(t) | ReactionAccent::Snap(t) => t,
        };
        if !(0.0..=1.0).contains(&progress) || !(0.0..=1.0).contains(intensity) {
            return super::invalid_scene(
                "bond accent progress and intensity must be in 0..=1".into(),
            );
        }
        let a = position(first)?;
        let b = position(second)?;
        let dx = b.x() - a.x();
        let dy = b.y() - a.y();
        let length = dx.hypot(dy);
        let center = ((a.x() + b.x()) * 0.5, (a.y() + b.y()) * 0.5);
        if length == 0.0 || *intensity == 0.0 {
            continue;
        }
        let axis = (dx / length, dy / length);
        let (along, across, bounds) = if *blast == ReactionBlast::Burst {
            let radius = compact_radius(scene, plan, center, axis, length, *phase, *intensity);
            if radius < 1.0 {
                continue;
            }
            (radius, radius, None)
        } else {
            let (along, across) = match phase {
                ReactionAccent::Burst(_) => {
                    let radius = 4.5 * scene.label_size * intensity;
                    (radius, radius)
                }
                ReactionAccent::Gather(_) => {
                    let width = (4.2 * scene.label_size).min(0.46 * length) * intensity.sqrt();
                    (width, 2.2 * scene.label_size * intensity.sqrt())
                }
                ReactionAccent::Snap(_) => {
                    let radius = 2.1 * scene.label_size * intensity;
                    (radius, radius)
                }
            };
            (
                along,
                across,
                Some(AccentBounds {
                    canvas: [f64::from(scene.width), f64::from(scene.height)],
                    molecule: plan,
                    label_padding: 0.05 * scene.label_size,
                }),
            )
        };
        let mut brush = Brush {
            operations: &mut operations,
            center,
            along: (along * axis.0, along * axis.1),
            across: (across * axis.0, across * axis.1),
            bounds,
            // Keep the compact helix's existing white-based palette.
            fade_background: if *blast == ReactionBlast::Burst {
                [255; 3]
            } else {
                background
            },
        };
        match (*phase, *blast) {
            (ReactionAccent::Burst(t), ReactionBlast::Burst) => brush.burst(t)?,
            (ReactionAccent::Burst(t), ReactionBlast::Lightning) => {
                brush.lightning(t, *intensity)?
            }
            (ReactionAccent::Burst(t), ReactionBlast::Tnt) => brush.tnt(t, *intensity)?,
            (ReactionAccent::Gather(t), ReactionBlast::Burst) => brush.gather(t, *intensity)?,
            (ReactionAccent::Snap(t), ReactionBlast::Burst) => brush.snap(t)?,
            (ReactionAccent::Gather(t), _) => brush.bright_gather(t, *intensity)?,
            (ReactionAccent::Snap(t), _) => brush.bright_snap(t, *intensity)?,
        }
    }
    Ok(operations)
}

fn compact_radius(
    scene: &ReactionScene,
    plan: &MoleculeRenderPlanV4,
    (x, y): (f64, f64),
    axis: (f64, f64),
    length: f64,
    phase: ReactionAccent,
    intensity: f64,
) -> f64 {
    // The helix spans the gap, while the burst and glint fan across it.
    // All three silhouettes fit inside the local unit disk.
    let winding = matches!(phase, ReactionAccent::Gather(_));
    let margin = x
        .min(y)
        .min(f64::from(scene.width) - x)
        .min(f64::from(scene.height) - y);
    let mut radius = if winding {
        (3.9 * scene.label_size).min(0.43 * length).min(margin) * intensity.sqrt()
    } else {
        (1.7 * scene.label_size).min(0.56 * length).min(margin) * intensity
    };
    if radius < 1.0 {
        return radius;
    }
    // Fit the whole flight to the measured label boxes so a ray never appears
    // inside a letter's counter, where it could be mistaken for an electron.
    for batch in plan.batches() {
        let RenderBatchContentV4::Atom(atom) = batch.content() else {
            continue;
        };
        let bounds = atom.label().full_ink_bounds();
        let local_x = x - atom.atom_local_anchor().x();
        let local_y = y - atom.atom_local_anchor().y();
        let nx = local_x - local_x.clamp(bounds.min_x(), bounds.max_x());
        let ny = local_y - local_y.clamp(bounds.min_y(), bounds.max_y());
        let distance = nx.hypot(ny);
        let clearance = distance - 0.05 * scene.label_size;
        if clearance <= 0.0 {
            return 0.0;
        }
        if clearance < radius {
            // Project the disk and its tighter strip onto the box normal.
            let along = (nx * axis.0 + ny * axis.1).abs();
            let across = (nx * axis.1 - ny * axis.0).abs();
            let extent = if winding {
                along + 0.52 * across
            } else {
                0.52 * along + across
            };
            let reach = (extent / distance).min(1.0);
            radius = radius.min(clearance / reach);
        }
    }
    radius
}

struct Brush<'a> {
    operations: &'a mut Vec<DocumentVectorOpV1>,
    center: (f64, f64),
    along: (f64, f64),
    across: (f64, f64),
    bounds: Option<AccentBounds<'a>>,
    fade_background: [u8; 3],
}

struct AccentBounds<'a> {
    canvas: [f64; 2],
    molecule: &'a MoleculeRenderPlanV4,
    label_padding: f64,
}

impl Brush<'_> {
    fn tint(&self, rgb: [u8; 3], strength: f64) -> String {
        // Native vector paints are opaque, so bake the fade into their RGB channels.
        let [r, g, b] = std::array::from_fn(|index| {
            let background = f64::from(self.fade_background[index]);
            (background - strength * (background - f64::from(rgb[index]))).round() as u8
        });
        format!("{r:02x}{g:02x}{b:02x}")
    }

    fn polygon(
        &mut self,
        color: &str,
        size: f64,
        points: &[(f64, f64)],
    ) -> Result<(), RenderError> {
        if size <= 0.0 {
            return Ok(());
        }

        self.paint_polygon(color, self.project(size, points))
    }

    fn detail_polygon(
        &mut self,
        color: &str,
        size: f64,
        points: &[(f64, f64)],
    ) -> Result<(), RenderError> {
        if size <= 0.0 || points.is_empty() {
            return Ok(());
        }
        let points = self.project(size, points);
        if self
            .bounds
            .as_ref()
            .is_some_and(|bounds| bounds.overlaps_label(&points))
        {
            return Ok(());
        }
        self.paint_polygon(color, points)
    }

    fn project(&self, size: f64, points: &[(f64, f64)]) -> Vec<[f64; 2]> {
        points
            .iter()
            .map(|&(u, v)| {
                [
                    self.center.0 + size * (u * self.along.0 - v * self.across.1),
                    self.center.1 + size * (u * self.along.1 + v * self.across.0),
                ]
            })
            .collect()
    }

    fn paint_polygon(&mut self, color: &str, mut points: Vec<[f64; 2]>) -> Result<(), RenderError> {
        if let Some(bounds) = &self.bounds {
            points = clip_to_canvas(points, bounds.canvas);
        }
        if points.len() < 3 {
            return Ok(());
        }
        let mut path = Vec::with_capacity(points.len() + 1);
        for [x, y] in points {
            let point = RenderPoint::new(x, y)?;
            path.push(if path.is_empty() {
                PathCommandV1::MoveTo(point)
            } else {
                PathCommandV1::LineTo(point)
            });
        }
        path.push(PathCommandV1::Close);
        let fill = RenderPaintV3::authored_rgb24(Rgb24::new(color)?);
        self.operations
            .push(DocumentVectorOpV1::path(path, None, Some(fill))?);
        Ok(())
    }

    fn burst(&mut self, t: f64) -> Result<(), RenderError> {
        // A broken silhouette reads differently from the symmetric contact flash.
        const FLARE: &[(f64, f64)] = &[
            (-0.45, -0.16),
            (-0.18, -0.17),
            (-0.29, -0.58),
            (-0.07, -0.29),
            (0.06, -0.74),
            (0.11, -0.23),
            (0.39, -0.42),
            (0.22, -0.07),
            (0.48, 0.07),
            (0.19, 0.14),
            (0.30, 0.56),
            (0.06, 0.27),
            (-0.07, 0.69),
            (-0.13, 0.22),
            (-0.43, 0.38),
            (-0.24, 0.04),
        ];
        let size = if t < 0.22 {
            0.62 + 0.38 * t / 0.22
        } else {
            1.0 - (t - 0.22) / 0.49
        };
        // Draw behind the bright core. The tips outrun the flash, then the
        // tails catch up and the rays vanish.
        let travel = 1.0 - (1.0 - t).powi(3);
        for (u, v, color) in [
            (-0.49, -0.63, "e2161d"),
            (-0.13, -0.98, "ff5e08"),
            (0.47, -0.68, "e2161d"),
            (0.51, 0.53, "ff5e08"),
            (0.16, 0.96, "e2161d"),
            (-0.48, 0.71, "ff5e08"),
        ] {
            let tip = 0.55 + 0.45 * travel;
            let base = tip - 0.38 * (1.0 - t);
            let width = 0.064 * (1.0 - t);
            self.polygon(
                color,
                1.0,
                &[
                    (u * base, v * base),
                    (u * tip - v * width, v * tip + u * width),
                    (u * tip + v * width, v * tip - u * width),
                ],
            )?;
        }
        self.polygon("e2161d", size, FLARE)?;
        self.polygon("ff5e08", size * 0.78, FLARE)?;
        self.polygon("ffe658", size * 0.45, FLARE)
    }

    fn snap(&mut self, t: f64) -> Result<(), RenderError> {
        const GLINT: &[(f64, f64)] = &[
            (0.0, -0.91),
            (0.085, -0.15),
            (0.46, 0.0),
            (0.085, 0.15),
            (0.0, 0.91),
            (-0.085, 0.15),
            (-0.46, 0.0),
            (-0.085, -0.15),
        ];
        let size = 0.62 * (1.0 - t);
        self.polygon("0758d6", size, GLINT)?;
        self.polygon("54deff", size * 0.73, GLINT)?;
        self.polygon("ffffff", size * 0.43, GLINT)?;
        for side in [-1.0, 1.0] {
            let x = side * (0.21 + 0.19 * t);
            let y = -side * (0.31 + 0.26 * t);
            let r = 0.055 * (1.0 - t);
            self.polygon(
                "078cff",
                1.0,
                &[(x - r, y), (x, y - 2.2 * r), (x + r, y), (x, y + 2.2 * r)],
            )?;
        }
        Ok(())
    }
}

impl AccentBounds<'_> {
    fn overlaps_label(&self, points: &[[f64; 2]]) -> bool {
        let [mut left, mut top] = points[0];
        let [mut right, mut bottom] = points[0];
        for &[x, y] in &points[1..] {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x);
            bottom = bottom.max(y);
        }
        self.molecule.batches().iter().any(|batch| {
            let RenderBatchContentV4::Atom(atom) = batch.content() else {
                return false;
            };
            let anchor = atom.atom_local_anchor();
            let label = atom.label().full_ink_bounds();
            let pad = self.label_padding;
            right >= anchor.x() + label.min_x() - pad
                && left <= anchor.x() + label.max_x() + pad
                && bottom >= anchor.y() + label.min_y() - pad
                && top <= anchor.y() + label.max_y() + pad
        })
    }
}

fn clip_to_canvas(mut points: Vec<[f64; 2]>, [width, height]: [f64; 2]) -> Vec<[f64; 2]> {
    // Intersect each crossing edge with the canvas. Moving off-canvas
    // vertices inward independently would bend the silhouettes of long bolts.
    for (axis, boundary, keep_above) in [
        (0, 0.0, true),
        (0, width, false),
        (1, 0.0, true),
        (1, height, false),
    ] {
        let inside = |point: [f64; 2]| {
            if keep_above {
                point[axis] >= boundary
            } else {
                point[axis] <= boundary
            }
        };
        if points.iter().copied().all(inside) {
            continue;
        }
        let other_axis = 1 - axis;
        let mut clipped = Vec::with_capacity(points.len() + 2);
        let mut previous = points[points.len() - 1];
        for current in points {
            if inside(current) != inside(previous) {
                let progress = (boundary - previous[axis]) / (current[axis] - previous[axis]);
                let mut intersection = current;
                intersection[axis] = boundary;
                intersection[other_axis] =
                    previous[other_axis] + progress * (current[other_axis] - previous[other_axis]);
                // Roundoff can move an intersection across an earlier clipping edge.
                if axis == 1 {
                    intersection[0] = intersection[0].clamp(0.0, width);
                }
                clipped.push(intersection);
            }
            if inside(current) {
                clipped.push(current);
            }
            previous = current;
        }
        points = clipped;
    }
    points
}
