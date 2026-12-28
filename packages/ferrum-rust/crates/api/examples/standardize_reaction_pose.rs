//! Preview or apply the standard bond scale to authored CDML reaction poses.

#[path = "support/refine/source.rs"]
mod source;

use std::{
    collections::BTreeMap,
    error::Error,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::Parser;
use ferrum_api::reaction::{self, ReactionCanvas};
use tempfile::NamedTempFile;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Parser)]
#[command(about = "Preview or apply the standard bond scale to CDML reaction poses")]
struct Args {
    /// Desired heavy-atom bond length in points.
    #[arg(long)]
    bond_length: f64,
    /// Apply the proposed coordinates to the input files.
    #[arg(long)]
    write: bool,
    /// Authored CDML pose files.
    #[arg(required = true, value_name = "CDML")]
    files: Vec<PathBuf>,
}

struct Proposal {
    original: String,
    updated: String,
    positions: BTreeMap<String, [f64; 2]>,
}

impl Proposal {
    fn prepare(path: &Path, canvas: &ReactionCanvas, bond_length: f64) -> Result<Self> {
        let original = fs::read_to_string(path)?;
        let positions = reaction::standardize_reaction_pose(&original, canvas, bond_length)?;
        let updated = source::update_cdml(&original, &positions)?;
        Ok(Self {
            original,
            updated,
            positions,
        })
    }

    fn apply(&self, path: &Path) -> Result<()> {
        let metadata = fs::symlink_metadata(path)?;
        if !metadata.is_file() || fs::read_to_string(path)? != self.original {
            return Err(io::Error::other("input must still be the same regular CDML file").into());
        }
        let directory = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let mut staged = NamedTempFile::new_in(directory)?;
        staged.write_all(self.updated.as_bytes())?;
        staged.as_file().set_permissions(metadata.permissions())?;
        staged.as_file().sync_all()?;
        staged.persist(path)?;
        Ok(())
    }
}

fn run(args: &Args) -> Result<()> {
    let canvas = ReactionCanvas {
        width: 4096,
        height: 4096,
        ..ReactionCanvas::default()
    };
    let proposals = args
        .files
        .iter()
        .map(|path| {
            Proposal::prepare(path, &canvas, args.bond_length)
                .map_err(|error| io::Error::other(format!("{}: {error}", path.display())))
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;

    for (path, proposal) in args.files.iter().zip(proposals) {
        if proposal.original == proposal.updated {
            println!("Already standardized {}", path.display());
        } else if args.write {
            proposal
                .apply(path)
                .map_err(|error| io::Error::other(format!("{}: {error}", path.display())))?;
            println!("Wrote {}", path.display());
        } else {
            println!("Proposed coordinates for {} (points)", path.display());
            for (atom, [x, y]) in proposal.positions {
                println!("{atom}\t{x}\t{y}");
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    if let Err(error) = run(&Args::parse()) {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
