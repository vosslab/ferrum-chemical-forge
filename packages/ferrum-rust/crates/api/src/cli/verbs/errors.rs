//! Errors and exit statuses for human-oriented CLI verbs.

use std::io;

use ferrum_document::artifact_publication_v1::ArtifactPublicationErrorV1;
use ferrum_document::{DocumentIngressErrorV1, DocumentSessionError};
use thiserror::Error;

use crate::protocol::OperationProtocolInputErrorV1;

#[derive(Debug, Error)]
pub enum VerbCliError {
    /// A command-line presentation selector was malformed.
    #[error("usage: {0}")]
    InvalidArgument(String),
    #[error("input: could not decode {input} as UTF-8: {source}")]
    InvalidUtf8 {
        /// User-facing source label.
        input: String,
        /// UTF-8 decoding failure.
        #[source]
        source: std::string::FromUtf8Error,
    },
    /// A named non-CDML source could not be read safely.
    #[error("input: could not read {input}: {source}")]
    Input {
        /// User-facing source label.
        input: String,
        /// Underlying I/O failure.
        #[source]
        source: io::Error,
    },
    /// A bounded text source exceeded its transport allocation limit.
    #[error("input: {input} exceeds the {limit}-byte input limit")]
    InputTooLarge {
        /// User-facing source label.
        input: String,
        /// Maximum accepted bytes.
        limit: usize,
    },
    /// Structural SMILES did not satisfy the closed detached Haworth profile.
    #[error("input: {0}")]
    HaworthInput(String),
    /// The checked Haworth receipt could not be lowered or serialized.
    #[error("processing: Haworth SVG rendering failed: {0}")]
    HaworthRender(String),
    /// Graph-derived carbohydrate projection preparation or rendering failed.
    #[error("input: {0}")]
    SugarProjection(String),
    /// A named source was not valid UTF-8.
    /// The document could not be admitted through the local V1 profile.
    #[error("input: {0}")]
    Document(#[from] DocumentIngressErrorV1),
    /// The admitted document could not produce an owned structural snapshot.
    #[error("input: could not snapshot admitted document: {0}")]
    Snapshot(#[from] DocumentSessionError),
    /// A selected direct root could not be represented by the requested export format.
    #[error("processing: selected molecule export failed: {0}")]
    DocumentMoleculeExport(#[from] ferrum_document::DocumentMoleculeExportError),
    /// The typed request or response could not cross the JSON protocol boundary.
    #[error("processing: {0}")]
    Json(#[from] serde_json::Error),
    /// The internal request could not reach a completed envelope.
    #[error("processing: {0}")]
    ProtocolInput(#[from] OperationProtocolInputErrorV1),
    /// The selected output format could not be inferred.
    #[error("usage: choose --to svg, --to pdf, or --to png when output has no known extension")]
    MissingArtifactFormat,
    /// The source extension did not map to one closed interchange format.
    #[error(
        "usage: choose --from one of the documented closed formats when input has no known extension"
    )]
    MissingInterchangeInputFormat,
    /// The conversion-output registry has no descriptor for the requested alias.
    #[error("usage: unsupported conversion output format: {0}")]
    UnsupportedConversionOutput(String),
    /// The API-owned interchange capability catalog was internally inconsistent.
    #[error("configuration: {0}")]
    InterchangeCapabilityCatalog(#[from] crate::InterchangeCapabilityCatalogErrorV1),
    /// The descriptor-dispatched interchange import completed with a typed refusal.
    #[error("input: interchange import refused: {0:?}")]
    InterchangeImportRefusal(crate::InterchangeImportRefusalV1),
    /// The protocol returned a different successful operation than the verb requested.
    #[error("processing: protocol returned an unexpected operation result")]
    UnexpectedOutcome,
    /// A typed unsuccessful protocol outcome was already emitted to its documented stream.
    #[error("processing: completed operation reported an unsuccessful typed outcome")]
    CompletedUnsuccessfulOutcome,
    /// An internal render completion was not valid standard base64.
    #[error("processing: protocol returned invalid artifact encoding: {0}")]
    ArtifactEncoding(#[from] base64::DecodeError),
    /// A standard-stream or diagnostic write failed.
    #[error("publication: could not write {output}: {source}")]
    Write {
        /// User-facing stream label.
        output: String,
        /// Underlying I/O failure.
        #[source]
        source: io::Error,
    },
    /// Safe named publication failed or could not be confirmed.
    #[error("publication: {0}")]
    Publication(#[from] ArtifactPublicationErrorV1),
    /// The artifact was renamed but directory-entry durability was unavailable.
    #[error(
        "publication: output may have been published, but directory-entry durability could not be confirmed"
    )]
    DirectoryEntryUnconfirmed,
    /// The executable-relative local chemistry runtime was unavailable.
    #[error("processing: local Ferrum chemistry runtime is unavailable")]
    ChemistryUnavailable,
    /// The Rust-owned multi-root document SDF operation refused the request.
    #[error("processing: document SDF export refused: {0}")]
    DocumentMoleculesSdf(#[from] ferrum_document::DocumentMoleculesSdfErrorV2),
    /// The reaction source could not be decoded as a versioned JSON document.
    #[error("input: could not parse reaction JSON from {input}: {source}")]
    ReactionJson {
        /// User-facing source label.
        input: String,
        /// Underlying JSON syntax or data error.
        #[source]
        source: serde_json::Error,
    },
    /// Reaction preparation, sampling, or export failed.
    #[error(transparent)]
    Reaction(#[from] crate::reaction::ReactionError),
    /// The destination does not identify a supported reaction frame format.
    #[error("usage: use an .svg or .png output path, or choose --to svg or --to png for stdout")]
    MissingReactionFrameFormat,
    /// The destination does not identify the supported reaction animation format.
    #[error("usage: use a .webp output path, or choose --to webp for stdout")]
    MissingReactionAnimationFormat,
    /// The explicit format conflicts with the named artifact format.
    #[error("usage: output extension .{extension} conflicts with --to {format}")]
    ConflictingReactionFormat {
        /// Extension on the output path.
        extension: String,
        /// Explicit format argument.
        format: String,
    },
}

impl VerbCliError {
    /// Whether this error's complete user-facing outcome was already emitted.
    #[must_use]
    pub const fn was_emitted_to_stream(&self) -> bool {
        matches!(self, Self::CompletedUnsuccessfulOutcome)
    }

    #[must_use]
    pub const fn exit_status(&self) -> u8 {
        match self {
            Self::Publication(ArtifactPublicationErrorV1::PossiblyPublished { .. }) => 3,
            Self::DirectoryEntryUnconfirmed => 3,
            Self::Document(_)
            | Self::Snapshot(_)
            | Self::Input { .. }
            | Self::InputTooLarge { .. }
            | Self::HaworthInput(_)
            | Self::HaworthRender(_)
            | Self::SugarProjection(_)
            | Self::InvalidUtf8 { .. }
            | Self::Json(_)
            | Self::ProtocolInput(_)
            | Self::MissingArtifactFormat
            | Self::MissingInterchangeInputFormat
            | Self::UnsupportedConversionOutput(_)
            | Self::InterchangeCapabilityCatalog(_)
            | Self::InterchangeImportRefusal(_)
            | Self::UnexpectedOutcome
            | Self::CompletedUnsuccessfulOutcome
            | Self::ArtifactEncoding(_)
            | Self::Write { .. }
            | Self::Publication(_)
            | Self::ChemistryUnavailable
            | Self::DocumentMoleculeExport(_)
            | Self::DocumentMoleculesSdf(_)
            | Self::ReactionJson { .. }
            | Self::Reaction(_)
            | Self::MissingReactionFrameFormat
            | Self::MissingReactionAnimationFormat
            | Self::ConflictingReactionFormat { .. } => 1,
            Self::InvalidArgument(_) => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::VerbCliError;

    #[test]
    fn directory_entry_unconfirmed_is_a_possibly_published_exit() {
        assert_eq!(VerbCliError::DirectoryEntryUnconfirmed.exit_status(), 3);
    }
}
