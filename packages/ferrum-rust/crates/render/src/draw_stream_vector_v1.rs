//! Vector paths, paints, and numeric helpers for the private draw stream.

use super::{
    DrawEllipseV1, DrawLineCapV1, DrawMetadataV1, DrawPathCommandV1, DrawPathV1, DrawSinkV1,
    DrawStreamErrorV1, DrawStrokeV1, DrawStyleV1,
};
use crate::direct_glycosidic_haworth::DirectGlycosidicHaworthPathCommandV1;
use crate::{
    DocumentVectorOpV1, DocumentVectorRootV1, PathCommandV1, PositiveFinite, RenderPaintV3,
    RenderPoint, StrokeV1, VectorFillRuleV1, VectorStrokeLineCapV1, VectorStrokeLineJoinV1,
};

pub(crate) fn direct_path<S: DrawSinkV1>(
    sink: &mut S,
    endpoints: [RenderPoint; 2],
    paint: &RenderPaintV3,
    width: PositiveFinite,
    cap: DrawLineCapV1,
    metadata: DrawMetadataV1,
) -> Result<(), DrawStreamErrorV1<S::Error>> {
    let [start, end] = endpoints;
    let mut commands = Vec::new();
    commands
        .try_reserve(2)
        .map_err(|_| DrawStreamErrorV1::ResourceExhausted)?;
    commands.push(DrawPathCommandV1::MoveTo(start));
    commands.push(DrawPathCommandV1::LineTo(end));
    sink.draw_path(
        &DrawPathV1 { commands },
        DrawStyleV1 {
            fill: None,
            stroke: Some(DrawStrokeV1 {
                paint,
                width,
                line_cap: cap,
                line_join: VectorStrokeLineJoinV1::v1(),
                miter_limit: VectorStrokeLineJoinV1::v1().miter_limit(),
            }),
            fill_rule: None,
        },
        metadata,
    )
    .map_err(DrawStreamErrorV1::Sink)
}

pub(crate) fn direct_command(command: DirectGlycosidicHaworthPathCommandV1) -> DrawPathCommandV1 {
    match command {
        DirectGlycosidicHaworthPathCommandV1::MoveTo(point) => DrawPathCommandV1::MoveTo(point),
        DirectGlycosidicHaworthPathCommandV1::LineTo(point) => DrawPathCommandV1::LineTo(point),
        DirectGlycosidicHaworthPathCommandV1::CubicTo {
            control_1,
            control_2,
            end,
        } => DrawPathCommandV1::CubicTo {
            control_1,
            control_2,
            end,
        },
        DirectGlycosidicHaworthPathCommandV1::Close => DrawPathCommandV1::Close,
    }
}

pub(super) fn lower_document_vector<S: DrawSinkV1>(
    vector: &DocumentVectorRootV1,
    sink: &mut S,
) -> Result<(), DrawStreamErrorV1<S::Error>> {
    for operation in vector.operations() {
        match operation {
            DocumentVectorOpV1::Path {
                commands,
                stroke,
                fill,
            } => {
                let path = DrawPathV1 {
                    commands: commands.iter().copied().map(vector_command).collect(),
                };
                sink.draw_path(
                    &path,
                    vector_style(stroke.as_ref(), fill.as_ref(), operation.fill_rule()),
                    DrawMetadataV1::DocumentVectorPath,
                )
                .map_err(DrawStreamErrorV1::Sink)?;
            }
            DocumentVectorOpV1::Ellipse {
                center,
                radius_x,
                radius_y,
                stroke,
                fill,
            } => {
                sink.draw_ellipse(
                    DrawEllipseV1 {
                        center: *center,
                        radius_x: *radius_x,
                        radius_y: *radius_y,
                        rotation_degrees: 0.0,
                    },
                    vector_style(stroke.as_ref(), fill.as_ref(), None),
                    DrawMetadataV1::DocumentVectorEllipse,
                )
                .map_err(DrawStreamErrorV1::Sink)?;
            }
        }
    }
    Ok(())
}

fn vector_command(command: PathCommandV1) -> DrawPathCommandV1 {
    match command {
        PathCommandV1::MoveTo(point) => DrawPathCommandV1::MoveTo(point),
        PathCommandV1::LineTo(point) => DrawPathCommandV1::LineTo(point),
        PathCommandV1::CubicTo {
            control_1,
            control_2,
            end,
        } => DrawPathCommandV1::CubicTo {
            control_1,
            control_2,
            end,
        },
        PathCommandV1::Close => DrawPathCommandV1::Close,
    }
}

fn vector_style<'a>(
    stroke: Option<&'a StrokeV1>,
    fill: Option<&'a RenderPaintV3>,
    fill_rule: Option<VectorFillRuleV1>,
) -> DrawStyleV1<'a> {
    DrawStyleV1 {
        fill,
        stroke: stroke.map(|stroke| DrawStrokeV1 {
            paint: stroke.paint(),
            width: stroke.width(),
            line_cap: match stroke.line_cap() {
                VectorStrokeLineCapV1::Butt => DrawLineCapV1::Butt,
                VectorStrokeLineCapV1::Round => DrawLineCapV1::Round,
            },
            line_join: stroke.line_join(),
            miter_limit: stroke.miter_limit(),
        }),
        fill_rule,
    }
}

pub(super) fn point<E>(x: f64, y: f64) -> Result<RenderPoint, DrawStreamErrorV1<E>> {
    RenderPoint::new(x, y).map_err(|_| DrawStreamErrorV1::NonFiniteGeometry)
}

pub(super) fn add_points<E>(
    first: RenderPoint,
    second: RenderPoint,
) -> Result<RenderPoint, DrawStreamErrorV1<E>> {
    point(first.x() + second.x(), first.y() + second.y())
}

pub(super) fn checked_product<E>(first: f64, second: f64) -> Result<f64, DrawStreamErrorV1<E>> {
    let value = first * second;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(DrawStreamErrorV1::NonFiniteGeometry)
    }
}

pub(super) fn positive_difference<E>(
    maximum: f64,
    minimum: f64,
) -> Result<PositiveFinite, DrawStreamErrorV1<E>> {
    PositiveFinite::new(maximum - minimum).map_err(|_| DrawStreamErrorV1::NonFiniteGeometry)
}
