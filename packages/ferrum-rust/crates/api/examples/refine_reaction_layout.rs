//! Preview or apply a seeded layout for the final energetic cleavage in a CDML reaction.

#[path = "support/refine/anneal.rs"]
mod anneal;
#[path = "support/refine/author.rs"]
mod author;
#[path = "support/refine/model.rs"]
mod model;
#[path = "support/refine/score.rs"]
mod score;
#[path = "support/refine/script.rs"]
mod script;
#[path = "support/refine/source.rs"]
mod source;

use std::{path::PathBuf, process::ExitCode};

use clap::Parser;

#[derive(Parser)]
#[command(about = "Preview an improved layout for the final energetic cleavage in a CDML reaction")]
struct Args {
    /// Authored Ferrum reaction JSON file.
    reaction: PathBuf,
    /// Permit a substituent to rotate around a single, acyclic bond.
    #[arg(long, value_name = "PIVOT:BRANCH")]
    swing: Vec<String>,
    /// Seed for the deterministic layout search.
    #[arg(long, default_value_t = 26)]
    seed: u64,
    /// Apply the validated layout to the input files.
    #[arg(long)]
    write: bool,
}

fn main() -> ExitCode {
    let args = Args::parse();
    if let Err(error) = author::run(&args.reaction, &args.swing, args.seed, args.write) {
        eprintln!("{}: {error}", args.reaction.display());
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
