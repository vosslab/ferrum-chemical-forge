//! Scene highlights aligned to the issued native atom labels and bond lines.

use crate::{
    BondRenderOpV1, DocumentVectorOpV1, MoleculeRenderPlanV4, PathCommandV1, PositiveFinite,
    RenderBatchContentV4, RenderError, RenderPaintV3, RenderPoint, ScenePathCommandV3, StrokeV1,
};

use super::{ReactionScene, ReactionSceneError, ReactionSceneHighlight};

pub(super) fn lower_highlights(
    scene: &ReactionScene,
    plan: &MoleculeRenderPlanV4,
    scale: f64,
) -> Result<Vec<DocumentVectorOpV1>, ReactionSceneError> {
    let mut operations = super::accents::lower(scene, plan, scale)?;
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
                            scale,
                        )?);
                    }
                    BondRenderOpV1::Path(path) => {
                        operations.push(highlight_path(path.commands(), paint.clone(), scale)?);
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
            if source.skeletal {
                let radius = PositiveFinite::new(super::BASE_LABEL_SIZE * 0.55 * scale)?;
                operations.push(DocumentVectorOpV1::ellipse(
                    source.position,
                    radius,
                    radius,
                    None,
                    Some(RenderPaintV3::authored_rgb24(color.clone())),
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
            let x_radius =
                PositiveFinite::new((bounds.max_x() - bounds.min_x()) * 0.6 + 9.0 * scale)?;
            let y_radius =
                PositiveFinite::new((bounds.max_y() - bounds.min_y()) * 0.6 + 9.0 * scale)?;
            operations.push(DocumentVectorOpV1::ellipse(
                center,
                x_radius,
                y_radius,
                None,
                Some(RenderPaintV3::authored_rgb24(color.clone())),
            )?);
        }
    }
    Ok(operations)
}

fn highlight_line(
    start: RenderPoint,
    end: RenderPoint,
    width: PositiveFinite,
    paint: RenderPaintV3,
    scale: f64,
) -> Result<DocumentVectorOpV1, RenderError> {
    let stroke = StrokeV1::new(paint, PositiveFinite::new(width.get() + 12.0 * scale)?);
    DocumentVectorOpV1::path(
        vec![PathCommandV1::MoveTo(start), PathCommandV1::LineTo(end)],
        Some(stroke),
        None,
    )
}

fn highlight_path(
    commands: &[ScenePathCommandV3],
    paint: RenderPaintV3,
    scale: f64,
) -> Result<DocumentVectorOpV1, RenderError> {
    let commands = commands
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
            PositiveFinite::new(12.0 * scale)?,
        )),
        Some(paint),
    )
}
