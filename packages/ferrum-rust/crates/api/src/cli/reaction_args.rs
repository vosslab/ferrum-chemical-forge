//! Argument definitions for reaction animation commands.

use std::path::PathBuf;

use clap::{Subcommand, ValueEnum};

#[derive(Debug, Subcommand)]
pub(crate) enum ReactionCommand {
    /// Print the generated reaction document JSON Schema.
    #[command(after_help = "Example\n  ferrum reaction schema")]
    Schema,
    /// Validate a reaction's authored steps and playback frames.
    #[command(after_help = "Example\n  ferrum reaction validate hydration.json")]
    Validate {
        /// Input reaction JSON path, or `-` for standard input.
        input: PathBuf,
        /// Emit the successful validation result as JSON.
        #[arg(long)]
        json: bool,
        /// Base directory used to resolve CDML filenames when input is standard input.
        #[arg(long, value_name = "DIRECTORY")]
        base_dir: Option<PathBuf>,
    },
    /// Report a reaction's timeline and prepared states.
    #[command(after_help = "Example\n  ferrum reaction inspect hydration.json --json")]
    Inspect {
        /// Input reaction JSON path, or `-` for standard input.
        input: PathBuf,
        /// Emit the full JSON inspection report.
        #[arg(long)]
        json: bool,
        /// Sample and report one prepared frame at this timestamp.
        #[arg(long)]
        at_ms: Option<u32>,
        /// Base directory used to resolve CDML filenames when input is standard input.
        #[arg(long, value_name = "DIRECTORY")]
        base_dir: Option<PathBuf>,
    },
    /// Render one reaction frame as SVG or PNG.
    #[command(
        after_help = "Example\n  ferrum reaction render hydration.json --at-ms 1200 -o frame.svg"
    )]
    Render {
        /// Input reaction JSON path, or `-` for standard input.
        input: PathBuf,
        /// Timestamp from the start of the reaction in milliseconds.
        #[arg(long)]
        at_ms: u32,
        /// New artifact path, or `-` for standard output (also the default).
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Artifact format. Required for stdout, otherwise inferred from the output extension.
        #[arg(long = "to", value_enum)]
        format: Option<ReactionFrameFormat>,
        /// Base directory used to resolve CDML filenames when input is standard input.
        #[arg(long, value_name = "DIRECTORY")]
        base_dir: Option<PathBuf>,
    },
    /// Encode the reaction as a looping WebP animation.
    #[command(after_help = "Example\n  ferrum reaction animate hydration.json -o reaction.webp")]
    Animate {
        /// Input reaction JSON path, or `-` for standard input.
        input: PathBuf,
        /// New artifact path, or `-` for standard output (also the default).
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Animation format. Required for stdout, otherwise inferred from the output extension.
        #[arg(long = "to", value_enum)]
        format: Option<ReactionAnimationFormat>,
        /// Base directory used to resolve CDML filenames when input is standard input.
        #[arg(long, value_name = "DIRECTORY")]
        base_dir: Option<PathBuf>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub(crate) enum ReactionFrameFormat {
    Svg,
    Png,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub(crate) enum ReactionAnimationFormat {
    Webp,
}
