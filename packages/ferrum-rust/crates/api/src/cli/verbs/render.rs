//! `ferrum render` presentation over `document.render_artifact`.

use std::io::{Read, Write};
use std::path::Path;

use base64::Engine;

use crate::protocol::{
    DocumentRenderArtifactRequestV1, DocumentRenderHighlightKindV1, DocumentRenderHighlightV1,
    DocumentRenderPresentationV1, OperationProtocolEnvelopeV1, OperationProtocolOperationV1,
    OperationProtocolOutcomeV1, ProtocolArtifactFormatV1,
};

use super::{VerbCliError, execute, publish_or_write, read_document, write_json, write_refusal};
use crate::cli::ArtifactOutputFormat;

/// Command arguments that control document-rendering presentation and output.
pub(crate) struct RenderOptions<'a> {
    pub(crate) input: &'a Path,
    pub(crate) output: Option<&'a Path>,
    pub(crate) output_format: Option<ArtifactOutputFormat>,
    pub(crate) atom_highlights: &'a [String],
    pub(crate) bond_highlights: &'a [String],
    pub(crate) skeletal: bool,
    pub(crate) json: bool,
}

pub(crate) fn run(
    options: RenderOptions<'_>,
    stdin: &mut dyn Read,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<(), VerbCliError> {
    let format = resolve_format(options.output, options.output_format)?;
    let document = read_document(options.input, stdin)?;
    let presentation = render_presentation(
        options.atom_highlights,
        options.bond_highlights,
        options.skeletal,
    )?;
    let envelope = execute(OperationProtocolOperationV1::RenderArtifact(
        DocumentRenderArtifactRequestV1 {
            document: document.document,
            format,
            presentation,
        },
    ))?;
    if options.json {
        return write_json(&envelope, stdout);
    }
    match envelope {
        OperationProtocolEnvelopeV1::Success(response) => match response.outcome {
            OperationProtocolOutcomeV1::RenderArtifact {
                artifact_base64, ..
            } => {
                let bytes = base64::engine::general_purpose::STANDARD.decode(artifact_base64)?;
                publish_or_write(
                    options.output,
                    bytes,
                    document.retained_source,
                    stdout,
                    stderr,
                )
            }
            _ => Err(VerbCliError::UnexpectedOutcome),
        },
        OperationProtocolEnvelopeV1::Error(response) => {
            write_refusal(&response.error.message, stderr)
        }
    }
}

fn render_presentation(
    atoms: &[String],
    bonds: &[String],
    skeletal: bool,
) -> Result<Option<DocumentRenderPresentationV1>, VerbCliError> {
    let mut highlights = Vec::with_capacity(atoms.len().saturating_add(bonds.len()));
    for value in atoms {
        highlights.push(parse_highlight(value, DocumentRenderHighlightKindV1::Atom)?);
    }
    for value in bonds {
        highlights.push(parse_highlight(value, DocumentRenderHighlightKindV1::Bond)?);
    }
    Ok(
        (!highlights.is_empty() || skeletal).then_some(DocumentRenderPresentationV1 {
            highlights,
            skeletal,
        }),
    )
}

fn parse_highlight(
    value: &str,
    target_kind: DocumentRenderHighlightKindV1,
) -> Result<DocumentRenderHighlightV1, VerbCliError> {
    let Some((target_id, color)) = value.split_once('=') else {
        return Err(VerbCliError::InvalidArgument(
            "highlight must use TARGET_ID=RRGGBB".to_owned(),
        ));
    };
    if target_id.is_empty() || color.is_empty() {
        return Err(VerbCliError::InvalidArgument(
            "highlight must include a target ID and RGB color".to_owned(),
        ));
    }
    Ok(DocumentRenderHighlightV1 {
        target_id: target_id.to_owned(),
        target_kind,
        color: color.to_owned(),
    })
}

fn resolve_format(
    output: Option<&Path>,
    selected: Option<ArtifactOutputFormat>,
) -> Result<ProtocolArtifactFormatV1, VerbCliError> {
    if let Some(selected) = selected {
        return Ok(selected.into());
    }
    let extension = output
        .filter(|path| !crate::transport::streams::is_standard_stream(path))
        .and_then(Path::extension)
        .and_then(|value| value.to_str())
        .map(str::to_ascii_lowercase);
    match extension.as_deref() {
        Some("svg") => Ok(ProtocolArtifactFormatV1::Svg),
        Some("pdf") => Ok(ProtocolArtifactFormatV1::Pdf),
        Some("png") => Ok(ProtocolArtifactFormatV1::PngOnePixelPerPointTransparent),
        _ => Err(VerbCliError::MissingArtifactFormat),
    }
}

impl From<ArtifactOutputFormat> for ProtocolArtifactFormatV1 {
    fn from(value: ArtifactOutputFormat) -> Self {
        match value {
            ArtifactOutputFormat::Svg => Self::Svg,
            ArtifactOutputFormat::Pdf => Self::Pdf,
            ArtifactOutputFormat::Png => Self::PngOnePixelPerPointTransparent,
        }
    }
}
