//! Pure-Rust TrueType design metrics for Ferrum's closed Atkinson Hyperlegible Next resource.

use std::sync::Arc;

use ferrum_render_contract::{MoleculeLabelScalarCapability, classify_molecule_label_scalar};
use ttf_parser::{Face, GlyphId};

use crate::molecule_label_font_verification::verify_molecule_label_contract;
use crate::{FerrumFontEnvironment, PositiveFinite, RenderError};

#[path = "verified_molecule_label_layout.rs"]
mod verified_molecule_label_layout;
#[path = "verified_molecule_label_metrics.rs"]
mod verified_molecule_label_metrics;
#[path = "verified_presentation_text_layout.rs"]
mod verified_presentation_text_layout;

/// Exact unhinted Atkinson Hyperlegible Next extents for one fully specified text run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlyphRunMetrics {
    x_bearing: f64,
    y_bearing: f64,
    width: f64,
    height: f64,
    x_advance: f64,
    y_advance: f64,
}
/// Return whether an outline-less placement is the exact supported non-drawing whitespace.
///
/// Presentation layout retains the advance for supported whitespace, but a missing
/// outline is safe to omit only when this exact scalar maps back to the supplied
/// glyph ID. Newlines never reach a presentation glyph run, controls are rejected
/// during layout, and visible scalars must continue to have usable outlines.
pub(crate) fn is_verified_outlineless_whitespace_glyph(
    face: &Face<'_>,
    scalar: char,
    glyph_index: u32,
) -> bool {
    let Ok(glyph_id) = u16::try_from(glyph_index) else {
        return false;
    };
    matches!(
        classify_molecule_label_scalar(scalar),
        Some(MoleculeLabelScalarCapability::WhitespaceAdvanceOnly)
    ) && face.glyph_index(scalar) == Some(GlyphId(glyph_id))
}
impl GlyphRunMetrics {
    /// Return the horizontal bearing from the text origin.
    #[must_use]
    pub const fn x_bearing(self) -> f64 {
        self.x_bearing
    }
    /// Return the vertical bearing from the text origin.
    #[must_use]
    pub const fn y_bearing(self) -> f64 {
        self.y_bearing
    }
    /// Return the exact ink width.
    #[must_use]
    pub const fn width(self) -> f64 {
        self.width
    }
    /// Return the exact ink height.
    #[must_use]
    pub const fn height(self) -> f64 {
        self.height
    }
    /// Return the horizontal pen advance.
    #[must_use]
    pub const fn x_advance(self) -> f64 {
        self.x_advance
    }
    /// Return the vertical pen advance.
    #[must_use]
    pub const fn y_advance(self) -> f64 {
        self.y_advance
    }
}
/// Exact unhinted Atkinson Hyperlegible Next baseline metrics for one font size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontBaselineMetrics {
    ascent: f64,
    descent: f64,
    height: f64,
}
impl FontBaselineMetrics {
    /// Return the exact ascent above the baseline.
    #[must_use]
    pub const fn ascent(self) -> f64 {
        self.ascent
    }
    /// Return the exact descent below the baseline.
    #[must_use]
    pub const fn descent(self) -> f64 {
        self.descent
    }
    /// Return the exact font-line height.
    #[must_use]
    pub const fn height(self) -> f64 {
        self.height
    }
}
/// Pure-Rust exact metrics for the verified, unshaped Atkinson Hyperlegible Next face.
///
/// The verified resource has UPM 1000 and no kerning table. The closed contract
/// permits only a scalar-to-one-glyph mapping; it does not promise shaping,
/// fallback, or font discovery.  Geometry is design metrics multiplied by the
/// requested size and run scale.
#[derive(Debug)]
pub struct VerifiedMoleculeLabelGlyphMetrics {
    data: Arc<[u8]>,
    units_per_em: f64,
    entity: bool,
}

impl VerifiedMoleculeLabelGlyphMetrics {
    /// Open immutable verified font bytes without reopening a filesystem path.
    pub fn new(environment: &FerrumFontEnvironment) -> Result<Self, RenderError> {
        let descriptor = environment.molecule_label();
        Self::from_asset(descriptor, false)
    }

    fn from_asset(
        descriptor: &crate::FontAssetDescriptor,
        entity: bool,
    ) -> Result<Self, RenderError> {
        let face = open_face(descriptor.data())?;
        if !entity {
            verify_molecule_label_contract(descriptor, &face)?;
        }
        let units_per_em = f64::from(face.units_per_em());
        if !units_per_em.is_finite() || units_per_em <= 0.0 {
            return Err(RenderError::InvalidRequest(
                "verified Atkinson Hyperlegible Next asset has an invalid units-per-em value"
                    .to_owned(),
            ));
        }
        Ok(Self {
            data: Arc::clone(descriptor.data()),
            units_per_em,
            entity,
        })
    }

    pub(crate) fn for_face(&self, face: &crate::FontFace) -> Result<&Self, RenderError> {
        if face.is_entity_label() {
            Self::entity_metrics()
        } else {
            Ok(self)
        }
    }

    pub(crate) fn entity_metrics() -> Result<&'static Self, RenderError> {
        static METRICS: std::sync::OnceLock<
            Result<VerifiedMoleculeLabelGlyphMetrics, RenderError>,
        > = std::sync::OnceLock::new();
        METRICS
            .get_or_init(|| Self::from_asset(&FerrumFontEnvironment::entity_label()?, true))
            .as_ref()
            .map_err(Clone::clone)
    }

    fn design_to_scene(
        &self,
        design_units: i64,
        size: PositiveFinite,
        scale: PositiveFinite,
    ) -> Result<f64, RenderError> {
        let value = design_units as f64 / self.units_per_em * size.get() * scale.get();
        if value.is_finite() {
            Ok(value)
        } else {
            Err(RenderError::InvalidRequest(
                "Atkinson Hyperlegible Next design metric must remain finite".to_owned(),
            ))
        }
    }
    pub(crate) fn face(&self) -> Result<Face<'_>, RenderError> {
        // `new` verifies this immutable embedded byte resource once. Parsing it here
        // keeps the parser borrow tied directly to the retained `Arc` without a
        // self-referential font object.
        open_face(&self.data)
    }
}

pub(super) fn molecule_label_admission_error(
    error: ferrum_render_contract::MoleculeLabelTextExclusion,
) -> RenderError {
    RenderError::InvalidRequest(format!(
        "Atkinson Hyperlegible Next text admission rejected input: {error:?}"
    ))
}

fn open_face(data: &[u8]) -> Result<Face<'_>, RenderError> {
    Face::parse(data, 0).map_err(|error| {
        RenderError::InvalidRequest(format!(
            "could not parse verified Atkinson Hyperlegible Next bytes: {error}"
        ))
    })
}
