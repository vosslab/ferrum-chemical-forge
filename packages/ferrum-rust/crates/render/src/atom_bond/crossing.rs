//! Open transparent gaps under bridge bonds on the final clipped strokes.

use std::collections::BTreeMap;
use std::ops::Range;

use super::bond::BondRenderTarget;
use crate::{
    BondRenderBatchV1, BondRenderOpV1, BondStyle, LineOp, PathOpV3, RenderBatchContentV4,
    RenderBatchV4, RenderError, RenderPoint, ScenePathCommandV3, ScenePathStrokeV3,
};

struct Stroke<'a> {
    batch: usize,
    operation: usize,
    bond: &'a BondRenderTarget,
    line: &'a LineOp,
}

impl Stroke<'_> {
    fn left(&self) -> (f64, f64) {
        let a = self.line.start();
        let b = self.line.end();
        let first = (a.x(), a.y());
        let second = (b.x(), b.y());
        if first < second { first } else { second }
    }

    fn shares_atom(&self, other: &Self) -> bool {
        let (a, b) = self.bond.endpoints();
        let (c, d) = other.bond.endpoints();
        a == c || a == d || b == c || b == d
    }
}

/// Keep multiple bonds continuous. For two singles, the leftmost stroke
/// passes over the other regardless of source order or endpoint direction.
pub(super) fn separate_crossings(
    bonds: &mut [(&BondRenderTarget, RenderBatchV4)],
) -> Result<(), RenderError> {
    let mut strokes = Vec::new();
    for (batch, (bond, item)) in bonds.iter().enumerate() {
        if !matches!(
            bond.style,
            BondStyle::NormalSingle | BondStyle::Double | BondStyle::Triple
        ) {
            continue;
        }
        let RenderBatchContentV4::Bond(content) = item.content() else {
            continue;
        };
        for (operation, op) in content.operations().iter().enumerate() {
            if let BondRenderOpV1::Line(line) = op {
                strokes.push(Stroke {
                    batch,
                    operation,
                    bond,
                    line,
                });
            }
        }
    }
    strokes.sort_by(|a, b| {
        a.left()
            .partial_cmp(&b.left())
            .expect("render points have finite coordinates")
    });

    let mut cuts = BTreeMap::<(usize, usize), Vec<Range<f64>>>::new();
    for (i, first) in strokes.iter().enumerate() {
        let right = first.line.start().x().max(first.line.end().x());
        for second in &strokes[i + 1..] {
            if second.left().0 > right {
                break;
            }
            let (under, over) = if second.bond.style == BondStyle::NormalSingle {
                (second, first)
            } else {
                (first, second)
            };
            if under.bond.style == BondStyle::NormalSingle
                && !under.shares_atom(over)
                && let Some(gap) = crossing_gap(under.line, over.line)
            {
                cuts.entry((under.batch, under.operation))
                    .or_default()
                    .push(gap);
            }
        }
    }
    for ((index, operation), gaps) in cuts {
        let batch = &mut bonds[index].1;
        let RenderBatchContentV4::Bond(content) = batch.content() else {
            unreachable!("only bond batches contribute strokes")
        };
        let mut operations = content.operations().to_vec();
        let BondRenderOpV1::Line(line) = &operations[operation] else {
            unreachable!("each cut addresses one straight stroke")
        };
        operations[operation] = BondRenderOpV1::Path(separated_path(line, gaps)?);
        let ink = BondRenderBatchV1::new(content.attachment_axis(), operations)?;
        *batch = batch.with_bond_content(ink)?;
    }
    Ok(())
}

/// Return the missing interval along the lower stroke. Use perpendicular
/// clearance so oblique crossings have the same air gap as right angles.
fn crossing_gap(under: &LineOp, over: &LineOp) -> Option<Range<f64>> {
    let (a, b) = (under.start(), under.end());
    let (c, d) = (over.start(), over.end());
    let (ux, uy) = (b.x() - a.x(), b.y() - a.y());
    let (vx, vy) = (d.x() - c.x(), d.y() - c.y());
    let (dx, dy) = (c.x() - a.x(), c.y() - a.y());
    let determinant = ux * vy - uy * vx;
    if determinant == 0.0 {
        return None;
    }
    let t = (dx * vy - dy * vx) / determinant;
    let u = (dx * uy - dy * ux) / determinant;
    if !(t > 0.0 && t < 1.0 && u > 0.0 && u < 1.0) {
        return None;
    }
    // Allow for both round edges and leave 1.5 stroke widths of air.
    // A single pixel of air can still connect diagonals at drawing scale.
    let stroke = (under.width().get() + over.width().get()) / 2.0;
    let radius = (stroke + 1.5 * stroke) * vx.hypot(vy) / determinant.abs();
    let gap = t - radius..t + radius;
    let tip = under.width().get() / ux.hypot(uy);
    (gap.start > tip && gap.end < 1.0 - tip).then_some(gap)
}

/// Multiple lanes can cut touching intervals. Emit only the remaining
/// pieces, retaining the two glyph-facing tips, paint, caps and z order.
fn separated_path(line: &LineOp, mut gaps: Vec<Range<f64>>) -> Result<PathOpV3, RenderError> {
    let start = line.start();
    let end = line.end();
    let (dx, dy) = (end.x() - start.x(), end.y() - start.y());
    let at = |t: f64| RenderPoint::new(start.x() + dx * t, start.y() + dy * t);
    let min_piece = line.width().get() / dx.hypot(dy);
    gaps.sort_by(|a, b| a.start.total_cmp(&b.start));
    let mut commands = vec![ScenePathCommandV3::MoveTo(start)];
    let mut cursor: f64 = 0.0;
    for gap in gaps {
        if cursor == 0.0 || gap.start - cursor > min_piece {
            if cursor > 0.0 {
                commands.push(ScenePathCommandV3::MoveTo(at(cursor)?));
            }
            commands.push(ScenePathCommandV3::LineTo(at(gap.start)?));
        }
        cursor = cursor.max(gap.end);
    }
    commands.push(ScenePathCommandV3::MoveTo(at(cursor)?));
    commands.push(ScenePathCommandV3::LineTo(end));
    let stroke =
        ScenePathStrokeV3::new(line.paint().clone(), line.width()).with_line_cap(line.line_cap());
    PathOpV3::new(commands, Some(stroke), None, line.z())
}
