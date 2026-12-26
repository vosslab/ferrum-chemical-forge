//! Scene highlights aligned to the issued native atom labels and bond lines.

use crate::{
    BondRenderOpV1, DocumentVectorOpV1, MoleculeRenderPlanV4, PathCommandV1, PositiveFinite,
    RenderBatchContentV4, RenderError, RenderPaintV3, RenderPoint, StrokeV1,
};

use super::{ReactionScene, ReactionSceneError, ReactionSceneHighlight};

pub(super) fn lower_highlights(
    scene: &ReactionScene,
    plan: &MoleculeRenderPlanV4,
    scale: f64,
) -> Result<Vec<DocumentVectorOpV1>, ReactionSceneError> {
    let mut operations = Vec::new();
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
            for op in bond.operations() {
                let BondRenderOpV1::Line(line) = op else {
                    return Err(RenderError::InvalidRequest(
                        "normal reaction bond highlight requires issued bond lines".to_owned(),
                    )
                    .into());
                };
                let stroke = StrokeV1::new(
                    RenderPaintV3::authored_rgb24(color.clone()),
                    PositiveFinite::new(line.width().get() + 12.0 * scale)?,
                );
                operations.push(DocumentVectorOpV1::path(
                    vec![
                        PathCommandV1::MoveTo(line.start()),
                        PathCommandV1::LineTo(line.end()),
                    ],
                    Some(stroke),
                    None,
                )?);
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
