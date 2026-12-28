//! Errors at the reaction animation boundary.

use thiserror::Error;

/// A failure while preparing, rendering, or encoding a reaction.
#[derive(Debug, Error)]
pub enum ReactionError {
    /// An input document, step, or sampling request failed validation.
    #[error("invalid reaction: {0}")]
    Invalid(String),
    /// A frame could not be rendered.
    #[error("reaction rendering failed: {0}")]
    Render(String),
    /// A rendered frame or animation could not be encoded.
    #[error("reaction encoding failed: {0}")]
    Encode(String),
}

pub(super) fn render_error(error: impl std::fmt::Display) -> ReactionError {
    ReactionError::Render(error.to_string())
}
