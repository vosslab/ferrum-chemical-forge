//! Explicit temporary Mg--N coordination depictions through Ferrum documents.

use ferrum_chemistry::{ChemEngine, MolGraph};
use ferrum_document::{
    DocumentBondPresentationV1, DocumentMoleculePreparationErrorV2, DocumentSession,
    DocumentSessionError, MoleculeInsertionAtomV1, MoleculeInsertionBondV1, MoleculeInsertionV1,
    MoleculeInsertionV1Error, Point3V1, SessionOperation, SessionOperationTransitionRequestV1,
    SessionOperationV1, TransitionAuthorizationV1, prepare_complete_graph_for_document_v2,
    render_document_session_to_svg_v1,
};
use ferrum_geometry::{MoleculePlacementV1, Point2, place_molecule_depiction_v1};
use ferrum_render::{LOCAL_SVG_COMPLETED_BYTES_V1, SvgOutputBudgetV1, SvgRenderError};
use thiserror::Error;

/// Stable source-order atom index in a caller-supplied molecular graph.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CoordinationAtomIndexV1(pub usize);

/// Explicit Mg and nitrogen donor membership; Ferrum performs no inference.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoordinationSpecV1 {
    /// Explicit `Mg` source atom.
    pub metal: CoordinationAtomIndexV1,
    /// Explicit `N` donor source atoms.
    pub donors: Vec<CoordinationAtomIndexV1>,
}

impl CoordinationSpecV1 {
    /// Construct explicit source-order membership.
    #[must_use]
    pub const fn new(metal: CoordinationAtomIndexV1, donors: Vec<CoordinationAtomIndexV1>) -> Self {
        Self { metal, donors }
    }
}

/// Failure to create a complete temporary coordination depiction.
#[derive(Debug, Error)]
pub enum CoordinationErrorV1 {
    /// An explicitly selected graph atom was absent.
    #[error("{role} atom index {index} is outside the graph")]
    AtomIndexOutOfRange {
        /// Authored role being resolved.
        role: &'static str,
        /// Rejected graph atom index.
        index: usize,
    },
    /// The author supplied fewer than two donor atoms.
    #[error("explicit Mg coordination requires at least two donors")]
    TooFewDonors,
    /// Donor membership repeats an atom or includes the Mg atom.
    #[error("coordination donors must be unique and distinct from Mg")]
    DuplicateOrMetalDonor,
    /// An explicitly selected atom has an incompatible element.
    #[error("{role} atom index {index} must be {expected}, found {found}")]
    UnexpectedElement {
        /// Authored role being resolved.
        role: &'static str,
        /// Rejected graph atom index.
        index: usize,
        /// Required element symbol.
        expected: &'static str,
        /// Actual graph element symbol.
        found: String,
    },
    /// Complete-graph document preparation rejected the source facts.
    #[error(transparent)]
    Preparation(#[from] DocumentMoleculePreparationErrorV2),
    /// The temporary molecule topology was invalid.
    #[error(transparent)]
    Insertion(#[from] MoleculeInsertionV1Error),
    /// The temporary document could not be prepared.
    #[error(transparent)]
    Document(#[from] DocumentSessionError),
    /// The temporary document could not be lowered to SVG.
    #[error(transparent)]
    Render(#[from] ferrum_document::DocumentSvgArtifactErrorV1),
    /// The SVG output budget could not be created.
    #[error(transparent)]
    OutputBudget(#[from] SvgRenderError),
    /// The document transition was refused after preparation.
    #[error("coordination transition was refused: {0}")]
    Transition(String),
}

/// Render the complete graph with native-clipped dashed temporary Mg--N bonds.
///
/// Complete-graph preparation preserves supported charges, isotopes, and stereo
/// reports. This creates a fresh in-memory document, moves only its rendered Mg
/// atom to the donor centroid, and adds `d1`-equivalent bonds for rendering.
/// The supplied graph and any caller document remain unchanged.
pub fn render_coordination_graph_svg_v1(
    engine: &impl ChemEngine,
    graph: &MolGraph,
    specification: &CoordinationSpecV1,
) -> Result<String, CoordinationErrorV1> {
    validate(graph, specification)?;
    let mut session = DocumentSession::create_empty_document_v1()?;
    let page = session.observe(0)?.projection().paper_layout().page();
    let placement = fit_placement(graph, page)?;
    let prepared = prepare_complete_graph_for_document_v2(engine, graph, placement)?;
    let insertion = temporary_insertion(&prepared, specification, page)?;
    let request = ferrum_document::MoleculeInsertionRequestV1::with_stereo_reports(
        insertion,
        prepared.stereo_semantics().cloned(),
        prepared.stereo_depictions().cloned(),
    )
    .map_err(|error| CoordinationErrorV1::Transition(error.to_string()))?;
    let operation = SessionOperation::V1(SessionOperationV1::InsertMoleculeV1(request));
    let transition =
        SessionOperationTransitionRequestV1::new(0, operation, TransitionAuthorizationV1::none());
    let mut staged = session.prepare_session_operation_transition_v1(transition)?;
    session
        .commit_session_operation_transition_v1(&mut staged)
        .map_err(|error| CoordinationErrorV1::Transition(format!("{error:?}")))?;
    let budget = SvgOutputBudgetV1::new(LOCAL_SVG_COMPLETED_BYTES_V1)?;
    Ok(render_document_session_to_svg_v1(&session, 1, budget)?
        .into_artifact()
        .into_string())
}

/// Fit native coordinates to the authoritative empty-document page at normal scale.
fn fit_placement(
    graph: &MolGraph,
    page: ferrum_document_projection::PaperPageV1,
) -> Result<MoleculePlacementV1, CoordinationErrorV1> {
    const BOND_LENGTH: f64 = 40.0;
    const EDGE_MARGIN: f64 = 20.0;
    let anchor = Point2::new(
        (page.scene_left() + page.scene_right()) / 2.0,
        (page.scene_top() + page.scene_bottom()) / 2.0,
    )
    .map_err(|error| CoordinationErrorV1::Transition(error.to_string()))?;
    let initial = MoleculePlacementV1::new(BOND_LENGTH, anchor)
        .map_err(|error| CoordinationErrorV1::Transition(error.to_string()))?;
    let Some(native_points) = graph.coordinates() else {
        return Ok(initial);
    };
    let points = native_points
        .points()
        .iter()
        .map(|point| Point2::new(point.x(), point.y()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| CoordinationErrorV1::Transition(error.to_string()))?;
    let bonds = graph
        .bonds()
        .iter()
        .map(|bond| (bond.start(), bond.end()))
        .collect::<Vec<_>>();
    let placed = place_molecule_depiction_v1(&points, &bonds, initial)
        .map_err(|error| CoordinationErrorV1::Transition(error.to_string()))?;
    let (left, right, top, bottom) = bounds(&placed)?;
    let width = right - left;
    let height = bottom - top;
    let available_width = page.scene_right() - page.scene_left() - 2.0 * EDGE_MARGIN;
    let available_height = page.scene_bottom() - page.scene_top() - 2.0 * EDGE_MARGIN;
    let scale = fit_factor(width, height, available_width, available_height);
    MoleculePlacementV1::new(BOND_LENGTH * scale, anchor)
        .map_err(|error| CoordinationErrorV1::Transition(error.to_string()))
}

fn bounds(points: &[Point2]) -> Result<(f64, f64, f64, f64), CoordinationErrorV1> {
    let first = points
        .first()
        .ok_or_else(|| CoordinationErrorV1::Transition("graph has no coordinates".to_owned()))?;
    Ok(points.iter().skip(1).fold(
        (first.x(), first.x(), first.y(), first.y()),
        |(left, right, top, bottom), point| {
            (
                left.min(point.x()),
                right.max(point.x()),
                top.min(point.y()),
                bottom.max(point.y()),
            )
        },
    ))
}

fn fit_factor(width: f64, height: f64, available_width: f64, available_height: f64) -> f64 {
    let horizontal = if width > 0.0 {
        available_width / width
    } else {
        1.0
    };
    let vertical = if height > 0.0 {
        available_height / height
    } else {
        1.0
    };
    horizontal.min(vertical).min(1.0)
}

fn temporary_insertion(
    prepared: &ferrum_document::PreparedDocumentMoleculeV2,
    specification: &CoordinationSpecV1,
    page: ferrum_document_projection::PaperPageV1,
) -> Result<MoleculeInsertionV1, CoordinationErrorV1> {
    let source = prepared.molecule_insertion();
    let center = center(source.atoms(), &specification.donors);
    let positions = source
        .atoms()
        .iter()
        .enumerate()
        .map(|(index, atom)| {
            if index == specification.metal.0 {
                center
            } else {
                atom.position()
            }
        })
        .collect::<Vec<_>>();
    let positions = fit_positions_to_page(&positions, page);
    let atoms = source
        .atoms()
        .iter()
        .zip(positions)
        .map(|(atom, position)| {
            MoleculeInsertionAtomV1::new(
                atom.element(),
                position,
                atom.formal_charge(),
                atom.isotope(),
                atom.explicit_hydrogens(),
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut bonds = source.bonds().to_vec();
    bonds.extend(specification.donors.iter().map(|donor| {
        MoleculeInsertionBondV1::new_with_presentation(
            specification.metal.0,
            donor.0,
            DocumentBondPresentationV1::Dashed,
        )
    }));
    Ok(MoleculeInsertionV1::new(atoms, bonds)?)
}

/// Recenter the final temporary depiction, including moved Mg, with room for glyph ink.
fn fit_positions_to_page(
    positions: &[Point3V1],
    page: ferrum_document_projection::PaperPageV1,
) -> Vec<Point3V1> {
    const GLYPH_SAFE_MARGIN: f64 = 40.0;
    let first = positions.first().expect("prepared molecule has atoms");
    let (left, right, top, bottom) = positions.iter().skip(1).fold(
        (first.x(), first.x(), first.y(), first.y()),
        |(left, right, top, bottom), point| {
            (
                left.min(point.x()),
                right.max(point.x()),
                top.min(point.y()),
                bottom.max(point.y()),
            )
        },
    );
    let width = right - left;
    let height = bottom - top;
    let available_width = page.scene_right() - page.scene_left() - 2.0 * GLYPH_SAFE_MARGIN;
    let available_height = page.scene_bottom() - page.scene_top() - 2.0 * GLYPH_SAFE_MARGIN;
    let scale = fit_factor(width, height, available_width, available_height);
    let source_x = (left + right) / 2.0;
    let source_y = (top + bottom) / 2.0;
    let destination_x = (page.scene_left() + page.scene_right()) / 2.0;
    let destination_y = (page.scene_top() + page.scene_bottom()) / 2.0;
    positions
        .iter()
        .map(|point| {
            Point3V1::new(
                destination_x + (point.x() - source_x) * scale,
                destination_y + (point.y() - source_y) * scale,
                point.z(),
            )
            .expect("prepared positions are finite")
        })
        .collect()
}

fn center(atoms: &[MoleculeInsertionAtomV1], donors: &[CoordinationAtomIndexV1]) -> Point3V1 {
    let (x, y, z) = donors.iter().fold((0.0, 0.0, 0.0), |(x, y, z), donor| {
        let point = atoms[donor.0].position();
        (x + point.x(), y + point.y(), z + point.z())
    });
    let count = donors.len() as f64;
    Point3V1::new(x / count, y / count, z / count).expect("mean of finite points")
}

fn validate(
    graph: &MolGraph,
    specification: &CoordinationSpecV1,
) -> Result<(), CoordinationErrorV1> {
    element(graph, specification.metal, "metal", "Mg")?;
    if specification.donors.len() < 2 {
        return Err(CoordinationErrorV1::TooFewDonors);
    }
    let mut seen = std::collections::BTreeSet::new();
    for donor in &specification.donors {
        if *donor == specification.metal || !seen.insert(*donor) {
            return Err(CoordinationErrorV1::DuplicateOrMetalDonor);
        }
        element(graph, *donor, "donor", "N")?;
    }
    Ok(())
}

fn element(
    graph: &MolGraph,
    index: CoordinationAtomIndexV1,
    role: &'static str,
    expected: &'static str,
) -> Result<(), CoordinationErrorV1> {
    let atom = graph
        .atoms()
        .get(index.0)
        .ok_or(CoordinationErrorV1::AtomIndexOutOfRange {
            role,
            index: index.0,
        })?;
    let found = atom.atomic_number().symbol();
    if found == expected {
        Ok(())
    } else {
        Err(CoordinationErrorV1::UnexpectedElement {
            role,
            index: index.0,
            expected,
            found: found.to_owned(),
        })
    }
}

#[cfg(test)]
#[path = "coordination_tests.rs"]
mod tests;
