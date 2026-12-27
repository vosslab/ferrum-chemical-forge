use std::io::{Read, Write};

use super::commands::{Cli, Command, DocumentCommand, ProtocolCommand};
use crate::cli::protocol::{run_named_document_protocol, run_protocol, write_protocol_schema};
use crate::cli::verbs::{
    convert, coords, document_export, document_export_sdf, formats, haworth, inspect,
    inspect_graph, open, reaction, render, rewrite, sugar, validate,
};
use crate::interchange_import_v1::{InterchangeFormatDescriptorV1, InterchangeFormatRegistryV1};
use crate::transport::errors::CliError;

/// Execute accepted CLI arguments with caller-owned standard streams.
pub fn run(
    cli: Cli,
    stdin: &mut dyn Read,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<(), CliError> {
    match cli.command {
        Command::DocumentMoleculeHydrogenMaterialize { request } => {
            Ok(run_protocol(&request, None, stdin, stdout, stderr)?)
        }
        Command::DocumentAtomOxidationObserve { request } => {
            Ok(run_protocol(&request, None, stdin, stdout, stderr)?)
        }
        Command::Inspect {
            document,
            input_format: _,
            json,
        } => Ok(inspect::run(&document, json, stdin, stdout, stderr)?),
        Command::Validate {
            document,
            input_format: _,
            level,
            json,
        } => Ok(validate::run(
            &document, level, json, stdin, stdout, stderr,
        )?),
        Command::Rewrite {
            document,
            output,
            input_format: _,
            output_format: _,
            json,
        } => Ok(rewrite::run(
            &document,
            output.as_deref(),
            json,
            stdin,
            stdout,
            stderr,
        )?),
        Command::Render {
            document,
            output,
            input_format: _,
            output_format,
            atom_highlights,
            bond_highlights,
            skeletal,
            json,
        } => Ok(render::run(
            render::RenderOptions {
                input: &document,
                output: output.as_deref(),
                output_format,
                atom_highlights: &atom_highlights,
                bond_highlights: &bond_highlights,
                skeletal,
                json,
            },
            stdin,
            stdout,
            stderr,
        )?),
        Command::Convert {
            input,
            output,
            input_format,
            output_format,
            json,
        } => Ok(convert::run(
            convert::ConvertOptions {
                input,
                output,
                input_format,
                output_format,
                json,
            },
            stdin,
            stdout,
            stderr,
        )?),
        Command::InspectGraph {
            input,
            input_format,
            json,
        } => Ok(inspect_graph::run(
            &input,
            &input_format,
            json,
            stdin,
            stdout,
            stderr,
        )?),
        Command::Formats { json } => Ok(formats::run(json, stdout)?),
        Command::Coords {
            document,
            output,
            json,
        } => Ok(coords::run(
            &document,
            output.as_deref(),
            json,
            stdin,
            stdout,
            stderr,
        )?),
        Command::Haworth {
            smiles,
            sugar_code,
            ring,
            anomer,
            output,
            cdml,
        } => {
            let output = output.as_deref();
            match (smiles, sugar_code, ring, anomer) {
                (Some(input), None, None, None) => {
                    let decoded = sugar::decode_smiles(&input, stdin)?;
                    Ok(haworth::publish_graph(
                        decoded.molecule(),
                        cdml,
                        output,
                        stdout,
                        stderr,
                    )?)
                }
                (None, Some(code), Some(ring), Some(anomer)) => {
                    let graph = haworth::code_graph(&code, ring, anomer)?;
                    Ok(haworth::publish_graph(
                        &graph, cdml, output, stdout, stderr,
                    )?)
                }
                _ => Err(super::verbs::VerbCliError::SugarProjection(
                    "supply SMILES or a sugar code with ring and anomer".into(),
                )
                .into()),
            }
        }
        Command::Fischer { smiles, output } => Ok(sugar::run(
            &smiles,
            crate::sugar_projection::SugarProjectionStyleV1::Fischer,
            output.as_deref(),
            stdin,
            stdout,
            stderr,
        )?),
        Command::Chair { smiles, output } => Ok(sugar::run(
            &smiles,
            crate::sugar_projection::SugarProjectionStyleV1::Chair,
            output.as_deref(),
            stdin,
            stdout,
            stderr,
        )?),
        Command::Open {
            input,
            format,
            output,
            json,
        } => {
            let descriptor = interchange_open_descriptor_for_input(&input, format.as_deref())
                .map_err(crate::cli::verbs::VerbCliError::InterchangeImportRefusal)?;
            Ok(open::run(
                &input, &output, descriptor, json, stdin, stdout, stderr,
            )?)
        }
        Command::Protocol { command } => match command {
            ProtocolCommand::Schema => Ok(write_protocol_schema(stdout)?),
            ProtocolCommand::Run { input, output } => Ok(run_protocol(
                &input,
                output.as_deref(),
                stdin,
                stdout,
                stderr,
            )?),
        },
        Command::Document { command } => match command {
            DocumentCommand::Export {
                input,
                molecule_id,
                format,
                output,
            } => Ok(document_export::run(
                &input,
                &molecule_id,
                format,
                output.as_deref(),
                stdin,
                stdout,
                stderr,
            )?),
            DocumentCommand::ExportSdf {
                input,
                molecule_ids,
                version,
                output,
            } => Ok(document_export_sdf::run(
                &input,
                &molecule_ids,
                version,
                &output,
                stdin,
                stdout,
                stderr,
            )?),
            DocumentCommand::Command { command } => {
                let (expected_operation, input, output) = command.into_protocol_request();
                Ok(run_named_document_protocol(
                    expected_operation,
                    &input,
                    output.as_deref(),
                    stdin,
                    stdout,
                    stderr,
                )?)
            }
        },
        Command::Reaction { command } => Ok(reaction::run(command, stdin, stdout, stderr)?),
    }
}

pub(super) fn interchange_open_descriptor_for_input(
    input: &std::path::Path,
    format: Option<&str>,
) -> Result<&'static InterchangeFormatDescriptorV1, crate::InterchangeImportRefusalV1> {
    if let Some(alias) = format {
        return InterchangeFormatRegistryV1::lookup_input_alias(alias);
    }
    let suffix = input
        .extension()
        .and_then(std::ffi::OsStr::to_str)
        .map(|extension| format!(".{extension}"))
        .ok_or_else(|| {
            crate::InterchangeImportRefusalV1::for_reason(
                crate::InterchangeImportRefusalReasonV1::FormatAliasUnsupported,
            )
        })?;
    InterchangeFormatRegistryV1::lookup_input_suffix(&suffix)
}
