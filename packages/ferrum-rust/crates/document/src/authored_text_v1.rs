//! Source-neutral authored formatted-text grammar shared by Text creation and editing.

use thiserror::Error;

/// Minimum Text font size represented by the established CDML editor control.
pub(super) const MIN_TEXT_FONT_SIZE: u16 = 4;
/// Maximum Text font size represented by the established CDML editor control.
pub(super) const MAX_TEXT_FONT_SIZE: u16 = 144;

/// One closed authored formatting style independent of its UI source.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AuthoredTextStyle {
    /// Draw the run with a bold font weight.
    Bold,
    /// Draw the run with an italic font face.
    Italic,
    /// Draw the run as a subscript.
    Subscript,
    /// Draw the run as a superscript.
    Superscript,
}

/// One nonempty authored character-data run with canonical unique styles.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthoredTextRun {
    text: String,
    styles: Vec<AuthoredTextStyle>,
}
impl AuthoredTextRun {
    /// Validate a character-data run and store its styles in canonical order.
    ///
    /// # Errors
    ///
    /// Rejects empty runs, control characters other than newlines, repeated styles, and combined subscript and superscript.
    pub fn new(
        text: impl Into<String>,
        mut styles: Vec<AuthoredTextStyle>,
    ) -> Result<Self, TextAuthoringError> {
        let text = text.into();
        if text.is_empty() {
            return Err(TextAuthoringError::EmptyRun);
        }
        if text
            .chars()
            .any(|value| value.is_control() && value != '\n')
        {
            return Err(TextAuthoringError::UnsupportedControlCharacter);
        }
        styles.sort_unstable();
        if styles.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(TextAuthoringError::DuplicateRunStyle);
        }
        if styles.contains(&AuthoredTextStyle::Subscript)
            && styles.contains(&AuthoredTextStyle::Superscript)
        {
            return Err(TextAuthoringError::ConflictingScriptStyles);
        }
        Ok(Self { text, styles })
    }
    /// Character data carried by this run.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
    /// Unique styles in canonical order.
    #[must_use]
    pub fn styles(&self) -> &[AuthoredTextStyle] {
        &self.styles
    }
    fn append(&mut self, value: &str) {
        self.text.push_str(value);
    }
}

/// Validate the complete authored value and coalesce adjacent equal-style runs.
///
/// # Errors
///
/// Returns `BlankText` if there are no runs or all runs contain only whitespace.
pub(super) fn normalize_authored_text_runs(
    runs: &mut Vec<AuthoredTextRun>,
) -> Result<(), TextAuthoringError> {
    if runs.is_empty()
        || !runs
            .iter()
            .flat_map(|run| run.text.chars())
            .any(|value| !value.is_whitespace())
    {
        return Err(TextAuthoringError::BlankText);
    }
    let mut result: Vec<AuthoredTextRun> = Vec::with_capacity(runs.len());
    for run in runs.drain(..) {
        if let Some(previous) = result
            .last_mut()
            .filter(|previous| previous.styles == run.styles)
        {
            previous.append(&run.text);
        } else {
            result.push(run);
        }
    }
    *runs = result;
    Ok(())
}

pub(super) fn encode_runs(runs: &[AuthoredTextRun]) -> String {
    let mut result = String::new();
    for run in runs {
        for style in run.styles() {
            result.push('<');
            result.push_str(style_tag(*style));
            result.push('>');
        }
        push_escaped(&mut result, run.text());
        for style in run.styles().iter().rev() {
            result.push_str("</");
            result.push_str(style_tag(*style));
            result.push('>');
        }
    }
    result
}

fn push_escaped(result: &mut String, text: &str) {
    for character in text.chars() {
        match character {
            '&' => result.push_str("&amp;"),
            '<' => result.push_str("&lt;"),
            '>' => result.push_str("&gt;"),
            _ => result.push(character),
        }
    }
}

const fn style_tag(style: AuthoredTextStyle) -> &'static str {
    match style {
        AuthoredTextStyle::Bold => "b",
        AuthoredTextStyle::Italic => "i",
        AuthoredTextStyle::Subscript => "sub",
        AuthoredTextStyle::Superscript => "sup",
    }
}

/// Invalid authored text or text property change.
#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum TextAuthoringError {
    /// One formatted run was empty.
    #[error("Text formatted runs must not be empty")]
    EmptyRun,
    /// A run contained a control other than the supported newline.
    #[error("Text formatted runs do not support this control character")]
    UnsupportedControlCharacter,
    /// One style occurred more than once on a run.
    #[error("Text formatted run styles must be unique")]
    DuplicateRunStyle,
    /// A run combined both vertical script directions.
    #[error("Text formatted runs cannot combine subscript and superscript")]
    ConflictingScriptStyles,
    /// The complete replacement has no visible character.
    #[error("Text content must contain a visible character")]
    BlankText,
    /// Font size falls outside the established editable CDML range.
    #[error("Text font size must be from 4 through 144")]
    FontSizeOutOfRange,
    /// One closed property appeared more than once in one patch.
    #[error("Text property change is duplicated: {property}")]
    DuplicateChange {
        /// Stable name of the repeated Text property.
        property: &'static str,
    },
}
