//! Shared CLI bridge for graph-derived carbohydrate projection commands.

use std::io::{Read, Write};
use std::path::Path;

use super::{VerbCliError, publish_or_write};
use crate::cli::engine_bundle;
use crate::sugar_projection::{SugarProjectionStyleV1, render_sugar_projection_graph_svg_v1};
use ferrum_chemistry::SmilesMolecule;

const INPUT_LIMIT: usize = 4_096;

pub(crate) fn run(
    input: &str,
    style: SugarProjectionStyleV1,
    output: Option<&Path>,
    stdin: &mut dyn Read,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<(), VerbCliError> {
    let molecule = decode_smiles(input, stdin)?;
    let svg = render_sugar_projection_graph_svg_v1(molecule.molecule(), style)
        .map_err(|error| VerbCliError::SugarProjection(error.to_string()))?;
    publish_or_write(output, svg.into_bytes(), None, stdout, stderr)
}

pub(crate) fn decode_smiles(
    input: &str,
    stdin: &mut dyn Read,
) -> Result<SmilesMolecule, VerbCliError> {
    let smiles = read_smiles(input, stdin)?;
    let engine =
        engine_bundle::active_native_engine().map_err(|_| VerbCliError::ChemistryUnavailable)?;
    engine
        .smiles_to_molecule(&smiles)
        .map_err(|error| VerbCliError::SugarProjection(error.to_string()))
}

fn read_smiles(input: &str, stdin: &mut dyn Read) -> Result<String, VerbCliError> {
    if input != "-" {
        return Ok(input.to_owned());
    }
    let mut bytes = Vec::new();
    stdin
        .take(
            u64::try_from(INPUT_LIMIT)
                .expect("input bound fits u64")
                .saturating_add(1),
        )
        .read_to_end(&mut bytes)
        .map_err(|source| VerbCliError::Input {
            input: "standard input".to_owned(),
            source,
        })?;
    if bytes.len() > INPUT_LIMIT {
        return Err(VerbCliError::InputTooLarge {
            input: "standard input".to_owned(),
            limit: INPUT_LIMIT,
        });
    }
    String::from_utf8(bytes).map_err(|source| VerbCliError::InvalidUtf8 {
        input: "standard input".to_owned(),
        source,
    })
}
