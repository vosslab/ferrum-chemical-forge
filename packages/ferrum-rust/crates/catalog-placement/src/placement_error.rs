use thiserror::Error;

/// Stable classification of a refused catalog placement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CatalogPlacementCategoryV1 {
    /// No catalog entry matches the requested key.
    UnknownKey,
    /// The source document has changed since the placement snapshot was taken.
    StaleSnapshot,
    /// The placement handle belongs to another document session.
    ForeignSession,
    /// The preview belongs to another placement gesture.
    MismatchedPreview,
    /// The one-use placement capability has already been used.
    Consumed,
    /// The placement anchor or a derived coordinate is not finite.
    InvalidPoint,
    /// The candidate could not be prepared for complete rendering.
    RenderPreparation,
    /// The document session rejected the placement at commit.
    SessionConflict,
}

/// Recovery action associated with a catalog placement refusal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CatalogPlacementRecoveryV1 {
    /// Select an entry from the current catalog.
    ChooseCatalogEntry,
    /// Take a current snapshot and begin a new placement gesture.
    RefreshAndRestart,
    /// Report the failure while keeping the current document state.
    DocumentUnchanged,
}

/// Error constructing or admitting a catalog placement.
#[derive(Clone, Debug, Error, PartialEq)]
pub enum CatalogPlacementErrorV1 {
    /// The requested key does not identify a shipped entry.
    #[error("unknown Ferrum catalog key")]
    UnknownKey,
    /// The request is bound to a superseded document snapshot.
    #[error("catalog placement snapshot is stale")]
    StaleSnapshot,
    /// The request carries a handle issued by a different session.
    #[error("catalog placement handle belongs to another document session")]
    ForeignSession,
    /// The preview and the request do not identify the same gesture.
    #[error("catalog placement preview belongs to another gesture")]
    MismatchedPreview,
    /// The placement capability can no longer be used.
    #[error("catalog placement capability was already used")]
    Consumed,
    /// The anchor or translated recipe geometry has a nonfinite coordinate.
    #[error("catalog placement anchor is not finite")]
    InvalidPoint,
    /// Construction of a complete render candidate failed.
    #[error("catalog candidate could not be rendered completely")]
    RenderPreparation,
    /// The session rejected the requested placement commit.
    #[error("catalog placement commit was rejected by document session")]
    SessionConflict,
}

impl CatalogPlacementErrorV1 {
    /// Return the stable category for reporting the refusal.
    pub const fn category(&self) -> CatalogPlacementCategoryV1 {
        match self {
            Self::UnknownKey => CatalogPlacementCategoryV1::UnknownKey,
            Self::StaleSnapshot => CatalogPlacementCategoryV1::StaleSnapshot,
            Self::ForeignSession => CatalogPlacementCategoryV1::ForeignSession,
            Self::MismatchedPreview => CatalogPlacementCategoryV1::MismatchedPreview,
            Self::Consumed => CatalogPlacementCategoryV1::Consumed,
            Self::InvalidPoint => CatalogPlacementCategoryV1::InvalidPoint,
            Self::RenderPreparation => CatalogPlacementCategoryV1::RenderPreparation,
            Self::SessionConflict => CatalogPlacementCategoryV1::SessionConflict,
        }
    }

    /// Return the prescribed recovery action for this refusal.
    pub const fn recovery(&self) -> CatalogPlacementRecoveryV1 {
        match self {
            Self::UnknownKey => CatalogPlacementRecoveryV1::ChooseCatalogEntry,
            Self::InvalidPoint | Self::RenderPreparation => {
                CatalogPlacementRecoveryV1::DocumentUnchanged
            }
            _ => CatalogPlacementRecoveryV1::RefreshAndRestart,
        }
    }
}
