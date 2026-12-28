//! Short-lived bond accents in a local coordinate system aligned to the bond.

mod helix;

use super::{ReactionAccent, ReactionScene, ReactionSceneError, ReactionSceneHighlight};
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
    let mut operations = Vec::new();
    for highlight in &scene.highlights {
        let ReactionSceneHighlight::Accent {
            first,
            second,
            phase,
            intensity,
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
        let x = (a.x() + b.x()) * 0.5;
        let y = (a.y() + b.y()) * 0.5;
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
            continue;
        }
        let axis = (dx / length, dy / length);
        // A flying ray inside a nearby oxygen can look like an electron mark.
        // Fit the whole flight to the measured label boxes so individual rays
        // never blink in or out as the fragments move.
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
                radius = 0.0;
                break;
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
        if radius < 1.0 {
            continue;
        }
        let mut brush = Brush {
            operations: &mut operations,
            x,
            y,
            along_x: radius * axis.0,
            along_y: radius * axis.1,
        };
        match *phase {
            ReactionAccent::Burst(t) => brush.burst(t)?,
            ReactionAccent::Gather(t) => brush.gather(t, *intensity)?,
            ReactionAccent::Snap(t) => brush.snap(t)?,
        }
    }
    Ok(operations)
}

struct Brush<'a> {
    operations: &'a mut Vec<DocumentVectorOpV1>,
    x: f64,
    y: f64,
    along_x: f64,
    along_y: f64,
}

impl Brush<'_> {
    fn polygon(
        &mut self,
        color: &str,
        size: f64,
        points: &[(f64, f64)],
    ) -> Result<(), RenderError> {
        if size <= 0.0 {
            return Ok(());
        }
        let mut path = Vec::with_capacity(points.len() + 1);
        for &(u, v) in points {
            let point = RenderPoint::new(
                self.x + size * (u * self.along_x - v * self.along_y),
                self.y + size * (u * self.along_y + v * self.along_x),
            )?;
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
            (-0.49, -0.63, "ed5422"),
            (-0.13, -0.98, "ffad00"),
            (0.47, -0.68, "ed5422"),
            (0.51, 0.53, "ffad00"),
            (0.16, 0.96, "ed5422"),
            (-0.48, 0.71, "ffad00"),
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
        self.polygon("dc401c", size, FLARE)?;
        self.polygon("ffbf18", size * 0.78, FLARE)?;
        self.polygon("fff9d9", size * 0.45, FLARE)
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
        self.polygon("0579ae", size, GLINT)?;
        self.polygon("54efed", size * 0.73, GLINT)?;
        self.polygon("ffffff", size * 0.43, GLINT)?;
        for side in [-1.0, 1.0] {
            let x = side * (0.21 + 0.19 * t);
            let y = -side * (0.31 + 0.26 * t);
            let r = 0.055 * (1.0 - t);
            self.polygon(
                "06abbc",
                1.0,
                &[(x - r, y), (x, y - 2.2 * r), (x + r, y), (x, y + 2.2 * r)],
            )?;
        }
        Ok(())
    }
}
