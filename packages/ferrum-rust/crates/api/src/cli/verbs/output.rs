//! Standard output and atomic named artifact publication.

use std::io::Write;
use std::path::Path;

use crate::protocol::OperationProtocolEnvelopeV1;
use ferrum_document::artifact_publication_v1::{
    ArtifactPublicationOutcomeV1, ArtifactPublicationRequestV1, RetainedSourceFileGuardV1,
    publish_artifact_v1,
};

use super::VerbCliError;

pub(crate) fn write_json(
    envelope: &OperationProtocolEnvelopeV1,
    stdout: &mut dyn Write,
) -> Result<(), VerbCliError> {
    let mut bytes = serde_json::to_vec(envelope)?;
    bytes.push(b'\n');
    write_stdout(&bytes, stdout)?;
    classify_emitted_protocol_envelope(envelope)
}

/// Return the process outcome after a complete protocol envelope reaches stdout.
///
/// Canonical and human-oriented writers share this boundary so an emitted typed
/// refusal remains the sole payload while still producing a nonzero process status.
pub(crate) fn classify_emitted_protocol_envelope(
    envelope: &OperationProtocolEnvelopeV1,
) -> Result<(), VerbCliError> {
    if matches!(envelope, OperationProtocolEnvelopeV1::Error(_)) {
        return Err(VerbCliError::CompletedUnsuccessfulOutcome);
    }
    Ok(())
}

pub(crate) fn write_pretty<T: serde::Serialize>(
    value: &T,
    stdout: &mut dyn Write,
) -> Result<(), VerbCliError> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    write_stdout(&bytes, stdout)
}

pub(crate) fn write_refusal(message: &str, stderr: &mut dyn Write) -> Result<(), VerbCliError> {
    let diagnostic = format!("ferrum: {message}\n");
    stderr
        .write_all(diagnostic.as_bytes())
        .map_err(|source| VerbCliError::Write {
            output: "standard error".to_owned(),
            source,
        })?;
    Err(VerbCliError::CompletedUnsuccessfulOutcome)
}

pub(crate) fn publish_or_write(
    output: Option<&Path>,
    bytes: Vec<u8>,
    retained_source: Option<RetainedSourceFileGuardV1>,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<(), VerbCliError> {
    let Some(destination) =
        output.filter(|path| !crate::transport::streams::is_standard_stream(path))
    else {
        return write_stdout(&bytes, stdout);
    };
    let mut request =
        ArtifactPublicationRequestV1::new(destination.to_path_buf(), bytes).create_new();
    if let Some(source) = retained_source {
        request = request.with_retained_source(source);
    }
    match publish_artifact_v1(request)? {
        ArtifactPublicationOutcomeV1::ConfirmedDurable(_) => Ok(()),
        ArtifactPublicationOutcomeV1::DirectoryEntryUnconfirmed(_) => {
            stderr
                .write_all(
                    b"ferrum: warning: output was written, but directory-entry durability could not be confirmed\n",
                )
                .map_err(|source| VerbCliError::Write {
                    output: "standard error".to_owned(),
                    source,
                })?;
            Err(VerbCliError::DirectoryEntryUnconfirmed)
        }
    }
}

pub(crate) fn write_stdout(bytes: &[u8], stdout: &mut dyn Write) -> Result<(), VerbCliError> {
    stdout
        .write_all(bytes)
        .map_err(|source| VerbCliError::Write {
            output: "standard output".to_owned(),
            source,
        })
}
