//! Neutral, label-clipped geometry for declared Haworth front bonds.

use crate::bond_style::BondStyle;
use crate::{
    BondAttachmentAxisV1, PathOpV3, PositiveFinite, RenderBatchV4, RenderDisplayLayerV1,
    RenderError, RenderIssueKind, RenderOp, RenderPaintV3, RenderPoint, RenderTarget,
    ScenePathCommandV3, ScenePathStrokeV3, VectorStrokeLineCapV1,
};

const FRONT_PAD_RATIO: f64 = 0.35;
const OVERLAP_RATIO: f64 = 0.25;
const CUBIC_ARC_LIMIT: f64 = std::f64::consts::FRAC_PI_2;

/// Lower one already label-clipped declared Haworth front edge.
pub(crate) fn haworth_front_operations(
    style: BondStyle,
    tip: RenderPoint,
    base: RenderPoint,
    stroke_width: PositiveFinite,
    wedge_width: PositiveFinite,
    paint: RenderPaintV3,
) -> Result<Vec<RenderOp>, RenderIssueKind> {
    match style {
        BondStyle::HaworthFrontStroke => {
            let [start, end] = padded_haworth_q([tip, base], wedge_width).map_err(path_issue)?;
            let path = PathOpV3::new(
                vec![
                    ScenePathCommandV3::MoveTo(start),
                    ScenePathCommandV3::LineTo(end),
                ],
                Some(
                    ScenePathStrokeV3::new(paint, wedge_width)
                        .with_line_cap(VectorStrokeLineCapV1::Round),
                ),
                None,
                10,
            )
            .map_err(path_issue)?;
            Ok(vec![RenderOp::Path(path)])
        }
        BondStyle::HaworthFrontWedge => {
            let base = extended_haworth_wedge_base(tip, base, wedge_width).map_err(path_issue)?;
            let commands =
                rounded_haworth_wedge(tip, base, stroke_width, wedge_width).map_err(path_issue)?;
            let path = PathOpV3::new(commands, None, Some(paint), 10).map_err(path_issue)?;
            Ok(vec![RenderOp::Path(path)])
        }
        _ => Err(RenderIssueKind::UnrenderableTarget {
            reason: "declared Haworth front geometry requires q1 or w1".to_owned(),
        }),
    }
}

/// Build exact V3 operations for a detached, source-owned Haworth front preview.
///
/// The normal committed pipeline calls the same geometry after label clipping.
pub fn build_haworth_front_preview_ops(
    style: BondStyle,
    tip: RenderPoint,
    base: RenderPoint,
    stroke_width: PositiveFinite,
    wedge_width: PositiveFinite,
    paint: RenderPaintV3,
) -> Result<Vec<RenderOp>, crate::RenderError> {
    haworth_front_operations(style, tip, base, stroke_width, wedge_width, paint).map_err(|issue| {
        crate::RenderError::InvalidRequest(format!("Haworth preview is invalid: {issue:?}"))
    })
}

/// Complete source facts for one already label-clipped Haworth front edge.
pub(crate) struct HaworthFrontBondInput {
    pub(crate) target: RenderTarget,
    pub(crate) paint_order: u32,
    pub(crate) attachment_axis: BondAttachmentAxisV1,
    pub(crate) style: BondStyle,
    pub(crate) tip: RenderPoint,
    pub(crate) base: RenderPoint,
    pub(crate) stroke_width: PositiveFinite,
    pub(crate) wedge_width: PositiveFinite,
    pub(crate) paint: RenderPaintV3,
}

/// Build the complete source-tiered batch for one already label-clipped front edge.
pub(crate) fn build_haworth_front_batch(
    input: HaworthFrontBondInput,
) -> Result<RenderBatchV4, RenderIssueKind> {
    let HaworthFrontBondInput {
        target,
        paint_order,
        attachment_axis,
        style,
        tip,
        base,
        stroke_width,
        wedge_width,
        paint,
    } = input;
    let layer = match style {
        BondStyle::HaworthFrontStroke => RenderDisplayLayerV1::HaworthFrontStroke,
        BondStyle::HaworthFrontWedge => RenderDisplayLayerV1::HaworthFrontWedge,
        _ => {
            return Err(RenderIssueKind::UnrenderableTarget {
                reason: "declared Haworth front batch requires q1 or w1".to_owned(),
            });
        }
    };
    let operations = haworth_front_operations(style, tip, base, stroke_width, wedge_width, paint)?;
    Ok(RenderBatchV4::bond_target(
        target,
        paint_order,
        crate::BondRenderBatchV1::from_render_operations(attachment_axis, operations).map_err(
            |error| RenderIssueKind::UnrenderableTarget {
                reason: error.to_string(),
            },
        )?,
    )
    .with_display_layer(layer))
}

/// Extend one front-wedge base so the filled shoulder joins the q1 ink.
pub(crate) fn extended_haworth_wedge_base(
    tip: RenderPoint,
    base: RenderPoint,
    width: PositiveFinite,
) -> Result<RenderPoint, RenderError> {
    let (x, y, _) = unit(tip, base)?;
    shifted(
        base,
        x * OVERLAP_RATIO * width.get(),
        y * OVERLAP_RATIO * width.get(),
    )
}

/// Move a q1 centerline so its round cap produces the approved 0.35w ink extension.
pub(crate) fn padded_haworth_q(
    points: [RenderPoint; 2],
    width: PositiveFinite,
) -> Result<[RenderPoint; 2], RenderError> {
    let (x, y, _) = unit(points[0], points[1])?;
    let extension = FRONT_PAD_RATIO * width.get() - width.get() / 2.0;
    Ok([
        shifted(points[0], -x * extension, -y * extension)?,
        shifted(points[1], x * extension, y * extension)?,
    ])
}

/// Construct one finite-width shoulder with independently rounded base corners.
pub(crate) fn rounded_haworth_wedge(
    tip: RenderPoint,
    base: RenderPoint,
    narrow: PositiveFinite,
    wide: PositiveFinite,
) -> Result<Vec<ScenePathCommandV3>, RenderError> {
    let (x, y, _) = unit(tip, base)?;
    let (perpendicular_x, perpendicular_y) = (-y, x);
    let narrow_half = narrow.get() / 2.0;
    let wide_half = wide.get() / 2.0;
    let narrow_left = shifted(
        tip,
        perpendicular_x * narrow_half,
        perpendicular_y * narrow_half,
    )?;
    let narrow_right = shifted(
        tip,
        -perpendicular_x * narrow_half,
        -perpendicular_y * narrow_half,
    )?;
    let wide_left = shifted(
        base,
        perpendicular_x * wide_half,
        perpendicular_y * wide_half,
    )?;
    let wide_right = shifted(
        base,
        -perpendicular_x * wide_half,
        -perpendicular_y * wide_half,
    )?;
    let requested_radius = wide.get() * 0.25;
    let base_limit = wide.get() / 2.0;
    let left_side = normalized(wide_left, narrow_left)?;
    let base_direction = normalized(wide_left, wide_right)?;
    let right_side = normalized(wide_right, narrow_right)?;
    let left_limit = base_limit.min(distance(wide_left, narrow_left)?);
    let right_limit = base_limit.min(distance(wide_right, narrow_right)?);
    let radius = requested_radius
        .min(base_limit)
        .min(max_corner_radius(
            angle_between(left_side, base_direction)?,
            left_limit,
        )?)
        .min(max_corner_radius(
            angle_between((-base_direction.0, -base_direction.1), right_side)?,
            right_limit,
        )?);
    if !radius.is_finite() || radius <= 0.0 {
        return Err(RenderError::InvalidRequest(
            "Haworth front wedge has no usable corner radius".to_owned(),
        ));
    }
    let left = fillet(wide_left, left_side, base_direction, radius)?;
    let right = fillet(
        wide_right,
        (-base_direction.0, -base_direction.1),
        right_side,
        radius,
    )?;
    let mut commands = vec![
        ScenePathCommandV3::MoveTo(narrow_left),
        ScenePathCommandV3::LineTo(left.0),
    ];
    append_arc(&mut commands, left.2, left.0, left.1, left.3, left.4)?;
    commands.push(ScenePathCommandV3::LineTo(right.0));
    append_arc(&mut commands, right.2, right.0, right.1, right.3, right.4)?;
    commands.push(ScenePathCommandV3::LineTo(narrow_right));
    commands.push(ScenePathCommandV3::Close);
    Ok(commands)
}

fn unit(tip: RenderPoint, base: RenderPoint) -> Result<(f64, f64, f64), RenderError> {
    let dx = base.x() - tip.x();
    let dy = base.y() - tip.y();
    let length = (dx * dx + dy * dy).sqrt();
    if !length.is_finite() || length <= 0.0 {
        return Err(RenderError::InvalidRequest(
            "Haworth front endpoints must form a finite nonzero segment".to_owned(),
        ));
    }
    Ok((dx / length, dy / length, length))
}

fn shifted(point: RenderPoint, x: f64, y: f64) -> Result<RenderPoint, RenderError> {
    RenderPoint::new(point.x() + x, point.y() + y)
}

fn normalized(first: RenderPoint, second: RenderPoint) -> Result<(f64, f64), RenderError> {
    let (x, y, _) = unit(first, second)?;
    Ok((x, y))
}

fn distance(first: RenderPoint, second: RenderPoint) -> Result<f64, RenderError> {
    Ok(unit(first, second)?.2)
}

fn angle_between(first: (f64, f64), second: (f64, f64)) -> Result<f64, RenderError> {
    let angle = (first.0 * second.0 + first.1 * second.1)
        .clamp(-1.0, 1.0)
        .acos();
    angle.is_finite().then_some(angle).ok_or_else(|| {
        RenderError::InvalidRequest("Haworth front wedge has an invalid corner angle".to_owned())
    })
}

fn max_corner_radius(angle: f64, edge_limit: f64) -> Result<f64, RenderError> {
    if angle <= 0.0 {
        return Ok(0.0);
    }
    let tangent = (angle / 2.0).tan();
    let radius = if tangent <= 0.0 {
        0.0
    } else {
        edge_limit * tangent
    };
    radius.is_finite().then_some(radius).ok_or_else(|| {
        RenderError::InvalidRequest("Haworth front wedge has an invalid corner radius".to_owned())
    })
}

fn fillet(
    corner: RenderPoint,
    first_direction: (f64, f64),
    second_direction: (f64, f64),
    radius: f64,
) -> Result<(RenderPoint, RenderPoint, RenderPoint, f64, f64), RenderError> {
    let angle = (first_direction.0 * second_direction.0 + first_direction.1 * second_direction.1)
        .clamp(-1.0, 1.0)
        .acos();
    let offset = radius / (angle / 2.0).tan();
    let bisector = normalized_pair(
        first_direction.0 + second_direction.0,
        first_direction.1 + second_direction.1,
    )?;
    let center = shifted(
        corner,
        bisector.0 * radius / (angle / 2.0).sin(),
        bisector.1 * radius / (angle / 2.0).sin(),
    )?;
    let first = shifted(
        corner,
        first_direction.0 * offset,
        first_direction.1 * offset,
    )?;
    let second = shifted(
        corner,
        second_direction.0 * offset,
        second_direction.1 * offset,
    )?;
    let start_angle = (first.y() - center.y()).atan2(first.x() - center.x());
    let end_angle = (second.y() - center.y()).atan2(second.x() - center.x());
    Ok((
        first,
        second,
        center,
        radius,
        start_angle + normalized_angle(end_angle - start_angle),
    ))
}

fn normalized_pair(x: f64, y: f64) -> Result<(f64, f64), RenderError> {
    let length = x.hypot(y);
    if !length.is_finite() || length <= 0.0 {
        return Err(RenderError::InvalidRequest(
            "Haworth front wedge has invalid corner geometry".to_owned(),
        ));
    }
    Ok((x / length, y / length))
}

fn normalized_angle(mut angle: f64) -> f64 {
    while angle <= -std::f64::consts::PI {
        angle += std::f64::consts::TAU;
    }
    while angle > std::f64::consts::PI {
        angle -= std::f64::consts::TAU;
    }
    angle
}

fn append_arc(
    commands: &mut Vec<ScenePathCommandV3>,
    center: RenderPoint,
    start: RenderPoint,
    end: RenderPoint,
    radius: f64,
    end_angle: f64,
) -> Result<(), RenderError> {
    let start_angle = (start.y() - center.y()).atan2(start.x() - center.x());
    let delta = normalized_angle(end_angle - start_angle);
    let pieces = (delta.abs() / CUBIC_ARC_LIMIT).ceil().max(1.0) as usize;
    commands
        .try_reserve(pieces)
        .map_err(|_| RenderError::ResourceExhausted)?;
    for index in 0..pieces {
        let first = start_angle + delta * index as f64 / pieces as f64;
        let second = start_angle + delta * (index + 1) as f64 / pieces as f64;
        let kappa = 4.0 / 3.0 * ((second - first) / 4.0).tan();
        let control_1 = RenderPoint::new(
            center.x() + radius * (first.cos() - kappa * first.sin()),
            center.y() + radius * (first.sin() + kappa * first.cos()),
        )?;
        let control_2 = RenderPoint::new(
            center.x() + radius * (second.cos() + kappa * second.sin()),
            center.y() + radius * (second.sin() - kappa * second.cos()),
        )?;
        let end = if index + 1 == pieces {
            end
        } else {
            RenderPoint::new(
                center.x() + radius * second.cos(),
                center.y() + radius * second.sin(),
            )?
        };
        commands.push(ScenePathCommandV3::CubicTo {
            control_1,
            control_2,
            end,
        });
    }
    Ok(())
}

fn path_issue(error: crate::RenderError) -> RenderIssueKind {
    RenderIssueKind::UnrenderableTarget {
        reason: format!("Haworth front path is not renderable: {error}"),
    }
}
