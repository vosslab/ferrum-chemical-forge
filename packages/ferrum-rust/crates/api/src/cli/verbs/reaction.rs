//! Reaction CLI presentation over the public reaction API.

use std::cell::RefCell;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

use clap::ValueEnum;
use ferrum_document::artifact_publication_v1::RetainedSourceFileGuardV1;
use ferrum_document::read_regular_file_with_origin_with_budget;

use super::input;
use super::{VerbCliError, publish_or_write, write_pretty, write_stdout};
use crate::cli::ArtifactOutputFormat;
use crate::cli::engine_bundle;
use crate::cli::reaction_args::{ReactionAnimationFormat, ReactionCommand, ReactionFrameFormat};
use crate::protocol::OPERATION_PROTOCOL_REQUEST_UTF8_BYTES_V1;
use crate::reaction::{
    self, PreparedReaction, ReactionDocument, ReactionInspection, ReactionResolver,
    ReactionSources, StructureSource,
};
use crate::transport::streams::is_standard_stream;

pub(in crate::cli) fn run(
    command: ReactionCommand,
    stdin: &mut dyn Read,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<(), VerbCliError> {
    match command {
        ReactionCommand::Schema => write_pretty(&reaction::reaction_schema(), stdout),
        ReactionCommand::Validate {
            input,
            json,
            base_dir,
        } => {
            let (prepared, _) = read_reaction(&input, base_dir.as_deref(), stdin)?;
            reaction::validate_reaction(&prepared)?;
            if json {
                write_pretty(&serde_json::json!({ "valid": true }), stdout)
            } else {
                write_stdout(b"Reaction is valid.\n", stdout)
            }
        }
        ReactionCommand::Inspect {
            input,
            json,
            at_ms,
            base_dir,
        } => {
            let (prepared, _) = read_reaction(&input, base_dir.as_deref(), stdin)?;
            if let Some(at_ms) = at_ms {
                let frame = reaction::sample_reaction(&prepared, at_ms)?;
                return if json {
                    write_pretty(&frame, stdout)
                } else {
                    write_frame_summary(&frame, stdout)
                };
            }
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
            base_dir,
        } => {
            let output = output.as_deref();
            let format = resolve_format(output, format, VerbCliError::MissingReactionFrameFormat)?;
            let (prepared, retained_source) = read_reaction(&input, base_dir.as_deref(), stdin)?;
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
            base_dir,
        } => {
            let output = output.as_deref();
            let format =
                resolve_format(output, format, VerbCliError::MissingReactionAnimationFormat)?;
            let (prepared, retained_source) = read_reaction(&input, base_dir.as_deref(), stdin)?;
            let bytes = match format {
                ReactionAnimationFormat::Webp => reaction::encode_reaction_webp(&prepared)?,
            };
            publish_or_write(output, bytes, retained_source, stdout, stderr)
        }
    }
}

fn read_reaction(
    path: &Path,
    base_dir: Option<&Path>,
    stdin: &mut dyn Read,
) -> Result<(PreparedReaction, Option<RetainedSourceFileGuardV1>), VerbCliError> {
    let limit = OPERATION_PROTOCOL_REQUEST_UTF8_BYTES_V1;
    let (text, label, source_root, retained_source) = if is_standard_stream(path) {
        let label = "standard input";
        let text = input::read_utf8_bounded(stdin, label, limit)?;
        (
            text,
            label.to_owned(),
            base_dir.map(canonical_source_root).transpose()?,
            None,
        )
    } else {
        let label = path.display().to_string();
        let (bytes, retained_source) = read_regular_file_with_origin_with_budget(path, limit)?;
        let text = String::from_utf8(bytes).map_err(|source| VerbCliError::InvalidUtf8 {
            input: label.clone(),
            source,
        })?;
        let root = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        (
            text,
            label,
            Some(canonical_source_root(root)?),
            Some(retained_source),
        )
    };
    let document = serde_json::from_str(&text).map_err(|source| VerbCliError::ReactionJson {
        input: label,
        source,
    })?;
    let resolver = match source_root {
        Some(root) => Some(CliReactionResolver::new(root)),
        None if has_cdml(&document) => {
            return Err(reaction::ReactionError::Invalid(
                "--base-dir is required when a standard-input reaction references CDML".to_owned(),
            )
            .into());
        }
        None => None,
    };
    let native_engine = has_smiles(&document)
        .then(engine_bundle::active_native_engine)
        .transpose()
        .map_err(|_| VerbCliError::ChemistryUnavailable)?;
    let empty_resolver = EmptyReactionResolver;
    let resolver: &dyn ReactionResolver = resolver
        .as_ref()
        .map_or(&empty_resolver, |resolver| resolver);
    let capabilities = match native_engine.as_ref() {
        Some(engine) => ReactionSources::new(resolver).with_chemistry(engine),
        None => ReactionSources::new(resolver),
    };
    Ok((
        reaction::prepare_reaction(document, &capabilities)?,
        retained_source,
    ))
}

fn canonical_source_root(path: &Path) -> Result<PathBuf, VerbCliError> {
    let metadata = std::fs::symlink_metadata(path).map_err(|error| {
        reaction::ReactionError::Invalid(format!(
            "reaction CDML base directory {} cannot be inspected: {error}",
            path.display()
        ))
    })?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(reaction::ReactionError::Invalid(format!(
            "reaction CDML base directory {} must be a real directory",
            path.display()
        ))
        .into());
    }
    path.canonicalize().map_err(|error| {
        reaction::ReactionError::Invalid(format!(
            "reaction CDML base directory {} cannot be resolved: {error}",
            path.display()
        ))
        .into()
    })
}

fn has_smiles(document: &ReactionDocument) -> bool {
    matches!(document.initial, StructureSource::Smiles { .. })
        || document
            .steps
            .iter()
            .any(|step| matches!(step.to, Some(StructureSource::Smiles { .. })))
}

struct CliReactionResolver {
    root: PathBuf,
    guards: RefCell<Vec<RetainedSourceFileGuardV1>>,
}

struct EmptyReactionResolver;

impl ReactionResolver for EmptyReactionResolver {
    fn resolve_cdml(&self, name: &str) -> Result<String, reaction::ReactionError> {
        Err(reaction::ReactionError::Invalid(format!(
            "reaction CDML source {name:?} requires --base-dir"
        )))
    }
}

impl CliReactionResolver {
    fn new(root: PathBuf) -> Self {
        Self {
            root,
            guards: RefCell::new(Vec::new()),
        }
    }
}

impl ReactionResolver for CliReactionResolver {
    fn resolve_cdml(&self, name: &str) -> Result<String, reaction::ReactionError> {
        let path = source_path(&self.root, name).map_err(|error| {
            reaction::ReactionError::Invalid(format!("reaction CDML source {name:?}: {error}"))
        })?;
        let (bytes, guard) = read_regular_file_with_origin_with_budget(&path, 1_048_576)
            .map_err(|error| reaction::ReactionError::Invalid(error.to_string()))?;
        let source = String::from_utf8(bytes).map_err(|error| {
            reaction::ReactionError::Invalid(format!(
                "reaction CDML source {} is not UTF-8: {error}",
                path.display()
            ))
        })?;
        self.guards.borrow_mut().push(guard);
        Ok(source)
    }
}

fn has_cdml(document: &ReactionDocument) -> bool {
    matches!(document.initial, StructureSource::Cdml { .. })
        || document
            .steps
            .iter()
            .any(|step| matches!(step.to, Some(StructureSource::Cdml { .. })))
}

fn source_path(root: &Path, name: &str) -> Result<PathBuf, VerbCliError> {
    let relative = Path::new(name);
    if relative
        .extension()
        .is_none_or(|extension| extension != "cdml")
        || relative
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(reaction::ReactionError::Invalid(format!(
            "reaction CDML source {name:?} must be a relative .cdml filename without traversal"
        ))
        .into());
    }
    let mut path = root.to_path_buf();
    for part in relative.components() {
        let Component::Normal(name) = part else {
            unreachable!("validated only normal source path components")
        };
        path.push(name);
        let metadata = std::fs::symlink_metadata(&path).map_err(|error| {
            reaction::ReactionError::Invalid(format!(
                "reaction CDML source {} cannot be inspected: {error}",
                path.display()
            ))
        })?;
        if metadata.file_type().is_symlink() {
            return Err(reaction::ReactionError::Invalid(format!(
                "reaction CDML source {} cannot traverse symbolic links",
                path.display()
            ))
            .into());
        }
    }
    Ok(path)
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

fn write_frame_summary(
    frame: &reaction::ReactionFrame,
    stdout: &mut dyn Write,
) -> Result<(), VerbCliError> {
    let summary = format!(
        "Frame at {} ms has {} atoms and {} bonds\n",
        frame.at_ms,
        frame.atoms.len(),
        frame.bonds.len(),
    );
    write_stdout(summary.as_bytes(), stdout)
}
