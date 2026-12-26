//! Capture every public API animation sample for independent raster auditing.
//!
//! From the Rust workspace, run `cargo run --release --locked -p ferrum-api
//! --example reaction_audit -- ../../examples/reactions /private/tmp/reaction-audit`.

use std::{
    collections::BTreeMap,
    error::Error,
    fs, io,
    path::{Path, PathBuf},
};

use ferrum_api::reaction::{self, ReactionDocument, ReactionSources, StructureSource};
use serde::Serialize;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Serialize)]
struct CaptureSummary {
    reactions: Vec<ReactionCapture>,
    skipped_smiles: Vec<String>,
}

#[derive(Serialize)]
struct ReactionCapture {
    name: String,
    sample_times_ms: Vec<u32>,
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [input, output] = args.as_slice() else {
        return Err(
            io::Error::other("usage: reaction_audit INPUT_DIRECTORY OUTPUT_DIRECTORY").into(),
        );
    };
    let input = Path::new(input);
    let output = Path::new(output);
    fs::create_dir_all(output)?;

    let source_text = read_sources(input)?;
    let mut reactions = Vec::new();
    let mut skipped_smiles = Vec::new();
    for path in reaction_scripts(input)? {
        let name = path
            .file_stem()
            .and_then(|value| value.to_str())
            .ok_or_else(|| io::Error::other("reaction script filename is not UTF-8"))?
            .to_owned();
        let document: ReactionDocument = serde_json::from_slice(&fs::read(&path)?)?;
        if uses_smiles(&document) {
            skipped_smiles.push(name);
            continue;
        }
        reactions.push(capture(&name, document, &source_text, output)?);
    }
    let summary = CaptureSummary {
        reactions,
        skipped_smiles,
    };
    fs::write(
        output.join("capture_summary.json"),
        serde_json::to_vec_pretty(&summary)?,
    )?;
    Ok(())
}

fn capture(
    name: &str,
    document: ReactionDocument,
    source_text: &BTreeMap<String, String>,
    output: &Path,
) -> Result<ReactionCapture> {
    let sources = ReactionSources::new(source_text);
    let reaction = reaction::prepare_reaction(document, &sources)?;
    reaction::validate_reaction(&reaction)?;
    let sample_times_ms = reaction.sample_times_ms();
    let reaction_output = output.join(name);
    fs::create_dir_all(&reaction_output)?;
    for at_ms in &sample_times_ms {
        let frame = reaction::sample_reaction(&reaction, *at_ms)?;
        fs::write(
            reaction_output.join(format!("{at_ms:08}ms.json")),
            serde_json::to_vec_pretty(&frame)?,
        )?;
        fs::write(
            reaction_output.join(format!("{at_ms:08}ms.svg")),
            reaction::render_reaction_svg(&frame)?,
        )?;
    }
    Ok(ReactionCapture {
        name: name.to_owned(),
        sample_times_ms,
    })
}

fn reaction_scripts(input: &Path) -> Result<Vec<PathBuf>> {
    let mut scripts = fs::read_dir(input)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<std::result::Result<Vec<_>, _>>()?
        .into_iter()
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect::<Vec<_>>();
    scripts.sort();
    Ok(scripts)
}

fn uses_smiles(document: &ReactionDocument) -> bool {
    matches!(document.initial, StructureSource::Smiles { .. })
        || document
            .steps
            .iter()
            .any(|step| matches!(step.to, Some(StructureSource::Smiles { .. })))
}

fn read_sources(input: &Path) -> Result<BTreeMap<String, String>> {
    let directory = input.join("structures");
    let mut sources = BTreeMap::new();
    for entry in fs::read_dir(&directory)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().is_none_or(|extension| extension != "cdml") {
            continue;
        }
        let filename = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| io::Error::other("reaction source filename is not UTF-8"))?;
        sources.insert(format!("structures/{filename}"), fs::read_to_string(path)?);
    }
    Ok(sources)
}
