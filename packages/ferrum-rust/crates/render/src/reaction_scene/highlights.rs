//! Scene highlights aligned to the issued native atom labels and bond lines.

use crate::{
    BondRenderOpV1, DocumentVectorOpV1, MoleculeRenderPlanV4, PathCommandV1, PositiveFinite,
    RenderBatchContentV4, RenderError, RenderPaintV3, RenderPoint, ScenePathCommandV3, StrokeV1,
};

use super::{ReactionScene, ReactionSceneError, ReactionSceneHighlight};

pub(super) fn lower_highlights(
    scene: &ReactionScene,
    plan: &MoleculeRenderPlanV4,
) -> Result<Vec<DocumentVectorOpV1>, ReactionSceneError> {
    let label_size = scene.label_size;
    let mut operations = Vec::new();
    for highlight in &scene.highlights {
        let ReactionSceneHighlight::Region {
            atom_id,
            offsets,
            color,
        } = highlight
        else {
            continue;
        };
        if !(3..=32).contains(&offsets.len()) {
            return super::invalid_scene("highlight region needs 3 to 32 vertices".into());
        }
        let anchor = scene
            .atoms
            .iter()
            .find(|atom| atom.id == *atom_id)
            .ok_or_else(|| {
                ReactionSceneError::InvalidScene(format!("unknown region anchor {atom_id}"))
            })?;
        let mut path = Vec::with_capacity(offsets.len() + 1);
        for &[dx, dy] in offsets {
            let point = RenderPoint::new(
                anchor.position.x() + f64::from(dx),
                anchor.position.y() + f64::from(dy),
            )?;
            if !(0.0..=f64::from(scene.width)).contains(&point.x())
                || !(0.0..=f64::from(scene.height)).contains(&point.y())
            {
                return super::invalid_scene(format!(
                    "highlight region at {atom_id} leaves the canvas"
                ));
            }
            path.push(if path.is_empty() {
                PathCommandV1::MoveTo(point)
            } else {
                PathCommandV1::LineTo(point)
            });
        }
        path.push(PathCommandV1::Close);
        operations.push(DocumentVectorOpV1::path(
            path,
            None,
            Some(RenderPaintV3::authored_rgb24(color.clone())),
        )?);
    }
    operations.extend(super::accents::lower(scene, plan)?);
    for highlight in &scene.highlights {
        if let ReactionSceneHighlight::Bond {
            first,
            second,
            color,
        } = highlight
        {
            let index = scene
                .bonds
                .iter()
                .position(|bond| {
                    (bond.first == *first && bond.second == *second)
                        || (bond.first == *second && bond.second == *first)
                })
                .ok_or_else(|| {
                    ReactionSceneError::InvalidScene(format!(
                        "highlight refers to unknown bond {first}--{second}"
                    ))
                })?;
            let Some(batch) = plan
                .batches()
                .iter()
                .find(|batch| batch.paint_order() == index as u32)
            else {
                continue;
            };
            let RenderBatchContentV4::Bond(bond) = batch.content() else {
                return Err(RenderError::InvalidRequest(
                    "highlighted reaction bond has no native bond batch".to_owned(),
                )
                .into());
            };
            let paint = RenderPaintV3::authored_rgb24(color.clone());
            for operation in bond.operations() {
                match operation {
                    BondRenderOpV1::Line(line) => {
                        operations.push(highlight_line(
                            line.start(),
                            line.end(),
                            line.width(),
                            paint.clone(),
                            label_size,
                        )?);
                    }
                    BondRenderOpV1::Path(path) => {
                        operations.push(highlight_path(path, paint.clone(), label_size)?);
                    }
                    BondRenderOpV1::DoubleBondCarrierMark(_) => {}
                }
            }
        }
    }
    for highlight in &scene.highlights {
        if let ReactionSceneHighlight::Atom { atom_id, color } = highlight {
            let index = scene
                .atoms
                .iter()
                .position(|atom| atom.id == *atom_id)
                .ok_or_else(|| {
                    ReactionSceneError::InvalidScene(format!(
                        "highlight refers to unknown atom {atom_id}"
                    ))
                })?;
            let source = &scene.atoms[index];
            let paint = RenderPaintV3::authored_rgb24(color.clone());
            if source.skeletal {
                let half_size = 0.5 * label_size;
                operations.push(highlight_rectangle(
                    source.position,
                    half_size,
                    half_size,
                    label_size,
                    paint,
                )?);
                continue;
            }
            let atom_order = scene.bonds.len() + index;
            let Some(batch) = plan
                .batches()
                .iter()
                .find(|batch| batch.paint_order() == atom_order as u32)
            else {
                return Err(RenderError::InvalidRequest(
                    "reaction atom has no native label batch".to_owned(),
                )
                .into());
            };
            let RenderBatchContentV4::Atom(atom) = batch.content() else {
                return Err(RenderError::InvalidRequest(
                    "highlighted reaction atom has no native label batch".to_owned(),
                )
                .into());
            };
            let bounds = atom.label().full_ink_bounds();
            let ink_center = bounds.center()?;
            let center = RenderPoint::new(
                atom.atom_local_anchor().x() + ink_center.x(),
                atom.atom_local_anchor().y() + ink_center.y(),
            )?;
            let padding = 0.2 * label_size;
            operations.push(highlight_rectangle(
                center,
                0.5 * (bounds.max_x() - bounds.min_x()) + padding,
                0.5 * (bounds.max_y() - bounds.min_y()) + padding,
                label_size,
                paint,
            )?);
        }
    }
    Ok(operations)
}

fn highlight_rectangle(
    center: RenderPoint,
    half_width: f64,
    half_height: f64,
    label_size: f64,
    paint: RenderPaintV3,
) -> Result<DocumentVectorOpV1, RenderError> {
    // Keep at least 30% of the short side flat. The diagonal rounds off
    // 20% of the corner span, so capping it at label size keeps the ink covered.
    let span = (0.7 * half_width.min(half_height)).min(label_size);
    let left = center.x() - half_width;
    let right = center.x() + half_width;
    let top = center.y() - half_height;
    let bottom = center.y() + half_height;
    let mut path = Vec::with_capacity(14);
    path.push(PathCommandV1::MoveTo(RenderPoint::new(left + span, top)?));
    for (corner_x, corner_y, tangent_x, tangent_y) in [
        (right, top, 1.0, 0.0),
        (right, bottom, 0.0, 1.0),
        (left, bottom, -1.0, 0.0),
        (left, top, 0.0, -1.0),
    ] {
        let point = |along, across| {
            RenderPoint::new(
                corner_x + span * (along * tangent_x - across * tangent_y),
                corner_y + span * (along * tangent_y + across * tangent_x),
            )
        };
        path.push(PathCommandV1::LineTo(point(-1.0, 0.0)?));
        // Mirrored cubics meet at the diagonal. Two controls on each straight
        // edge give the corner zero curvature where it joins that edge.
        path.push(PathCommandV1::CubicTo {
            control_1: point(-0.65, 0.0)?,
            control_2: point(-0.4, 0.0)?,
            end: point(-0.2, 0.2)?,
        });
        path.push(PathCommandV1::CubicTo {
            control_1: point(0.0, 0.4)?,
            control_2: point(0.0, 0.65)?,
            end: point(0.0, 1.0)?,
        });
    }
    path.push(PathCommandV1::Close);
    DocumentVectorOpV1::path(path, None, Some(paint))
}

fn highlight_line(
    start: RenderPoint,
    end: RenderPoint,
    width: PositiveFinite,
    paint: RenderPaintV3,
    label_size: f64,
) -> Result<DocumentVectorOpV1, RenderError> {
    let stroke = StrokeV1::new(paint, PositiveFinite::new(width.get() + 0.3 * label_size)?);
    DocumentVectorOpV1::path(
        vec![PathCommandV1::MoveTo(start), PathCommandV1::LineTo(end)],
        Some(stroke),
        None,
    )
}

fn highlight_path(
    path: &crate::PathOpV3,
    paint: RenderPaintV3,
    label_size: f64,
) -> Result<DocumentVectorOpV1, RenderError> {
    let commands = path
        .commands()
        .iter()
        .map(|command| match command {
            ScenePathCommandV3::MoveTo(point) => PathCommandV1::MoveTo(*point),
            ScenePathCommandV3::LineTo(point) => PathCommandV1::LineTo(*point),
            ScenePathCommandV3::CubicTo {
                control_1,
                control_2,
                end,
            } => PathCommandV1::CubicTo {
                control_1: *control_1,
                control_2: *control_2,
                end: *end,
            },
            ScenePathCommandV3::Close => PathCommandV1::Close,
        })
        .collect();
    DocumentVectorOpV1::path(
        commands,
        Some(StrokeV1::new(
            paint.clone(),
            PositiveFinite::new(
                path.stroke().map_or(0.0, |stroke| stroke.width().get()) + 0.3 * label_size,
            )?,
        )),
        path.fill().map(|_| paint),
    )
}
