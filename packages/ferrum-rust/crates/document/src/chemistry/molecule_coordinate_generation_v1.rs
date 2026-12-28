//! Rust-owned existing-molecule coordinate regeneration.

use crate::{
    CoreProjectionError, DocumentDoubleBondCarrierMarkDepictionV1, DocumentDoubleBondCarrierMarkV1,
    DocumentObjectIdV1, DocumentStereoDepictionReportV1, DocumentStereoSemanticReportV1,
    MoleculeCoordinateUpdateV1, MoleculeCoordinateUpdateV1Error, Point3V1, ProjectionError,
    SessionDocumentObservationV1, TypedDocument, TypedDocumentError,
};
use ferrum_chemistry::{ChemEngine, ChemistryError, MolGraph, MolGraphError};
use ferrum_core::Molecule;
use ferrum_geometry::{
    GeometryError, MoleculePlacementV1, Point2, drawing_standard::BOND_LENGTH_PT,
};
use thiserror::Error;

use super::document_molecule_graph_v1::{
    DocumentMoleculeGraphError, document_molecule_regeneration_stereo_graph_v1,
};
use super::hydrogen_placement::{mean_drawing_bond_length, place_molecule_with_terminal_hydrogens};
use super::stereo_placement::{StereoPlacementError, orientation, validate_alkenes};
use crate::page_growth_v1::{PageGrowthV1, keep_placement_on_page};

/// Smallest retained bond length that leaves room for the standard atom labels.
const MINIMUM_RETAINED_BOND_LENGTH_PT: f64 = 18.0;

/// Regenerate one molecule while retaining usable on-page placement.
///
/// The chemistry engine receives no existing coordinates. The current atom
/// centroid sets the anchor, with the page center used for off-page drawings.
/// The existing heavy-bond scale is retained when it leaves room for labels.
/// The page can grow to accommodate the generated shape at that scale.
/// Authored stereobond depictions are reoriented when their ligand order reverses.
/// A named projection needs its own layout and cannot use this operation.
pub fn build_molecule_coordinate_update_v1<E: ChemEngine + ?Sized>(
    engine: &E,
    observation: &SessionDocumentObservationV1,
    molecule_id: &DocumentObjectIdV1,
) -> Result<MoleculeCoordinateUpdateV1, MoleculeCoordinateBuildError> {
    let document = TypedDocument::parse(observation.snapshot().cdml())?;
    require_ordinary_layout(&document, molecule_id)?;
    prepare_coordinate_update(
        &document,
        observation,
        molecule_id,
        |graph, current_points| {
            let generated = super::native_depiction_cleanup_v1::repair_generated_coordinates(
                graph,
                engine.generate_2d_coordinates(graph)?,
            )?;
            let generated_points = generated
                .points()
                .iter()
                .map(|point| Point2::new(point.x(), point.y()))
                .collect::<Result<Vec<_>, _>>()?;
            let paper = observation.projection().paper_layout();
            let placement = retained_placement(graph, current_points, paper.page())?;
            let placed =
                place_molecule_with_terminal_hydrogens(graph, &generated_points, placement)?;
            Ok(keep_placement_on_page(placed, placement.anchor(), paper)?)
        },
    )
}

/// Prepare an authored XY placement in the selected molecule's atom order.
///
/// The caller maps atoms to points. Ferrum preserves depth and recomputes
/// directed marks from the final page geometry. The operation refuses missing
/// points, an ambiguous stereocenter face or a change to a configured alkene.
pub fn build_explicit_molecule_coordinate_update_v1(
    observation: &SessionDocumentObservationV1,
    molecule_id: &DocumentObjectIdV1,
    coordinates: &[(f64, f64)],
) -> Result<MoleculeCoordinateUpdateV1, MoleculeCoordinateBuildError> {
    let document = TypedDocument::parse(observation.snapshot().cdml())?;
    prepare_coordinate_update(&document, observation, molecule_id, |_, source| {
        if source.len() != coordinates.len() {
            return Err(MoleculeCoordinateBuildError::ExplicitCoordinateCount {
                expected: source.len(),
                actual: coordinates.len(),
            });
        }
        let points = coordinates
            .iter()
            .map(|&(x, y)| Point2::new(x, y))
            .collect::<Result<Vec<_>, _>>()?;
        Ok((points, None))
    })
}

// Replacing XY loses the faces of a projection even when the new drawing
// still renders. Explicitly mapped edits keep the author's layout choices.
pub(super) fn require_ordinary_layout(
    document: &TypedDocument,
    molecule_id: &DocumentObjectIdV1,
) -> Result<(), MoleculeCoordinateBuildError> {
    if let Some(record) = document.resolve_document_object_id(molecule_id)?
        && let Some(projection) = crate::SugarProjectionStyleV1::from_molecule(record)?
    {
        return Err(MoleculeCoordinateBuildError::ProjectionLayout {
            object_id: molecule_id.as_str().to_owned(),
            projection,
        });
    }
    Ok(())
}

/// Both placement routes share graph admission, stereo projection and revision binding.
fn prepare_coordinate_update(
    document: &TypedDocument,
    observation: &SessionDocumentObservationV1,
    molecule_id: &DocumentObjectIdV1,
    place: impl FnOnce(
        &MolGraph,
        &[Point2],
    ) -> Result<(Vec<Point2>, Option<PageGrowthV1>), MoleculeCoordinateBuildError>,
) -> Result<MoleculeCoordinateUpdateV1, MoleculeCoordinateBuildError> {
    let molecule = document.core_molecule(molecule_id)?.ok_or_else(|| {
        MoleculeCoordinateBuildError::UnknownMolecule {
            object_id: molecule_id.as_str().to_owned(),
        }
    })?;
    let semantics = document.molecule_stereo_semantics_v1(molecule_id)?;
    let depictions = document.molecule_stereo_depictions_v1(molecule_id)?;
    let (graph, current_points, edges, z_values) =
        regeneration_coordinate_graph(&molecule, semantics.as_ref())?;
    let (placed, page_growth) = place(&graph, &current_points)?;
    let stereo_depictions = regenerated_stereo_depictions(
        semantics.as_ref(),
        depictions.as_ref(),
        &edges,
        &current_points,
        &placed,
    )?;
    let positions = placed
        .iter()
        .zip(z_values)
        .map(|(point, z)| Point3V1::new(point.x(), point.y(), z))
        .collect::<Result<Vec<_>, _>>()?;
    MoleculeCoordinateUpdateV1::new(
        observation.snapshot().revision(),
        *observation.snapshot().digest(),
        molecule_id.clone(),
        positions,
    )
    .map(|update| {
        update
            .with_stereo_depictions(stereo_depictions)
            .with_page_growth(page_growth)
    })
    .map_err(Into::into)
}

/// Resolve every configured alkene independently of optional drawing marks,
/// then place the directed bonds and update retained slash carriers.
pub(crate) fn regenerated_stereo_depictions(
    semantics: Option<&DocumentStereoSemanticReportV1>,
    depictions: Option<&DocumentStereoDepictionReportV1>,
    edges: &[(usize, usize)],
    source: &[Point2],
    placed: &[Point2],
) -> Result<Option<DocumentStereoDepictionReportV1>, MoleculeCoordinateBuildError> {
    let Some(semantics) = semantics else {
        return Ok(None);
    };
    validate_alkenes(semantics.double_bonds(), edges, placed)?;
    let Some(depictions) = depictions else {
        return Ok(None);
    };
    let mut directed_bonds = Vec::with_capacity(depictions.directed_bonds().len());
    for depiction in depictions.directed_bonds() {
        directed_bonds.push(depiction.project_on_page(semantics.tetrahedral(), placed)?);
    }
    let mut carrier_marks = Vec::with_capacity(depictions.double_bond_carrier_marks().len());
    for mark in depictions.double_bond_carrier_marks() {
        let after = carrier_side(mark, edges, placed)
            .ok_or(MoleculeCoordinateBuildError::DegenerateStereoGeometry)?;
        let reversed = carrier_side(mark, edges, source).is_some_and(|before| before != after);
        carrier_marks.push(DocumentDoubleBondCarrierMarkDepictionV1::new(
            mark.double_bond_index(),
            mark.carrier_bond_index(),
            if reversed {
                flip_mark(mark.mark())
            } else {
                mark.mark()
            },
        ));
    }
    Ok(Some(DocumentStereoDepictionReportV1::new(
        directed_bonds,
        carrier_marks,
    )))
}

impl From<StereoPlacementError> for MoleculeCoordinateBuildError {
    fn from(error: StereoPlacementError) -> Self {
        match error {
            StereoPlacementError::DegenerateFace => Self::DegenerateStereoGeometry,
            StereoPlacementError::ConflictingDoubleBondGeometry => {
                Self::ConflictingDoubleBondGeometry
            }
            StereoPlacementError::MissingPosition | StereoPlacementError::MissingDirectedLigand => {
                Self::InvalidStereoFacts
            }
        }
    }
}

fn carrier_side(
    mark: &crate::DocumentDoubleBondCarrierMarkDepictionV1,
    edges: &[(usize, usize)],
    points: &[Point2],
) -> Option<bool> {
    let &(double_start, double_end) = edges.get(mark.double_bond_index())?;
    let &(carrier_start, carrier_end) = edges.get(mark.carrier_bond_index())?;
    let remote = if carrier_start == double_start || carrier_start == double_end {
        carrier_end
    } else if carrier_end == double_start || carrier_end == double_end {
        carrier_start
    } else {
        return None;
    };
    orientation(
        *points.get(double_start)?,
        *points.get(double_end)?,
        *points.get(remote)?,
    )
}

fn flip_mark(mark: DocumentDoubleBondCarrierMarkV1) -> DocumentDoubleBondCarrierMarkV1 {
    match mark {
        DocumentDoubleBondCarrierMarkV1::Up => DocumentDoubleBondCarrierMarkV1::Down,
        DocumentDoubleBondCarrierMarkV1::Down => DocumentDoubleBondCarrierMarkV1::Up,
    }
}

pub(crate) type CoordinateGraphFacts = (MolGraph, Vec<Point2>, Vec<(usize, usize)>, Vec<f64>);

pub(super) fn regeneration_coordinate_graph(
    molecule: &Molecule,
    semantics: Option<&crate::DocumentStereoSemanticReportV1>,
) -> Result<CoordinateGraphFacts, MoleculeCoordinateBuildError> {
    let (graph, edges) = document_molecule_regeneration_stereo_graph_v1(molecule, semantics)
        .map_err(MoleculeCoordinateBuildError::from)?
        .into_parts();
    coordinate_graph_facts(molecule, graph, edges)
}

/// Rebuild drawing-only stereo facts for final direct-atom positions.
///
/// This remains separate from coordinate generation so every operation that
/// replaces generated XY, including a directly constructed clean-geometry
/// update, validates the admitted semantic graph before it changes depiction.
pub(crate) fn refresh_molecule_stereo_depictions(
    document: &TypedDocument,
    molecule_id: &DocumentObjectIdV1,
    source: &[Point2],
    placed: &[Point2],
) -> Result<Option<DocumentStereoDepictionReportV1>, MoleculeCoordinateBuildError> {
    require_ordinary_layout(document, molecule_id)?;
    let molecule = document.core_molecule(molecule_id)?.ok_or_else(|| {
        MoleculeCoordinateBuildError::UnknownMolecule {
            object_id: molecule_id.as_str().to_owned(),
        }
    })?;
    let semantics = document.molecule_stereo_semantics_v1(molecule_id)?;
    let depictions = document.molecule_stereo_depictions_v1(molecule_id)?;
    let (_, _, edges, _) = regeneration_coordinate_graph(&molecule, semantics.as_ref())?;
    regenerated_stereo_depictions(
        semantics.as_ref(),
        depictions.as_ref(),
        &edges,
        source,
        placed,
    )
}

fn coordinate_graph_facts(
    molecule: &Molecule,
    graph: MolGraph,
    edges: Vec<(usize, usize)>,
) -> Result<CoordinateGraphFacts, MoleculeCoordinateBuildError> {
    let current_points = molecule
        .atoms()
        .iter()
        .map(|atom| Point2::new(atom.position().x(), atom.position().y()))
        .collect::<Result<Vec<_>, _>>()?;
    let z_values = molecule
        .atoms()
        .iter()
        .map(|atom| atom.position().z())
        .collect();
    Ok((graph, current_points, edges, z_values))
}

fn retained_placement(
    graph: &MolGraph,
    points: &[Point2],
    page: ferrum_document_projection::PaperPageV1,
) -> Result<MoleculePlacementV1, MoleculeCoordinateBuildError> {
    let count = points.len() as f64;
    let anchor = Point2::new(
        points.iter().map(|point| point.x()).sum::<f64>() / count,
        points.iter().map(|point| point.y()).sum::<f64>() / count,
    )?;
    let bond_length = match mean_drawing_bond_length(graph, points) {
        Some(length) if length.is_finite() && length >= MINIMUM_RETAINED_BOND_LENGTH_PT => length,
        Some(length)
            if (MINIMUM_RETAINED_BOND_LENGTH_PT - bond_length_roundoff(points)
                ..MINIMUM_RETAINED_BOND_LENGTH_PT)
                .contains(&length) =>
        {
            MINIMUM_RETAINED_BOND_LENGTH_PT
        }
        _ => BOND_LENGTH_PT,
    };
    let anchor = if page_contains(page, anchor) {
        anchor
    } else {
        Point2::new(
            (page.scene_left() + page.scene_right()) / 2.0,
            (page.scene_top() + page.scene_bottom()) / 2.0,
        )?
    };
    MoleculePlacementV1::new(bond_length, anchor).map_err(Into::into)
}

fn bond_length_roundoff(points: &[Point2]) -> f64 {
    let coordinate_scale = points
        .iter()
        .map(|point| point.x().abs().max(point.y().abs()))
        .fold(MINIMUM_RETAINED_BOND_LENGTH_PT, f64::max);
    // Allow for rounding at both endpoints and in the length calculation.
    // Cap the slack so coarse coordinates cannot make short bonds eligible.
    (8.0 * f64::EPSILON * coordinate_scale).min(1.0e-6)
}

fn page_contains(page: ferrum_document_projection::PaperPageV1, point: Point2) -> bool {
    point.x() >= page.scene_left()
        && point.x() <= page.scene_right()
        && point.y() >= page.scene_top()
        && point.y() <= page.scene_bottom()
}

/// Failure while preparing a complete existing-molecule coordinate update.
#[derive(Debug, Error)]
pub enum MoleculeCoordinateBuildError {
    /// The immutable snapshot could not be reparsed.
    #[error(transparent)]
    Document(#[from] TypedDocumentError),
    /// Typed chemistry projection rejected source facts.
    #[error(transparent)]
    CoreProjection(#[from] CoreProjectionError),
    /// The durable selector was not a molecule in this snapshot.
    #[error("document object is not a durable molecule in this snapshot: {object_id}")]
    UnknownMolecule {
        /// Document object ID that failed durable molecule lookup.
        object_id: String,
    },
    /// The positions convey an authored projection that generic layout would erase.
    #[error(
        "ordinary coordinates would erase the {projection:?} projection of {object_id}. For an ordinary drawing, convert the isomeric SMILES to CDML"
    )]
    ProjectionLayout {
        /// Durable molecule selector.
        object_id: String,
        /// Name of the projection that supplies the current coordinates.
        projection: crate::SugarProjectionStyleV1,
    },
    /// Coordinate generation requires at least one atom.
    #[error("coordinate generation requires a molecule with at least one atom")]
    EmptyMolecule,
    /// The chemistry graph cannot silently discard a typed non-atom vertex.
    #[error("coordinate generation does not yet support {count} {kind} vertices")]
    UnsupportedVertex {
        /// Kind of non-atom vertex outside the coordinate generation profile.
        kind: &'static str,
        /// Number of vertices in that class.
        count: usize,
    },
    /// The retained graph unexpectedly repeated an atom identity.
    #[error("atom {atom_index} repeats an earlier durable identity")]
    DuplicateAtomIdentity {
        /// Zero-based index of the later atom with the repeated identity.
        atom_index: usize,
    },
    /// An atom omitted its required chemical element.
    #[error("atom {atom_index} has no element for coordinate generation")]
    MissingElement {
        /// Zero-based index of the atom lacking an authored element.
        atom_index: usize,
    },
    /// An element spelling is outside the native engine's exact element domain.
    #[error("atom {atom_index} element {element:?} is not supported: {source}")]
    InvalidElement {
        /// Zero-based index of the atom whose element was rejected.
        atom_index: usize,
        /// Element token supplied by the authored atom.
        element: String,
        /// Underlying graph element validation error.
        #[source]
        source: MolGraphError,
    },
    /// An authored atom fact has no exact coordinate-generation mapping yet.
    #[error("atom {atom_index} has unsupported {fact}")]
    UnsupportedAtomFact {
        /// Zero-based index of the atom with an unsupported fact.
        atom_index: usize,
        /// Name of the atom fact outside the generation profile.
        fact: &'static str,
    },
    /// A bond endpoint is not an ordinary atom in the selected molecule.
    #[error("bond {bond_index} has a non-atom or unresolved endpoint")]
    UnsupportedBondEndpoint {
        /// Zero-based index of the bond with an unsupported endpoint.
        bond_index: usize,
    },
    /// A drawing-specific bond style cannot be regenerated without losing meaning.
    #[error("bond {bond_index} has a drawing style not supported by coordinate regeneration")]
    UnsupportedBondStyle {
        /// Zero-based index of the bond carrying the inadmissible depiction.
        bond_index: usize,
    },
    /// A bond order has no exact V1 coordinate-generation mapping.
    #[error("bond {bond_index} has an unsupported or absent bond order")]
    UnsupportedBondOrder {
        /// Zero-based index of the bond with a missing or unsupported order.
        bond_index: usize,
    },
    /// The selected graph facts violated chemistry invariants.
    #[error(transparent)]
    Graph(#[from] MolGraphError),
    /// Native coordinate generation failed.
    #[error(transparent)]
    Chemistry(#[from] ChemistryError),
    /// Existing or generated geometry could not be placed safely.
    #[error(transparent)]
    Geometry(#[from] GeometryError),
    /// A bonded molecule had no positive current scale to preserve.
    #[error("the molecule's current bonded geometry has no positive mean bond length")]
    NoUsableBondLength,
    /// Converted document positions violated projection invariants.
    #[error(transparent)]
    Position(#[from] ProjectionError),
    /// The complete update rejected its own shape.
    #[error(transparent)]
    Update(#[from] MoleculeCoordinateUpdateV1Error),
    /// Exact owned graph conversion storage could not be allocated.
    #[error("coordinate-generation graph could not reserve owned storage")]
    ResourceAllocation,
    /// Admitted CDML stereo facts could not be reconstructed into a graph.
    #[error("admitted CDML stereo facts do not fit the molecule graph")]
    InvalidStereoFacts,
    /// Exact positions must name each atom in the selected molecule once.
    #[error("explicit coordinate update names {actual} atoms but the molecule has {expected}")]
    ExplicitCoordinateCount {
        /// Atom count in the selected molecule.
        expected: usize,
        /// Point count supplied by the caller.
        actual: usize,
    },
    /// Final positions collapse a required stereochemical page relation.
    #[error("coordinate update has degenerate configured stereo geometry")]
    DegenerateStereoGeometry,
    /// Final positions place configured E/Z ligand sides opposite their durable fact.
    #[error("coordinate update contradicts configured double-bond geometry")]
    ConflictingDoubleBondGeometry,
}

#[cfg(test)]
#[path = "molecule_coordinate_generation_v1_tests.rs"]
mod tests;

impl From<DocumentMoleculeGraphError> for MoleculeCoordinateBuildError {
    fn from(error: DocumentMoleculeGraphError) -> Self {
        match error {
            DocumentMoleculeGraphError::EmptyMolecule => Self::EmptyMolecule,
            DocumentMoleculeGraphError::UnsupportedVertex { kind, count } => {
                Self::UnsupportedVertex { kind, count }
            }
            DocumentMoleculeGraphError::DuplicateAtomIdentity { atom_index } => {
                Self::DuplicateAtomIdentity { atom_index }
            }
            DocumentMoleculeGraphError::MissingElement { atom_index } => {
                Self::MissingElement { atom_index }
            }
            DocumentMoleculeGraphError::InvalidElement {
                atom_index,
                element,
                source,
            } => Self::InvalidElement {
                atom_index,
                element,
                source,
            },
            DocumentMoleculeGraphError::UnsupportedAtomFact { atom_index, fact } => {
                Self::UnsupportedAtomFact { atom_index, fact }
            }
            DocumentMoleculeGraphError::UnsupportedBondEndpoint { bond_index } => {
                Self::UnsupportedBondEndpoint { bond_index }
            }
            DocumentMoleculeGraphError::UnsupportedBondStyle { bond_index } => {
                Self::UnsupportedBondStyle { bond_index }
            }
            DocumentMoleculeGraphError::UnsupportedBondOrder { bond_index } => {
                Self::UnsupportedBondOrder { bond_index }
            }
            DocumentMoleculeGraphError::Graph(source) => Self::Graph(source),
            DocumentMoleculeGraphError::ResourceAllocation => Self::ResourceAllocation,
            DocumentMoleculeGraphError::InvalidStereoFacts => Self::InvalidStereoFacts,
        }
    }
}
