//! Graph-derived carbohydrate projections rendered through CDML.

use ferrum_chemistry::{BondOrder, ChemEngine, ChemistryError, MolGraph};
use ferrum_document::{
    DocumentSession, DocumentSvgArtifactErrorV1, compose_complete_document_render_plan_v1,
    render_document_session_to_svg_v1,
};
use ferrum_domain::sugar_projection::{Layout, chair, cyclic, fischer};
use ferrum_render::{
    DocumentRenderContentV1, DocumentRenderOutcomeV1, DocumentRenderPlanV1,
    LOCAL_SVG_COMPLETED_BYTES_V1, SvgOutputBudgetV1,
};
use thiserror::Error;

/// Conventional drawing form for a carbohydrate graph.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SugarProjectionStyleV1 {
    /// Cyclic Haworth form with its near ring edge emphasized.
    Haworth,
    /// Open-chain Fischer form.
    Fischer,
    /// Six-membered chair form.
    Chair,
}

/// Failure while preparing a graph-preserving carbohydrate SVG.
#[derive(Debug, Error)]
pub enum SugarProjectionErrorV1 {
    /// The selected chemistry engine rejected the supplied SMILES.
    #[error("could not decode carbohydrate SMILES: {0}")]
    Chemistry(#[from] ChemistryError),
    /// The graph is outside the selected conventional projection profile.
    #[error("{0}")]
    Projection(String),
    /// Source-indexed coordinates or near-side bonds were invalid.
    #[error("projection layout is invalid: {0}")]
    Layout(String),
    /// The complete graph-preserving CDML document could not be admitted.
    #[error("could not prepare carbohydrate document: {0}")]
    Document(#[from] ferrum_document::DocumentSessionError),
    /// The standard Ferrum renderer refused the admitted document.
    #[error("could not render carbohydrate SVG: {0}")]
    Render(#[from] ferrum_document::DocumentSvgArtifactErrorV1),
    /// The renderer omitted at least one document root.
    #[error("renderer omitted projection content: {0}")]
    IncompleteRender(String),
    /// The local completed-SVG byte budget could not be created.
    #[error("could not create SVG output budget: {0}")]
    OutputBudget(#[from] ferrum_render::SvgRenderError),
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
    let layout = match style {
        SugarProjectionStyleV1::Haworth => cyclic::haworth(graph),
        SugarProjectionStyleV1::Fischer => fischer::fischer(graph),
        SugarProjectionStyleV1::Chair => chair::chair(graph),
    }
    .map_err(SugarProjectionErrorV1::Projection)?;
    let session = DocumentSession::load(&projection_cdml_v1(graph, &layout)?)?;
    let plan = compose_complete_document_render_plan_v1(&session, 0)
        .map_err(DocumentSvgArtifactErrorV1::Plan)?;
    require_complete_projection_plan(&plan)?;
    let budget = SvgOutputBudgetV1::new(LOCAL_SVG_COMPLETED_BYTES_V1)?;
    let artifact = render_document_session_to_svg_v1(&session, 0, budget)?;
    Ok(artifact.into_artifact().into_string())
}

/// Refuse every plan that would publish a partial carbohydrate projection.
///
/// The whole-document composer already rejects omitted roots. Molecule-local
/// plan and member diagnostics need the same publication boundary because an
/// omitted bond otherwise leaves the SVG chemically misleading.
fn require_complete_projection_plan(
    plan: &DocumentRenderPlanV1,
) -> Result<(), SugarProjectionErrorV1> {
    let mut omissions = Vec::new();
    for outcome in plan.outcomes() {
        let DocumentRenderOutcomeV1::Root(root) = outcome else {
            omissions.push("document root".to_owned());
            continue;
        };
        let DocumentRenderContentV1::Molecule(content) = root.content() else {
            continue;
        };
        omissions.extend(
            content
                .plan()
                .issues()
                .iter()
                .map(|issue| format!("molecule target {:?}", issue.kind())),
        );
        omissions.extend(
            content
                .member_issues()
                .iter()
                .map(|issue| format!("molecule member {:?}: {}", issue.code(), issue.detail())),
        );
    }
    if omissions.is_empty() {
        return Ok(());
    }
    Err(SugarProjectionErrorV1::IncompleteRender(
        omissions.join(", "),
    ))
}

fn projection_cdml_v1(graph: &MolGraph, layout: &Layout) -> Result<String, SugarProjectionErrorV1> {
    validate_layout(graph, layout)?;
    let transform = ProjectionTransform::new(&layout.points, &layout.hydrogens);
    let mut output =
        String::from("<cdml xmlns=\"urn:ferrum:cdml\" version=\"26.07\"><molecule id=\"sugar\">");
    for (index, atom) in graph.atoms().iter().enumerate() {
        output.push_str("<atom id=\"a");
        output.push_str(&index.to_string());
        output.push_str("\" name=\"");
        output.push_str(atom.atomic_number().symbol());
        output.push('\"');
        if let Some(charge) = atom.formal_charge().filter(|charge| *charge != 0) {
            output.push_str(" charge=\"");
            output.push_str(&charge.to_string());
            output.push('\"');
        }
        if let Some(count) = displayed_hydrogens(graph, layout, index) {
            output.push_str(" explicit_hydrogens=\"");
            output.push_str(&count.to_string());
            output.push_str("\" hydrogens=\"on\"");
        }
        point_xml(&mut output, transform.apply(layout.points[index]));
        output.push_str("</atom>");
    }
    for (index, (parent, point)) in layout.hydrogens.iter().enumerate() {
        output.push_str("<atom id=\"h");
        output.push_str(&index.to_string());
        output.push_str("\" name=\"H\"");
        point_xml(&mut output, transform.apply(*point));
        output.push_str("</atom><bond id=\"vh");
        output.push_str(&index.to_string());
        output.push_str("\" start=\"a");
        output.push_str(&parent.to_string());
        output.push_str("\" end=\"h");
        output.push_str(&index.to_string());
        output.push_str("\" type=\"n1\"/>");
    }
    for (index, bond) in graph.bonds().iter().enumerate() {
        output.push_str("<bond id=\"b");
        output.push_str(&index.to_string());
        output.push_str("\" start=\"a");
        output.push_str(&bond.start().to_string());
        output.push_str("\" end=\"a");
        output.push_str(&bond.end().to_string());
        output.push_str("\" type=\"");
        let near_side = front(layout, bond.start(), bond.end());
        output.push_str(bond_token(bond.order(), near_side)?);
        if near_side {
            output.push_str("\" haworth_position=\"front");
        }
        output.push_str("\"/>");
    }
    output.push_str("</molecule></cdml>");
    Ok(output)
}

fn point_xml(output: &mut String, [x, y]: [f64; 2]) {
    output.push_str("><point x=\"");
    output.push_str(&format!("{x:.3}"));
    output.push_str("\" y=\"");
    output.push_str(&format!("{y:.3}"));
    output.push_str("\"/>");
}

fn displayed_hydrogens(graph: &MolGraph, layout: &Layout, index: usize) -> Option<u16> {
    let atom = &graph.atoms()[index];
    let authored = atom.explicit_hydrogens().unwrap_or(0);
    if atom.atomic_number().get() == 6 {
        if layout.hydrogens.iter().any(|(parent, _)| *parent == index) {
            return None;
        }
        let valence = graph
            .bonds()
            .iter()
            .filter(|bond| bond.start() == index || bond.end() == index)
            .map(bond_valence)
            .sum::<u16>();
        let oxygen_neighbors = graph
            .bonds()
            .iter()
            .filter_map(|bond| {
                (bond.start() == index)
                    .then_some(bond.end())
                    .or_else(|| (bond.end() == index).then_some(bond.start()))
            })
            .filter(|neighbor| graph.atoms()[*neighbor].atomic_number().get() == 8)
            .count();
        if oxygen_neighbors == 1 && valence == 2 {
            return Some(2);
        }
        return (!layout.hydrogens.is_empty() && valence < 4).then_some(4 - valence);
    }
    if atom.atomic_number().get() != 8 {
        return None;
    }
    if authored != 0 {
        return Some(authored);
    }
    let valence = graph
        .bonds()
        .iter()
        .filter(|bond| bond.start() == index || bond.end() == index)
        .map(bond_valence)
        .sum::<u16>();
    (valence == 1 && atom.formal_charge().unwrap_or(0) == 0).then_some(1)
}

fn bond_valence(bond: &ferrum_chemistry::MolBond) -> u16 {
    match bond.order() {
        BondOrder::Single => 1,
        BondOrder::Double => 2,
        BondOrder::Triple => 3,
        BondOrder::Quadruple | BondOrder::Aromatic => 0,
    }
}

fn validate_layout(graph: &MolGraph, layout: &Layout) -> Result<(), SugarProjectionErrorV1> {
    if layout.points.len() != graph.atoms().len() {
        return Err(SugarProjectionErrorV1::Layout(
            "source atom positions are incomplete".to_owned(),
        ));
    }
    if layout.points.iter().any(|point| !finite(*point)) {
        return Err(SugarProjectionErrorV1::Layout(
            "source atom position is non-finite".to_owned(),
        ));
    }
    for (parent, point) in &layout.hydrogens {
        if *parent >= graph.atoms().len() || !finite(*point) {
            return Err(SugarProjectionErrorV1::Layout(
                "virtual hydrogen is invalid".to_owned(),
            ));
        }
    }
    for (start, end) in &layout.front {
        if !graph.bonds().iter().any(|bond| {
            (bond.start(), bond.end()) == (*start, *end)
                || (bond.start(), bond.end()) == (*end, *start)
        }) {
            return Err(SugarProjectionErrorV1::Layout(
                "near-side bond is not a source bond".to_owned(),
            ));
        }
    }
    Ok(())
}

fn bond_token(order: BondOrder, front: bool) -> Result<&'static str, SugarProjectionErrorV1> {
    if front && order == BondOrder::Single {
        return Ok("q1");
    }
    match order {
        BondOrder::Single => Ok("n1"),
        BondOrder::Double => Ok("n2"),
        BondOrder::Triple => Ok("n3"),
        BondOrder::Aromatic | BondOrder::Quadruple => Err(SugarProjectionErrorV1::Layout(
            "unsupported source bond order".to_owned(),
        )),
    }
}

fn front(layout: &Layout, start: usize, end: usize) -> bool {
    layout.front.iter().any(|(first, second)| {
        (*first, *second) == (start, end) || (*first, *second) == (end, start)
    })
}

fn finite([x, y]: [f64; 2]) -> bool {
    x.is_finite() && y.is_finite()
}

struct ProjectionTransform {
    center: [f64; 2],
    scale: f64,
}

impl ProjectionTransform {
    fn new(points: &[[f64; 2]], hydrogens: &[(usize, [f64; 2])]) -> Self {
        let mut left = f64::INFINITY;
        let mut right = f64::NEG_INFINITY;
        let mut top = f64::INFINITY;
        let mut bottom = f64::NEG_INFINITY;
        for [x, y] in points
            .iter()
            .copied()
            .chain(hydrogens.iter().map(|(_, point)| *point))
        {
            left = left.min(x);
            right = right.max(x);
            top = top.min(y);
            bottom = bottom.max(y);
        }
        Self {
            center: [(left + right) / 2.0, (top + bottom) / 2.0],
            scale: (480.0 / (right - left + 60.0))
                .min(680.0 / (bottom - top + 60.0))
                .min(1.0),
        }
    }

    fn apply(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        [
            (x - self.center[0]) * self.scale + 297.5,
            (y - self.center[1]) * self.scale + 421.0,
        ]
    }
}

#[cfg(test)]
mod tests;
