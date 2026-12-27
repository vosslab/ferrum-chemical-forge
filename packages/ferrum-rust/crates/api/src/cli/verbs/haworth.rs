//! Haworth projection from configured sugar codes and carbohydrate SMILES.

use std::io::Write;
use std::path::Path;

use super::{VerbCliError, publish_or_write};
use crate::cli::commands::{HaworthAnomer, HaworthRing};
use crate::sugar_projection::{
    AnomerV1, RingForm, SugarProjectionStyleV1, render_sugar_projection_graph_svg_v1,
    sugar_code_graph_v1, sugar_projection_graph_cdml_v1,
};
use ferrum_chemistry::MolGraph;

pub(crate) fn code_graph(
    code: &str,
    ring: HaworthRing,
    anomer: HaworthAnomer,
) -> Result<MolGraph, VerbCliError> {
    let form = match ring {
        HaworthRing::Furanose => RingForm::Furanose,
        HaworthRing::Pyranose => RingForm::Pyranose,
    };
    let configuration = match anomer {
        HaworthAnomer::Alpha => AnomerV1::Alpha,
        HaworthAnomer::Beta => AnomerV1::Beta,
    };
    sugar_code_graph_v1(code, form, configuration)
        .map_err(|error| VerbCliError::SugarProjection(error.to_string()))
}

pub(crate) fn publish_graph(
    graph: &MolGraph,
    cdml: bool,
    output: Option<&Path>,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<(), VerbCliError> {
    let style = SugarProjectionStyleV1::Haworth;
    let source = if cdml {
        sugar_projection_graph_cdml_v1(graph, style).map_err(Into::into)
    } else {
        render_sugar_projection_graph_svg_v1(graph, style)
    }
    .map_err(|error| VerbCliError::SugarProjection(error.to_string()))?;
    publish_or_write(output, source.into_bytes(), None, stdout, stderr)
}
