//! Ferrum command-line arguments and dispatch.

pub(crate) mod commands;
mod dispatch;
#[cfg(test)]
mod dispatch_tests;
pub(crate) mod engine_bundle;
#[cfg(test)]
mod formats_tests;
pub(crate) mod protocol;
mod reaction_args;
pub(crate) mod verbs;

pub use commands::Cli;
pub(crate) use commands::{
    ArtifactOutputFormat, DocumentExportFormat, InterchangeInputFormat, SdfVersion,
    ValidationLevel, interchange_input_format_from_protocol_format,
};
pub use dispatch::run;
