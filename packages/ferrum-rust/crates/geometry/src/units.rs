//! Length conversion and parsing for Ferrum's point-based geometry.
//!
//! Bare values and `pt` are points. Legacy `px` also means one point; physical
//! units convert at this boundary so geometry consumers only handle points.

use thiserror::Error;

use crate::GeometryError;

/// CDML's exact V1 scale: 72 PostScript points per inch and 2.54 cm per inch.
pub const CDML_POINTS_PER_CENTIMETRE_V1: f64 = 72.0 / 2.54;

/// Number of PostScript points in one millimetre.
pub const POINTS_PER_MILLIMETRE: f64 = 72.0 / 25.4;

/// Failure when interpreting a document length as finite points.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum LengthParseError {
    /// The numeric spelling or unit suffix is invalid.
    #[error("invalid length")]
    Invalid,
    /// The input or its point conversion is infinite or NaN.
    #[error("length must be finite in points")]
    NonFinite,
}

/// Parse a bare or unit-suffixed length and return its value in points.
///
/// Accepted suffixes are `pt`, `px`, `cm`, `mm`, and `in`. A bare number and
/// `px` both retain the legacy point interpretation. Invalid and non-finite
/// values return `None`.
#[must_use]
pub fn parse_length_pt(value: &str) -> Option<f64> {
    try_parse_length_pt(value).ok()
}

/// Parse a length in points while retaining the reason for a failure.
///
/// # Errors
///
/// Returns [`LengthParseError::Invalid`] for malformed values or unknown units,
/// and [`LengthParseError::NonFinite`] when the result is NaN or infinite.
pub fn try_parse_length_pt(value: &str) -> Result<f64, LengthParseError> {
    let value = value.trim();
    let (number, suffix) = ["pt", "px", "cm", "mm", "in"]
        .into_iter()
        .find_map(|suffix| {
            value
                .strip_suffix(suffix)
                .map(|number| (number.trim(), suffix))
        })
        .unwrap_or((value, ""));
    let number = number
        .parse::<f64>()
        .map_err(|_| LengthParseError::Invalid)?;
    let points = match suffix {
        "" | "pt" | "px" => number,
        "cm" => number * CDML_POINTS_PER_CENTIMETRE_V1,
        "mm" => number * POINTS_PER_MILLIMETRE,
        "in" => number * 72.0,
        _ => return Err(LengthParseError::Invalid),
    };
    points
        .is_finite()
        .then_some(points)
        .ok_or(LengthParseError::NonFinite)
}

/// One finite physical CDML length measured in centimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CdmlLength(f64);

impl CdmlLength {
    /// Construct a finite CDML centimetre length.
    pub fn try_from_centimetres(centimetres: f64) -> Result<Self, GeometryError> {
        if !centimetres.is_finite() {
            return Err(GeometryError::NonFiniteCoordinate);
        }
        Ok(Self(centimetres))
    }

    /// Return the finite physical value in centimetres.
    #[must_use]
    pub const fn as_centimetres(self) -> f64 {
        self.0
    }

    /// Convert this length into finite Ferrum scene points.
    pub fn as_scene_points(self) -> Result<ScenePoints, GeometryError> {
        let points = self.0 * CDML_POINTS_PER_CENTIMETRE_V1;
        if !points.is_finite() {
            return Err(GeometryError::UnrepresentableGeometry);
        }
        Ok(ScenePoints(points))
    }
}

/// One finite Ferrum scene-space distance measured in PostScript points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScenePoints(f64);

impl ScenePoints {
    /// Construct a finite scene-point distance.
    pub fn try_from_scene_points(points: f64) -> Result<Self, GeometryError> {
        if !points.is_finite() {
            return Err(GeometryError::NonFiniteCoordinate);
        }
        Ok(Self(points))
    }

    /// Return the finite scene-point value.
    #[must_use]
    pub const fn as_scene_points(self) -> f64 {
        self.0
    }

    /// Convert this distance into finite physical CDML centimetres.
    pub fn as_centimetres(self) -> Result<CdmlLength, GeometryError> {
        let centimetres = self.0 / CDML_POINTS_PER_CENTIMETRE_V1;
        if !centimetres.is_finite() {
            return Err(GeometryError::UnrepresentableGeometry);
        }
        Ok(CdmlLength(centimetres))
    }
}
