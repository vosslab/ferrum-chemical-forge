//! Human-oriented CLI verbs and their shared input, execution, and output.

pub(crate) mod convert;
pub(crate) mod coords;
pub(crate) mod document_export;
pub(crate) mod document_export_sdf;
mod errors;
mod execute_protocol;
pub(crate) mod formats;
pub(crate) mod haworth;
mod input;
pub(crate) mod inspect;
pub(crate) mod inspect_graph;
pub(crate) mod open;
mod output;
pub(super) mod reaction;
pub(crate) mod render;
pub(crate) mod rewrite;
pub(crate) mod sugar;
pub(crate) mod validate;

pub use errors::VerbCliError;
pub(crate) use execute_protocol::execute;
#[cfg(test)]
pub(crate) use execute_protocol::execute_with_runtime_for_test;
pub(crate) use input::{read_document, read_text};
pub(crate) use output::{
    classify_emitted_protocol_envelope, publish_or_write, write_json, write_pretty, write_refusal,
    write_stdout,
};
