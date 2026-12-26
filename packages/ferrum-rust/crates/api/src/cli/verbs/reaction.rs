//! Reaction CLI presentation over the public reaction API.

use std::io::{Read, Write};
use std::path::Path;

use clap::ValueEnum;
use ferrum_document::artifact_publication_v1::RetainedSourceFileGuardV1;
use ferrum_document::read_regular_file_with_origin_with_budget;

use super::input;
use super::{VerbCliError, publish_or_write, write_pretty, write_stdout};
use crate::cli::ArtifactOutputFormat;
use crate::cli::reaction_args::{ReactionAnimationFormat, ReactionCommand, ReactionFrameFormat};
use crate::protocol::OPERATION_PROTOCOL_REQUEST_UTF8_BYTES_V1;
use crate::reaction::{self, PreparedReaction, ReactionInspection};
use crate::transport::streams::is_standard_stream;

pub(in crate::cli) fn run(
    command: ReactionCommand,
    stdin: &mut dyn Read,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<(), VerbCliError> {
    match command {
        ReactionCommand::Schema => write_pretty(&reaction::reaction_schema(), stdout),
        ReactionCommand::Validate { input, json } => {
            let (prepared, _) = read_reaction(&input, stdin)?;
            reaction::validate_reaction(&prepared)?;
            if json {
                write_pretty(&serde_json::json!({ "valid": true }), stdout)
            } else {
                write_stdout(b"Reaction is valid.\n", stdout)
            }
        }
        ReactionCommand::Inspect { input, json } => {
            let (prepared, _) = read_reaction(&input, stdin)?;
            let report = reaction::inspect_reaction(&prepared);
            if json {
                write_pretty(&report, stdout)
            } else {
                write_inspection_summary(&report, stdout)
            }
        }
        ReactionCommand::Render {
            input,
            at_ms,
            output,
            format,
        } => {
            let output = output.as_deref();
            let format = resolve_format(output, format, VerbCliError::MissingReactionFrameFormat)?;
            let (prepared, retained_source) = read_reaction(&input, stdin)?;
            let frame = reaction::sample_reaction(&prepared, at_ms)?;
            let bytes = match format {
                ReactionFrameFormat::Svg => reaction::render_reaction_svg(&frame)?,
                ReactionFrameFormat::Png => reaction::render_reaction_png(&frame)?,
            };
            publish_or_write(output, bytes, retained_source, stdout, stderr)
        }
        ReactionCommand::Animate {
            input,
            output,
            format,
        } => {
            let output = output.as_deref();
            let format =
                resolve_format(output, format, VerbCliError::MissingReactionAnimationFormat)?;
            let (prepared, retained_source) = read_reaction(&input, stdin)?;
            let bytes = match format {
                ReactionAnimationFormat::Webp => reaction::encode_reaction_webp(&prepared)?,
            };
            publish_or_write(output, bytes, retained_source, stdout, stderr)
        }
    }
}

fn read_reaction(
    path: &Path,
    stdin: &mut dyn Read,
) -> Result<(PreparedReaction, Option<RetainedSourceFileGuardV1>), VerbCliError> {
    let limit = OPERATION_PROTOCOL_REQUEST_UTF8_BYTES_V1;
    let (text, label, retained_source) = if is_standard_stream(path) {
        let label = "standard input";
        let text = input::read_utf8_bounded(stdin, label, limit)?;
        (text, label.to_owned(), None)
    } else {
        let label = path.display().to_string();
        let (bytes, retained_source) = read_regular_file_with_origin_with_budget(path, limit)?;
        let text = String::from_utf8(bytes).map_err(|source| VerbCliError::InvalidUtf8 {
            input: label.clone(),
            source,
        })?;
        (text, label, Some(retained_source))
    };
    let document = serde_json::from_str(&text).map_err(|source| VerbCliError::ReactionJson {
        input: label,
        source,
    })?;
    Ok((reaction::prepare_reaction(document)?, retained_source))
}

fn resolve_format<Format: ValueEnum + PartialEq>(
    output: Option<&Path>,
    explicit: Option<Format>,
    missing: VerbCliError,
) -> Result<Format, VerbCliError> {
    let extension = output
        .filter(|path| !is_standard_stream(path))
        .and_then(Path::extension)
        .and_then(std::ffi::OsStr::to_str);
    let inferred = extension.and_then(|suffix| Format::from_str(suffix, true).ok());
    if let Some(format) = explicit {
        if let Some(extension) = extension
            && inferred.as_ref() != Some(&format)
            && (ArtifactOutputFormat::from_str(extension, true).is_ok()
                || ReactionAnimationFormat::from_str(extension, true).is_ok())
            && let Some(selected) = format.to_possible_value()
        {
            return Err(VerbCliError::ConflictingReactionFormat {
                extension: extension.to_owned(),
                format: selected.get_name().to_owned(),
            });
        }
        return Ok(format);
    }
    inferred.ok_or(missing)
}

fn write_inspection_summary(
    report: &ReactionInspection,
    stdout: &mut dyn Write,
) -> Result<(), VerbCliError> {
    use std::fmt::Write as _;

    let mut summary = format!(
        "Reaction duration {} ms across {} steps\nInitial state has {} atoms and {} bonds\n",
        report.duration_ms,
        report.steps.len(),
        report.initial.atoms.len(),
        report.initial.bonds.len(),
    );
    for step in &report.steps {
        writeln!(
            summary,
            "Step {} from {} to {} ms ({} bond changes, {} charge changes)",
            step.index + 1,
            step.start_ms,
            step.end_ms,
            step.bond_changes.len(),
            step.charge_changes.len(),
        )
        .expect("writing to a String cannot fail");
    }
    write_stdout(summary.as_bytes(), stdout)
}
