//! Closed, validated direct-root Text editing intent.

use std::collections::HashSet;

use super::{
    AuthoredTextRun, DocumentObjectIdV1, PresentationFontFaceV1, Rgb24V1, TextAuthoringError,
    authored_text_v1::{MAX_TEXT_FONT_SIZE, MIN_TEXT_FONT_SIZE, normalize_authored_text_runs},
};

/// One supported durable direct-root Text property change.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TextPropertyChange {
    /// Replace the complete formatted character run sequence.
    Runs(Vec<AuthoredTextRun>),
    /// Select the closed semantic face emitted with its canonical CDML spelling.
    FontFace(PresentationFontFaceV1),
    /// Replace the direct font's integer size.
    FontSize(u16),
    /// Replace the direct font's foreground colour.
    Color(Rgb24V1),
    /// Replace the root background, or author explicit transparency.
    BackgroundColor(Option<Rgb24V1>),
}

impl TextPropertyChange {
    fn kind(&self) -> TextPropertyKind {
        match self {
            Self::Runs(_) => TextPropertyKind::Runs,
            Self::FontFace(_) => TextPropertyKind::FontFace,
            Self::FontSize(_) => TextPropertyKind::FontSize,
            Self::Color(_) => TextPropertyKind::Color,
            Self::BackgroundColor(_) => TextPropertyKind::BackgroundColor,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum TextPropertyKind {
    Runs,
    FontFace,
    FontSize,
    Color,
    BackgroundColor,
}

impl TextPropertyKind {
    const fn name(self) -> &'static str {
        match self {
            Self::Runs => "runs",
            Self::FontFace => "font face",
            Self::FontSize => "font size",
            Self::Color => "color",
            Self::BackgroundColor => "background color",
        }
    }
}

/// One validated durable-ID-targeted direct-root Text properties patch.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TextPropertiesPatch {
    text_object_id: DocumentObjectIdV1,
    changes: Vec<TextPropertyChange>,
}

impl TextPropertiesPatch {
    /// Validate and normalize one complete edit intent without reading a document.
    pub fn new(
        text_object_id: DocumentObjectIdV1,
        mut changes: Vec<TextPropertyChange>,
    ) -> Result<Self, TextAuthoringError> {
        let mut kinds = HashSet::with_capacity(changes.len());
        for change in &mut changes {
            let kind = change.kind();
            if !kinds.insert(kind) {
                return Err(TextAuthoringError::DuplicateChange {
                    property: kind.name(),
                });
            }
            match change {
                TextPropertyChange::Runs(runs) => normalize_authored_text_runs(runs)?,
                TextPropertyChange::FontSize(value)
                    if !(MIN_TEXT_FONT_SIZE..=MAX_TEXT_FONT_SIZE).contains(value) =>
                {
                    return Err(TextAuthoringError::FontSizeOutOfRange);
                }
                _ => {}
            }
        }
        Ok(Self {
            text_object_id,
            changes,
        })
    }

    /// Return the durable authored direct-root Text object identifier.
    #[must_use]
    pub fn text_object_id(&self) -> &DocumentObjectIdV1 {
        &self.text_object_id
    }

    /// Return unique normalized changes in caller order.
    #[must_use]
    pub fn changes(&self) -> &[TextPropertyChange] {
        &self.changes
    }
}
