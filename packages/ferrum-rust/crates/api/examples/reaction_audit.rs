//! Audit authored example poses and capture every public API animation sample.
//!
//! From the Rust workspace, run `cargo run --release --locked -p ferrum-api
//! --example reaction_audit -- ../../examples/reactions /private/tmp/reaction-audit`.

#[path = "support/authored_pose_audit.rs"]
mod authored_pose_audit;

use std::{
    error::Error,
    fs, io,
    path::{Path, PathBuf},
};

use ferrum_api::reaction::{
    self, PreparedReaction, ReactionDocument, ReactionSources, StructureSource,
};
use serde::Serialize;

use authored_pose_audit::{AuthoredBondRatios, audit_authored_poses};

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
    authored_bond_ratios: AuthoredBondRatios,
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
    let read = |name: &str| {
        fs::read_to_string(input.join(name))
            .map_err(|error| reaction::ReactionError::Invalid(format!("{name}: {error}")))
    };
    let sources = ReactionSources::new(&read);
    let mut authored_reactions = Vec::new();
    let mut skipped_smiles = Vec::new();
    let mut preparation_failures = 0;
    let mut violations = 0;
    for path in reaction_scripts(input)? {
        let name = path
            .file_stem()
            .and_then(|value| value.to_str())
            .ok_or_else(|| io::Error::other("reaction script filename is not UTF-8"))?
            .to_owned();
        let document: ReactionDocument = serde_json::from_slice(&fs::read(&path)?)?;
        if document
            .structures()
            .any(|source| matches!(source, StructureSource::Smiles { .. }))
        {
            skipped_smiles.push(name);
            continue;
        }
        let prepared = match reaction::prepare_reaction(document, &sources) {
            Ok(prepared) => prepared,
            Err(error) => {
                eprintln!("{}: {error}", path.display());
                preparation_failures += 1;
                continue;
            }
        };
        let (ratios, outliers) = audit_authored_poses(&name, input, &prepared);
        violations += outliers;
        authored_reactions.push((name, prepared, ratios));
    }
    if preparation_failures != 0 || violations != 0 {
        return Err(io::Error::other(format!(
            "{preparation_failures} preparation failures and {violations} authored bond ratios outside range"
        ))
        .into());
    }

    fs::create_dir_all(output)?;
    let reactions = authored_reactions
        .into_iter()
        .map(|(name, prepared, ratios)| capture(name, &prepared, ratios, output))
        .collect::<Result<_>>()?;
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
    name: String,
    reaction: &PreparedReaction,
    authored_bond_ratios: AuthoredBondRatios,
    output: &Path,
) -> Result<ReactionCapture> {
    reaction::validate_reaction(reaction)?;
    let sample_times_ms = reaction.sample_times_ms();
    let reaction_output = output.join(&name);
    fs::create_dir_all(&reaction_output)?;
    for at_ms in &sample_times_ms {
        let frame = reaction::sample_reaction(reaction, *at_ms)?;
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
        name,
        sample_times_ms,
        authored_bond_ratios,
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
