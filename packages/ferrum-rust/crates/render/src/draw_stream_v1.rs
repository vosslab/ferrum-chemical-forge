//! Private borrowed lowering stream shared by renderer backends.
//!
//! This module owns interpretation of the validated document plan. Sinks only
//! serialize or paint the already selected geometry and explicit V1 profiles.

use std::convert::Infallible;

use thiserror::Error;

use crate::{
    BatchSpace, PositiveFinite, RenderPaintV3, RenderPoint, RenderTarget, RenderViewportV1,
    VectorFillRuleV1, VectorStrokeLineJoinV1,
};

#[path = "draw_stream_document_v1.rs"]
mod document;
#[path = "draw_stream_text_v1.rs"]
mod text;
#[path = "draw_stream_vector_v1.rs"]
mod vector;

pub(crate) use self::document::{
    lower_document_plan_to_sink_v1, lower_document_render_composite_to_sink_v1,
    lower_molecule_plan_to_sink_v1,
};
#[cfg(any(test, feature = "glyph_bond_raster_test_support"))]
pub(crate) use self::text::lower_atom_label_core_run_to_sink_v1;
pub(crate) use self::text::{entity_label_outline_face, lower_text, scoped_translate};
pub(crate) use self::vector::{direct_command, direct_path};

pub(crate) trait DrawSinkV1 {
    type Error;

    fn begin_page(&mut self, page: RenderViewportV1) -> Result<(), Self::Error>;
    fn begin_root(
        &mut self,
        paint_order: u32,
        document_object_id: &ferrum_document_projection::DocumentObjectIdV1,
    ) -> Result<(), Self::Error>;
    fn begin_root_with_kind(
        &mut self,
        paint_order: u32,
        document_object_id: &ferrum_document_projection::DocumentObjectIdV1,
        _: DrawRootKindV1,
    ) -> Result<(), Self::Error> {
        self.begin_root(paint_order, document_object_id)
    }
    fn end_root(&mut self) -> Result<(), Self::Error>;
    fn begin_molecule_batch(
        &mut self,
        paint_order: u32,
        space: BatchSpace,
    ) -> Result<(), Self::Error>;
    fn begin_molecule_target_group(
        &mut self,
        target: &RenderTarget,
        paint_order: u32,
        space: BatchSpace,
    ) -> Result<(), Self::Error> {
        let _ = target;
        self.begin_molecule_batch(paint_order, space)
    }
    fn end_molecule_batch(&mut self) -> Result<(), Self::Error>;
    fn begin_direct_target_group(&mut self, _: u32) -> Result<(), Self::Error> {
        Ok(())
    }
    fn end_direct_target_group(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
    fn begin_document_text(&mut self) -> Result<(), Self::Error>;
    fn end_document_text(&mut self) -> Result<(), Self::Error>;
    fn begin_text_operation(&mut self, z: i32, paint: &RenderPaintV3) -> Result<(), Self::Error>;
    fn end_text_operation(&mut self) -> Result<(), Self::Error>;
    fn save(&mut self) -> Result<(), Self::Error>;
    fn concat_translate(&mut self, anchor: RenderPoint) -> Result<(), Self::Error>;
    fn restore(&mut self) -> Result<(), Self::Error>;
    fn fill_rect(
        &mut self,
        rect: DrawRectV1,
        paint: &RenderPaintV3,
        metadata: DrawMetadataV1,
    ) -> Result<(), Self::Error>;
    fn draw_path(
        &mut self,
        path: &DrawPathV1,
        style: DrawStyleV1<'_>,
        metadata: DrawMetadataV1,
    ) -> Result<(), Self::Error>;
    fn draw_ellipse(
        &mut self,
        ellipse: DrawEllipseV1,
        style: DrawStyleV1<'_>,
        metadata: DrawMetadataV1,
    ) -> Result<(), Self::Error>;
    fn finish_page(&mut self) -> Result<(), Self::Error>;
}

/// Private source context issued only by document-plan lowering.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DrawRootKindV1 {
    Molecule,
    Text,
    Vector,
}

/// A finite rectangle whose extent is positive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DrawRectV1 {
    pub(crate) origin: RenderPoint,
    pub(crate) width: PositiveFinite,
    pub(crate) height: PositiveFinite,
}

/// One stream ellipse, including the molecule grammar's explicit rotation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DrawEllipseV1 {
    pub(crate) center: RenderPoint,
    pub(crate) radius_x: PositiveFinite,
    pub(crate) radius_y: PositiveFinite,
    pub(crate) rotation_degrees: f64,
}

/// One path command after text outline coordinates become scene coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum DrawPathCommandV1 {
    MoveTo(RenderPoint),
    LineTo(RenderPoint),
    QuadraticTo {
        control: RenderPoint,
        end: RenderPoint,
    },
    CubicTo {
        control_1: RenderPoint,
        control_2: RenderPoint,
        end: RenderPoint,
    },
    Close,
}

/// Borrowed commands for one immediately consumed path.
#[derive(Debug, PartialEq)]
pub(crate) struct DrawPathV1 {
    pub(crate) commands: Vec<DrawPathCommandV1>,
}

/// The complete V1 stroke profile; no sink obtains a toolkit default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DrawStrokeV1<'a> {
    pub(crate) paint: &'a RenderPaintV3,
    pub(crate) width: PositiveFinite,
    pub(crate) line_cap: DrawLineCapV1,
    pub(crate) line_join: VectorStrokeLineJoinV1,
    pub(crate) miter_limit: f64,
}

/// Private sink cap profile; public document-vector V1 stays butt-only.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DrawLineCapV1 {
    Butt,
    Round,
}

impl DrawLineCapV1 {
    pub(crate) const fn svg_keyword(self) -> &'static str {
        match self {
            Self::Butt => "butt",
            Self::Round => "round",
        }
    }
}

/// Explicit fill/stroke semantics for one primitive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DrawStyleV1<'a> {
    pub(crate) fill: Option<&'a RenderPaintV3>,
    pub(crate) stroke: Option<DrawStrokeV1<'a>>,
    pub(crate) fill_rule: Option<VectorFillRuleV1>,
}

/// SVG-only diagnostic tags retained without becoming a public DTO.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DrawMetadataV1 {
    MoleculeLine { z: i32 },
    MoleculePath { z: i32 },
    MoleculeMask { z: i32 },
    MoleculeEllipse { z: i32 },
    MoleculeText { z: i32 },
    DocumentTextBackground,
    DocumentVectorPath,
    DocumentVectorEllipse,
    DirectGlycosidicOrdinary,
    DirectGlycosidicQ1,
    DirectGlycosidicW1,
}

/// Typed failures before a sink publishes an owned artifact.
#[derive(Debug, Error)]
pub(crate) enum DrawStreamErrorV1<E> {
    #[error("could not allocate private draw geometry")]
    ResourceExhausted,
    #[error("derived render geometry is not finite")]
    NonFiniteGeometry,
    #[error("could not parse verified Atkinson Hyperlegible Next outline face: {0}")]
    Font(String),
    #[error("required Atkinson Hyperlegible Next glyph {glyph_index} has no usable outline")]
    MissingGlyphOutline { glyph_index: u32 },
    #[error("checked composite no longer matches its retained document plan")]
    #[cfg_attr(not(test), allow(dead_code))]
    InvalidComposite,
    #[error("draw sink refused the operation")]
    Sink(#[source] E),
}

/// Lower the bounded direct Haworth profile without widening the public V1 grammar.
pub(crate) use crate::direct_draw_stream_v1::lower_direct_glycosidic_haworth_plan_to_sink_v1;

impl DrawSinkV1 for () {
    type Error = Infallible;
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
        Ok(())
    }
    fn concat_translate(&mut self, _: RenderPoint) -> Result<(), Self::Error> {
        Ok(())
    }
    fn restore(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
    fn fill_rect(
        &mut self,
        _: DrawRectV1,
        _: &RenderPaintV3,
        _: DrawMetadataV1,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn draw_path(
        &mut self,
        _: &DrawPathV1,
        _: DrawStyleV1<'_>,
        _: DrawMetadataV1,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn draw_ellipse(
        &mut self,
        _: DrawEllipseV1,
        _: DrawStyleV1<'_>,
        _: DrawMetadataV1,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn finish_page(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
}
