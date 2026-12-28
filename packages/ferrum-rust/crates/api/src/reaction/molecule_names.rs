//! Admission of molecule names, placement and foreground color.

use ferrum_document_projection::Rgb24V1;

use super::{ReactionCanvas, ReactionError, ReactionMoleculeName};

impl ReactionMoleculeName {
    /// Check a name's text and placement and resolve its foreground color.
    pub(super) fn validate(&self, canvas: &ReactionCanvas) -> Result<Rgb24V1, ReactionError> {
        if self.text.trim().is_empty() || self.text.chars().any(char::is_control) {
            return Err(ReactionError::Invalid(
                "molecule name must be nonempty, single-line text without control characters"
                    .into(),
            ));
        }
        if !(0.0..=f64::from(canvas.width)).contains(&self.x)
            || !(0.0..=f64::from(canvas.height)).contains(&self.y)
        {
            return Err(ReactionError::Invalid(
                "molecule name position must lie on the canvas".into(),
            ));
        }
        if !self.size.is_finite() || self.size <= 0.0 {
            return Err(ReactionError::Invalid(
                "molecule name font size must be positive and finite".into(),
            ));
        }
        Rgb24V1::new(&self.color).ok_or_else(|| {
            ReactionError::Invalid("molecule name color must be opaque RGB hex".into())
        })
    }
}

pub(super) fn normalize(
    names: &mut [ReactionMoleculeName],
    canvas: &ReactionCanvas,
) -> Result<(), ReactionError> {
    for name in names {
        name.validate(canvas)?.as_str().clone_into(&mut name.color);
    }
    Ok(())
}
