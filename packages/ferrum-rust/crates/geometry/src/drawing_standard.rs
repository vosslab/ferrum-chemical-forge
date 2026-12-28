//! Shared defaults for generated chemical drawings.

/// Standard atom label font size in points.
pub const LABEL_SIZE_PT: f64 = 12.0;

/// Standard bond length divided by label size.
pub const BOND_TO_LABEL_RATIO: f64 = 2.0;

/// Standard bond length in points.
pub const BOND_LENGTH_PT: f64 = BOND_TO_LABEL_RATIO * LABEL_SIZE_PT;

/// Covalent bond length to an explicit hydrogen, in points.
pub const COVALENT_H_BOND_LENGTH_PT: f64 = 0.75 * BOND_LENGTH_PT;

/// Covalent bond length to an explicit hydrogen relative to the standard bond length.
pub const COVALENT_H_BOND_FRACTION: f64 = COVALENT_H_BOND_LENGTH_PT / BOND_LENGTH_PT;

/// Hydrogen-bond contact length from hydrogen to acceptor, in points.
pub const HYDROGEN_BOND_CONTACT_PT: f64 = 1.5 * BOND_LENGTH_PT;

/// Standard bond stroke width in points.
pub const BOND_STROKE_PT: f64 = 1.0;

/// Standard lane spacing, measured in bond strokes.
pub const LANE_SPACING_IN_STROKES: f64 = 4.0;

/// Standard stereochemical wedge width in points.
pub const WEDGE_WIDTH_PT: f64 = 5.0;

/// Standard annotation font size for reaction plus signs, in points.
pub const PLUS_ANNOTATION_FONT_SIZE_PT: f64 = 14.0;

const BOND_TO_LABEL_RELATIVE_TOLERANCE: f64 = 0.20;

/// Return the inclusive bond-to-label ratio range used to audit generated examples.
///
/// `to_hydrogen` selects covalent bonds with at least one hydrogen endpoint.
#[must_use]
pub const fn bond_to_label_ratio_range(to_hydrogen: bool) -> (f64, f64) {
    let ratio = if to_hydrogen {
        BOND_TO_LABEL_RATIO * COVALENT_H_BOND_FRACTION
    } else {
        BOND_TO_LABEL_RATIO
    };
    let deviation = ratio * BOND_TO_LABEL_RELATIVE_TOLERANCE;
    (ratio - deviation, ratio + deviation)
}
