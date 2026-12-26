//! TinySkia sink and PNG encoding for glyph-bond raster diagnostics.

use crate::draw_stream_v1::{
    DrawEllipseV1, DrawLineCapV1, DrawMetadataV1, DrawPathCommandV1, DrawPathV1, DrawRectV1,
    DrawSinkV1, DrawStyleV1,
};
use crate::{BatchSpace, RenderPaintV3, RenderPoint, RenderViewportV1};

use super::{
    GLYPH_BOND_RASTER_SCALE, GlyphBondRasterError, GlyphBondRasterLayer, MAX_RASTER_PIXELS,
};

pub(super) fn encode_png(pixmap: &tiny_skia::Pixmap) -> Result<Vec<u8>, GlyphBondRasterError> {
    let mut rgba = Vec::new();
    rgba.try_reserve(pixmap.data().len())
        .map_err(|_| GlyphBondRasterError::RasterAllocationFailed)?;
    for pixel in pixmap.pixels() {
        let color = pixel.demultiply();
        rgba.extend_from_slice(&[color.red(), color.green(), color.blue(), color.alpha()]);
    }
    let mut output = Vec::new();
    let mut encoder = png::Encoder::new(&mut output, pixmap.width(), pixmap.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|error| GlyphBondRasterError::Png(error.to_string()))?;
    writer
        .write_image_data(&rgba)
        .map_err(|error| GlyphBondRasterError::Png(error.to_string()))?;
    drop(writer);
    Ok(output)
}

pub(super) struct RasterSink {
    pixmap: tiny_skia::Pixmap,
    page_transform: tiny_skia::Transform,
    translations: Vec<(f64, f64)>,
    current_translation: (f64, f64),
}

impl RasterSink {
    pub(super) fn new(viewport: RenderViewportV1) -> Result<Self, GlyphBondRasterError> {
        let width = raster_dimension(viewport.width())?;
        let height = raster_dimension(viewport.height())?;
        let required = u64::from(width) * u64::from(height);
        if required > MAX_RASTER_PIXELS {
            return Err(GlyphBondRasterError::RasterAllocationLimit {
                required,
                limit: MAX_RASTER_PIXELS,
            });
        }
        let pixmap = tiny_skia::Pixmap::new(width, height)
            .ok_or(GlyphBondRasterError::RasterAllocationFailed)?;
        let scale = f64::from(GLYPH_BOND_RASTER_SCALE);
        let page_transform = transform(
            scale,
            0.0,
            0.0,
            scale,
            -viewport.x() * scale,
            -viewport.y() * scale,
        )?;
        Ok(Self {
            pixmap,
            page_transform,
            translations: Vec::new(),
            current_translation: (0.0, 0.0),
        })
    }

    pub(super) fn into_layer(self) -> GlyphBondRasterLayer {
        GlyphBondRasterLayer {
            pixmap: self.pixmap,
        }
    }

    fn current_transform(&self) -> Result<tiny_skia::Transform, GlyphBondRasterError> {
        let (x, y) = self.current_translation;
        Ok(self
            .page_transform
            .pre_concat(transform(1.0, 0.0, 0.0, 1.0, x, y)?))
    }

    fn path(&self, path: &DrawPathV1) -> Result<tiny_skia::Path, GlyphBondRasterError> {
        let mut builder = tiny_skia::PathBuilder::new();
        for command in &path.commands {
            match *command {
                DrawPathCommandV1::MoveTo(point) => {
                    builder.move_to(f32_value(point.x())?, f32_value(point.y())?)
                }
                DrawPathCommandV1::LineTo(point) => {
                    builder.line_to(f32_value(point.x())?, f32_value(point.y())?)
                }
                DrawPathCommandV1::QuadraticTo { control, end } => builder.quad_to(
                    f32_value(control.x())?,
                    f32_value(control.y())?,
                    f32_value(end.x())?,
                    f32_value(end.y())?,
                ),
                DrawPathCommandV1::CubicTo {
                    control_1,
                    control_2,
                    end,
                } => builder.cubic_to(
                    f32_value(control_1.x())?,
                    f32_value(control_1.y())?,
                    f32_value(control_2.x())?,
                    f32_value(control_2.y())?,
                    f32_value(end.x())?,
                    f32_value(end.y())?,
                ),
                DrawPathCommandV1::Close => builder.close(),
            }
        }
        builder
            .finish()
            .ok_or(GlyphBondRasterError::NonFiniteGeometry)
    }

    fn draw_style(
        &mut self,
        path: &tiny_skia::Path,
        style: DrawStyleV1<'_>,
        transform: tiny_skia::Transform,
    ) -> Result<(), GlyphBondRasterError> {
        if style.fill.is_some() {
            self.pixmap.fill_path(
                path,
                &mask_paint(),
                tiny_skia::FillRule::EvenOdd,
                transform,
                None,
            );
        }
        if let Some(stroke) = style.stroke {
            let stroke = tiny_skia::Stroke {
                width: f32_value(stroke.width.get())?,
                miter_limit: f32_value(stroke.miter_limit)?,
                line_cap: match stroke.line_cap {
                    DrawLineCapV1::Butt => tiny_skia::LineCap::Butt,
                    DrawLineCapV1::Round => tiny_skia::LineCap::Round,
                },
                line_join: tiny_skia::LineJoin::Miter,
                dash: None,
            };
            self.pixmap
                .stroke_path(path, &mask_paint(), &stroke, transform, None);
        }
        Ok(())
    }
}

impl DrawSinkV1 for RasterSink {
    type Error = GlyphBondRasterError;

    fn begin_page(&mut self, _: RenderViewportV1) -> Result<(), Self::Error> {
        Ok(())
    }
    fn begin_root(
        &mut self,
        _: u32,
        _: &ferrum_document_projection::DocumentObjectIdV1,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn end_root(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
    fn begin_molecule_batch(&mut self, _: u32, _: BatchSpace) -> Result<(), Self::Error> {
        Ok(())
    }
    fn end_molecule_batch(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
    fn begin_document_text(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
    fn end_document_text(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
    fn begin_text_operation(&mut self, _: i32, _: &RenderPaintV3) -> Result<(), Self::Error> {
        Ok(())
    }
    fn end_text_operation(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    fn save(&mut self) -> Result<(), Self::Error> {
        self.translations.push(self.current_translation);
        Ok(())
    }

    fn concat_translate(&mut self, anchor: RenderPoint) -> Result<(), Self::Error> {
        self.current_translation.0 += anchor.x();
        self.current_translation.1 += anchor.y();
        if !self.current_translation.0.is_finite() || !self.current_translation.1.is_finite() {
            return Err(GlyphBondRasterError::NonFiniteGeometry);
        }
        Ok(())
    }

    fn restore(&mut self) -> Result<(), Self::Error> {
        self.current_translation = self
            .translations
            .pop()
            .ok_or(GlyphBondRasterError::NonFiniteGeometry)?;
        Ok(())
    }

    fn fill_rect(
        &mut self,
        rect: DrawRectV1,
        _: &RenderPaintV3,
        _: DrawMetadataV1,
    ) -> Result<(), Self::Error> {
        let rect = tiny_skia::Rect::from_xywh(
            f32_value(rect.origin.x())?,
            f32_value(rect.origin.y())?,
            f32_value(rect.width.get())?,
            f32_value(rect.height.get())?,
        )
        .ok_or(GlyphBondRasterError::NonFiniteGeometry)?;
        self.pixmap
            .fill_rect(rect, &mask_paint(), self.current_transform()?, None);
        Ok(())
    }

    fn draw_path(
        &mut self,
        path: &DrawPathV1,
        style: DrawStyleV1<'_>,
        _: DrawMetadataV1,
    ) -> Result<(), Self::Error> {
        let path = self.path(path)?;
        self.draw_style(&path, style, self.current_transform()?)
    }

    fn draw_ellipse(
        &mut self,
        ellipse: DrawEllipseV1,
        style: DrawStyleV1<'_>,
        _: DrawMetadataV1,
    ) -> Result<(), Self::Error> {
        let mut builder = tiny_skia::PathBuilder::new();
        let rect = tiny_skia::Rect::from_xywh(
            f32_value(ellipse.center.x() - ellipse.radius_x.get())?,
            f32_value(ellipse.center.y() - ellipse.radius_y.get())?,
            f32_value(ellipse.radius_x.get() * 2.0)?,
            f32_value(ellipse.radius_y.get() * 2.0)?,
        )
        .ok_or(GlyphBondRasterError::NonFiniteGeometry)?;
        builder.push_oval(rect);
        let path = builder
            .finish()
            .ok_or(GlyphBondRasterError::NonFiniteGeometry)?;
        let rotation = tiny_skia::Transform::from_rotate_at(
            f32_value(ellipse.rotation_degrees)?,
            f32_value(ellipse.center.x())?,
            f32_value(ellipse.center.y())?,
        );
        self.draw_style(&path, style, self.current_transform()?.pre_concat(rotation))
    }

    fn finish_page(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
}

fn raster_dimension(extent: f64) -> Result<u32, GlyphBondRasterError> {
    let pixels = extent * f64::from(GLYPH_BOND_RASTER_SCALE);
    if !pixels.is_finite() || pixels <= 0.0 || pixels.ceil() > f64::from(u32::MAX) {
        return Err(GlyphBondRasterError::RasterDimensionsUnsupported);
    }
    Ok(pixels.ceil() as u32)
}

fn transform(
    sx: f64,
    kx: f64,
    ky: f64,
    sy: f64,
    tx: f64,
    ty: f64,
) -> Result<tiny_skia::Transform, GlyphBondRasterError> {
    Ok(tiny_skia::Transform::from_row(
        f32_value(sx)?,
        f32_value(ky)?,
        f32_value(kx)?,
        f32_value(sy)?,
        f32_value(tx)?,
        f32_value(ty)?,
    ))
}

fn f32_value(value: f64) -> Result<f32, GlyphBondRasterError> {
    let converted = value as f32;
    if converted.is_finite() && (value == 0.0 || converted != 0.0) {
        Ok(converted)
    } else {
        Err(GlyphBondRasterError::NonFiniteGeometry)
    }
}
fn mask_paint() -> tiny_skia::Paint<'static> {
    tiny_skia::Paint {
        shader: tiny_skia::Shader::SolidColor(tiny_skia::Color::from_rgba8(0, 0, 0, 255)),
        blend_mode: tiny_skia::BlendMode::SourceOver,
        anti_alias: true,
        colorspace: tiny_skia::ColorSpace::Linear,
        force_hq_pipeline: false,
    }
}
