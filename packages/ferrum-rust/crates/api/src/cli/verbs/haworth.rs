//! `ferrum haworth` renders an isomeric carbohydrate SMILES as a Haworth SVG.

use std::io::{Read, Write};
use std::path::Path;

use crate::sugar_projection::SugarProjectionStyleV1;
use ferrum_domain::haworth::build_direct_haworth_from_text_smiles_v1;
use ferrum_geometry::{MoleculePlacementV1, Point2};
use ferrum_render::{
    DirectGlycosidicHaworthRenderRequestV1, PositiveFinite, RenderPaintV3, RenderProvenance,
    RenderRevision, SvgViewportV1, lower_direct_glycosidic_haworth_v1,
    render_direct_glycosidic_haworth_to_svg_v1,
};

use super::{VerbCliError, publish_or_write, sugar};

const BOND_LENGTH: f64 = 40.0;

pub(crate) fn run(
    cdml: bool,
    input: &str,
    output: Option<&Path>,
    stdin: &mut dyn Read,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<(), VerbCliError> {
    let smiles = sugar::read_smiles(input, stdin)?;
    if cdml {
        let engine = crate::cli::engine_bundle::active_native_engine()
            .map_err(|_| VerbCliError::ChemistryUnavailable)?;
        let molecule = ferrum_chemistry::ChemEngine::smiles_to_molecule(&engine, &smiles)
            .map_err(|error| VerbCliError::SugarProjection(error.to_string()))?;
        let source = crate::sugar_projection::sugar_projection_graph_cdml_v1(
            molecule.molecule(),
            SugarProjectionStyleV1::Haworth,
        )
        .map_err(|error| VerbCliError::SugarProjection(error.to_string()))?;
        return publish_or_write(output, source.into_bytes(), None, stdout, stderr);
    }
    let placement = MoleculePlacementV1::new(
        BOND_LENGTH,
        Point2::new(0.0, 0.0).expect("fixed Haworth anchor is finite"),
    )
    .expect("fixed Haworth placement is valid");
    let prepared = match build_direct_haworth_from_text_smiles_v1(&smiles, placement) {
        Ok(prepared) => prepared,
        Err(_) => {
            return sugar::run_smiles(
                &smiles,
                SugarProjectionStyleV1::Haworth,
                output,
                stdout,
                stderr,
            );
        }
    };
    let request = DirectGlycosidicHaworthRenderRequestV1::new(
        RenderProvenance::new(
            RenderRevision::new(0).expect("zero is a valid detached revision"),
            [0; 32],
        ),
        prepared.receipt().source_spec().clone(),
        RenderPaintV3::document_foreground(),
        PositiveFinite::new(1.0).expect("fixed line width is valid"),
        PositiveFinite::new(5.0).expect("fixed wedge width is valid"),
    );
    let plan = lower_direct_glycosidic_haworth_v1(&request)
        .map_err(|error| VerbCliError::HaworthRender(error.to_string()))?;
    let svg = render_direct_glycosidic_haworth_to_svg_v1(
        &plan,
        SvgViewportV1::new(-160.0, -120.0, 320.0, 240.0).expect("fixed Haworth viewport is valid"),
    )
    .map_err(|error| VerbCliError::HaworthRender(error.to_string()))?;
    publish_or_write(output, svg.into_string().into_bytes(), None, stdout, stderr)
}

#[cfg(test)]
mod tests {
    use super::run;

    const DIRECT_GLYCOSIDE: &str = "O1CCCCC1OC2CCCCO2";

    #[test]
    fn direct_smiles_renders_deterministic_svg_to_standard_output() {
        let mut first = Vec::new();
        let mut stderr = Vec::new();
        run(
            false,
            DIRECT_GLYCOSIDE,
            None,
            &mut std::io::empty(),
            &mut first,
            &mut stderr,
        )
        .expect("render succeeds");
        let mut second = Vec::new();
        run(
            false,
            DIRECT_GLYCOSIDE,
            None,
            &mut std::io::empty(),
            &mut second,
            &mut stderr,
        )
        .expect("second render succeeds");
        assert_eq!(first, second);
        assert!(first.starts_with(b"<svg"));
        assert!(stderr.is_empty());
    }

    #[test]
    fn standard_input_is_accepted_without_an_engine_bundle() {
        let mut stdin = DIRECT_GLYCOSIDE.as_bytes();
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        run(false, "-", None, &mut stdin, &mut stdout, &mut stderr).expect("stdin render succeeds");
        assert!(stdout.starts_with(b"<svg"));
        assert!(stderr.is_empty());
    }

    #[test]
    fn nonlegacy_input_requires_the_native_graph_engine() {
        let error = run(
            false,
            "C=O",
            None,
            &mut std::io::empty(),
            &mut Vec::new(),
            &mut Vec::new(),
        )
        .expect_err("nonlegacy input needs graph decoding");
        assert!(matches!(error, super::VerbCliError::ChemistryUnavailable));
    }
}
