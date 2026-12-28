//! Clip resolved mechanism arrows around issued atom-label ink.

use ferrum_document_projection::{ArrowHeadShapeV1, Point3V1};

use crate::presentation::vector::lower_curved_terminal_arrow;
use crate::{
    DocumentVectorOpV1, GlyphBounds, MoleculeRenderPlanV4, PositiveFinite, RenderBatchContentV4,
    RenderError, RenderPaintV3, RenderPoint, StrokeV1, VerifiedMoleculeLabelGlyphMetrics,
};

use super::{ReactionSceneArrow, ReactionSceneError};

pub(super) fn lower_arrows(
    arrows: &[ReactionSceneArrow],
    molecule: &MoleculeRenderPlanV4,
    metrics: &VerifiedMoleculeLabelGlyphMetrics,
    label_size: f64,
) -> Result<Vec<DocumentVectorOpV1>, ReactionSceneError> {
    if arrows.is_empty() {
        return Ok(Vec::new());
    }
    let stroke_width = PositiveFinite::new(0.0625 * label_size)?;
    let head_shape =
        ArrowHeadShapeV1::new(0.3 * label_size, 0.375 * label_size, 0.125 * label_size)
            .ok_or_else(|| {
                RenderError::InvalidRequest("reaction arrowhead scale is invalid".to_owned())
            })?;
    let ink = label_ink(
        molecule,
        metrics,
        stroke_width.get() / 2.0 + 0.05 * label_size,
    )?;
    let mut operations = Vec::new();
    for (index, arrow) in arrows.iter().enumerate() {
        let geometry_error = |reason| ReactionSceneError::ArrowGeometry { index, reason };
        let curve = Quadratic::new(arrow.start, arrow.control, arrow.end);
        let clipped = curve
            .clip(&ink, head_shape.total_length())
            .map_err(geometry_error)?;
        let stroke = StrokeV1::new(
            RenderPaintV3::authored_rgb24(arrow.color.clone()),
            stroke_width,
        );
        let [start, control, end] = clipped.points().map_err(geometry_error)?;
        let root = lower_curved_terminal_arrow(&stroke, start, control, end, head_shape)
            .map_err(|error| geometry_error(error.to_string()))?;
        operations.extend_from_slice(root.operations());
    }
    Ok(operations)
}

fn label_ink(
    molecule: &MoleculeRenderPlanV4,
    metrics: &VerifiedMoleculeLabelGlyphMetrics,
    clearance: f64,
) -> Result<Vec<GlyphBounds>, RenderError> {
    let mut rectangles = Vec::new();
    for batch in molecule.batches() {
        let RenderBatchContentV4::Atom(atom) = batch.content() else {
            continue;
        };
        let anchor = atom.atom_local_anchor();
        let text = atom.label().text();
        let metrics = metrics.for_face(text.face())?;
        for run in text.runs() {
            let ink = metrics.run_ink_bounds_at(text.origin(), text.size(), run)?;
            rectangles.push(GlyphBounds::new(
                anchor.x() + ink.min_x() - clearance,
                anchor.y() + ink.min_y() - clearance,
                anchor.x() + ink.max_x() + clearance,
                anchor.y() + ink.max_y() + clearance,
            )?);
        }
    }
    Ok(rectangles)
}

#[derive(Clone, Copy)]
struct Quadratic {
    x: [f64; 3],
    y: [f64; 3],
}

impl Quadratic {
    fn new(start: RenderPoint, control: RenderPoint, end: RenderPoint) -> Self {
        Self {
            x: [start.x(), control.x(), end.x()],
            y: [start.y(), control.y(), end.y()],
        }
    }

    fn clip(self, ink: &[GlyphBounds], minimum_span: f64) -> Result<Self, String> {
        let mut intervals = Vec::new();
        for bounds in ink {
            self.ink_intervals(*bounds, &mut intervals);
        }
        intervals.sort_by(|first, second| first[0].total_cmp(&second[0]));
        let mut start: f64 = 0.0;
        for [entry, exit] in &intervals {
            if *entry > start {
                break;
            }
            start = start.max(*exit);
        }
        let mut end: f64 = 1.0;
        for [entry, exit] in intervals.iter().rev() {
            if *exit >= end {
                end = end.min(*entry);
            }
        }
        let clipped = Self {
            x: subcurve_axis(self.x, start, end),
            y: subcurve_axis(self.y, start, end),
        };
        let span = (clipped.x[2] - clipped.x[0]).hypot(clipped.y[2] - clipped.y[0]);
        if start >= end || span < minimum_span || !span.is_finite() {
            return Err("insufficient visible span for an electron-pair arrowhead".to_owned());
        }
        if intervals
            .into_iter()
            .any(|[entry, exit]| entry < end && exit > start)
        {
            return Err("arrow shaft intersects atom-label ink between its attachments".to_owned());
        }
        Ok(clipped)
    }

    fn ink_intervals(self, bounds: GlyphBounds, intervals: &mut Vec<[f64; 2]>) {
        let mut boundaries = vec![0.0, 1.0];
        for edge in [bounds.min_x(), bounds.max_x()] {
            append_edge_crossings(self.x, edge, &mut boundaries);
        }
        for edge in [bounds.min_y(), bounds.max_y()] {
            append_edge_crossings(self.y, edge, &mut boundaries);
        }
        boundaries.sort_by(f64::total_cmp);
        boundaries.dedup();
        for pair in boundaries.windows(2) {
            let middle = f64::midpoint(pair[0], pair[1]);
            let x = evaluate_axis(self.x, middle);
            let y = evaluate_axis(self.y, middle);
            if (bounds.min_x()..bounds.max_x()).contains(&x)
                && (bounds.min_y()..bounds.max_y()).contains(&y)
            {
                intervals.push([pair[0], pair[1]]);
            }
        }
    }

    fn points(self) -> Result<[Point3V1; 3], String> {
        let point = |index: usize| {
            Point3V1::new(self.x[index], self.y[index], 0.0).map_err(|error| error.to_string())
        };
        Ok([point(0)?, point(1)?, point(2)?])
    }
}

fn append_edge_crossings(axis: [f64; 3], edge: f64, boundaries: &mut Vec<f64>) {
    let [start, control, end] = axis;
    let a = (end - control) - (control - start);
    let b = 2.0 * (control - start);
    let c = start - edge;
    let discriminant = b.mul_add(b, -4.0 * a * c);
    let mut append = |parameter: f64| {
        if parameter > 0.0 && parameter < 1.0 {
            boundaries.push(parameter);
        }
    };
    if a == 0.0 {
        append(-c / b);
    } else if discriminant >= 0.0 {
        // Use the larger-magnitude numerator first to avoid cancellation.
        let product = -0.5 * (b + discriminant.sqrt().copysign(b));
        append(product / a);
        append(c / product);
    }
}

fn subcurve_axis(axis: [f64; 3], start: f64, end: f64) -> [f64; 3] {
    let [first, control, last] = axis;
    let before = lerp(first, control, start);
    let after = lerp(control, last, start);
    let new_start = lerp(before, after, start);
    let new_control = new_start + (end - start) * (after - before);
    [new_start, new_control, evaluate_axis(axis, end)]
}

fn evaluate_axis([start, control, end]: [f64; 3], parameter: f64) -> f64 {
    lerp(
        lerp(start, control, parameter),
        lerp(control, end, parameter),
        parameter,
    )
}

fn lerp(start: f64, end: f64, parameter: f64) -> f64 {
    start * (1.0 - parameter) + end * parameter
}
