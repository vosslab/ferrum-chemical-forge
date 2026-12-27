//! Graph-derived carbohydrate projections rendered through CDML.

use ferrum_chemistry::{ChemEngine, ChemistryError, MolGraph};
use ferrum_document::{
    DocumentSession, DocumentSvgArtifactErrorV1, compose_complete_document_render_plan_v1,
};
pub use ferrum_document::{
    SugarProjectionCdmlErrorV1, SugarProjectionStyleV1, sugar_projection_graph_cdml_v1,
};
pub use ferrum_domain::haworth::RingForm;
pub use ferrum_domain::sugar_projection::{AnomerV1, SugarCodeErrorV1, sugar_code_graph_v1};
use ferrum_render::{
    LOCAL_SVG_COMPLETED_BYTES_V1, SvgOutputBudgetV1, fit_document_render_plan_to_content_v1,
    render_document_plan_to_svg_with_budget_v1,
};
use thiserror::Error;

/// Failure while preparing a graph-preserving carbohydrate SVG.
#[derive(Debug, Error)]
pub enum SugarProjectionErrorV1 {
    /// The selected chemistry engine rejected the supplied SMILES.
    #[error("could not decode carbohydrate SMILES: {0}")]
    Chemistry(#[from] ChemistryError),
    /// The source or its layout could not be represented in editable CDML.
    #[error(transparent)]
    Projection(#[from] SugarProjectionCdmlErrorV1),
    /// The complete graph-preserving CDML document could not be admitted.
    #[error("could not prepare carbohydrate document: {0}")]
    Document(#[from] ferrum_document::DocumentSessionError),
    /// The standard Ferrum renderer refused the admitted document.
    #[error("could not render carbohydrate SVG: {0}")]
    Render(#[from] ferrum_document::DocumentSvgArtifactErrorV1),
    /// The verified ink bounds could not form a fitted viewport.
    #[error("could not fit carbohydrate drawing: {0}")]
    Bounds(#[from] ferrum_render::DocumentContentBoundsErrorV1),
    /// SVG generation failed or exceeded the local byte budget.
    #[error("could not publish carbohydrate SVG: {0}")]
    Svg(#[from] ferrum_render::SvgRenderError),
}

/// Decode isomeric SMILES and render it with the selected sugar convention.
pub fn render_sugar_projection_svg_v1(
    engine: &impl ChemEngine,
    smiles: &str,
    style: SugarProjectionStyleV1,
) -> Result<String, SugarProjectionErrorV1> {
    let molecule = engine.smiles_to_molecule(smiles)?;
    render_sugar_projection_graph_svg_v1(molecule.molecule(), style)
}

/// Render a complete source graph while preserving every original graph bond.
pub fn render_sugar_projection_graph_svg_v1(
    graph: &MolGraph,
    style: SugarProjectionStyleV1,
) -> Result<String, SugarProjectionErrorV1> {
    let session = DocumentSession::load(&sugar_projection_graph_cdml_v1(graph, style)?)?;
    let plan = compose_complete_document_render_plan_v1(&session, 0)
        .map_err(DocumentSvgArtifactErrorV1::Plan)?;
    let budget = SvgOutputBudgetV1::new(LOCAL_SVG_COMPLETED_BYTES_V1)?;
    let fitted = fit_document_render_plan_to_content_v1(&plan)?;
    let artifact = render_document_plan_to_svg_with_budget_v1(&fitted, budget)?;
    Ok(artifact.into_artifact().into_string())
}
