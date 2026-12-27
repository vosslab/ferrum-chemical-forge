//! Rust-owned existing-molecule coordinate regeneration.

use crate::{
    CoreProjectionError, DocumentDoubleBondCarrierMarkDepictionV1, DocumentDoubleBondCarrierMarkV1,
    DocumentObjectIdV1, DocumentStereoDepictionReportV1, DocumentStereoSemanticReportV1,
    MoleculeCoordinateUpdateV1, MoleculeCoordinateUpdateV1Error, Point3V1, ProjectionError,
    SessionDocumentObservationV1, TypedDocument, TypedDocumentError,
};
use ferrum_chemistry::{ChemEngine, ChemistryError, MolGraph, MolGraphError};
use ferrum_core::Molecule;
use ferrum_geometry::{GeometryError, MoleculePlacementV1, Point2, place_molecule_depiction_v1};
use thiserror::Error;

use super::document_molecule_graph_v1::{
    DocumentMoleculeGraphError, document_molecule_regeneration_stereo_graph_v1,
};
use super::stereo_placement::{StereoPlacementError, orientation, validate_alkenes};

/// Native documents use 40 scene points as the ordinary heavy-atom bond length.
const NATIVE_BOND_LENGTH: f64 = 40.0;
/// Smaller source geometry cannot leave room for ordinary atom labels.
const MINIMUM_RETAINED_BOND_LENGTH: f64 = NATIVE_BOND_LENGTH / 2.0;
/// Keep regenerated atom centers away from the page edge by half a native bond.
const PAGE_EDGE_MARGIN: f64 = NATIVE_BOND_LENGTH / 2.0;

/// Regenerate one molecule while retaining usable on-page placement.
///
/// The chemistry engine receives no existing coordinates. Ferrum derives placement
/// only after generation: the destination centroid is the mean of the current atom
/// positions, and a bonded molecule retains its current mean bond length when it
/// can support labels. Tiny or off-page imports instead use the native document
/// scale and the resolved page center. Authored stereobond depiction remains on
/// the source bonds and is reoriented whenever their ligand order reverses.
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
        |graph, current_points, edges| {
            let generated = super::native_depiction_cleanup_v1::repair_generated_coordinates(
                graph,
                engine.generate_2d_coordinates(graph)?,
            )?;
            let generated_points = generated
                .points()
                .iter()
                .map(|point| Point2::new(point.x(), point.y()))
                .collect::<Result<Vec<_>, _>>()?;
            let page = observation.projection().paper_layout().page();
            let placement = retained_placement(current_points, edges, page)?;
            let generated_points =
                orient_generated_points_to_page(&generated_points, edges, placement, page)?;
            let placement = fit_placement_to_page(&generated_points, edges, placement, page)?;
            Ok(place_molecule_depiction_v1(
                &generated_points,
                edges,
                placement,
            )?)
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
    prepare_coordinate_update(&document, observation, molecule_id, |_, source, _| {
        if source.len() != coordinates.len() {
            return Err(MoleculeCoordinateBuildError::ExplicitCoordinateCount {
                expected: source.len(),
                actual: coordinates.len(),
            });
        }
        coordinates
            .iter()
            .map(|&(x, y)| Point2::new(x, y).map_err(Into::into))
            .collect()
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
        &[(usize, usize)],
    ) -> Result<Vec<Point2>, MoleculeCoordinateBuildError>,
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
    let placed = place(&graph, &current_points, &edges)?;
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
    .map(|update| update.with_stereo_depictions(stereo_depictions))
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
    points: &[Point2],
    edges: &[(usize, usize)],
    page: ferrum_document_projection::PaperPageV1,
) -> Result<MoleculePlacementV1, MoleculeCoordinateBuildError> {
    let count = points.len() as f64;
    let anchor = Point2::new(
        points.iter().map(|point| point.x()).sum::<f64>() / count,
        points.iter().map(|point| point.y()).sum::<f64>() / count,
    )?;
    let retained_bond_length = if edges.is_empty() {
        // Separate ions need the same room for labels as bonded atoms.
        NATIVE_BOND_LENGTH
    } else {
        let total = edges.iter().try_fold(0.0, |sum, &(start, end)| {
            let first = points
                .get(start)
                .ok_or(GeometryError::BondIndexOutOfBounds {
                    index: start,
                    len: points.len(),
                })?;
            let second = points.get(end).ok_or(GeometryError::BondIndexOutOfBounds {
                index: end,
                len: points.len(),
            })?;
            Ok::<_, GeometryError>(sum + first.distance_to(*second))
        })? / edges.len() as f64;
        if !total.is_finite() || total <= 0.0 {
            return Err(MoleculeCoordinateBuildError::NoUsableBondLength);
        }
        total
    };
    let bond_length = if retained_bond_length < MINIMUM_RETAINED_BOND_LENGTH {
        NATIVE_BOND_LENGTH
    } else {
        retained_bond_length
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

fn page_contains(page: ferrum_document_projection::PaperPageV1, point: Point2) -> bool {
    point.x() >= page.scene_left()
        && point.x() <= page.scene_right()
        && point.y() >= page.scene_top()
        && point.y() <= page.scene_bottom()
}

fn fit_placement_to_page(
    generated_points: &[Point2],
    edges: &[(usize, usize)],
    placement: MoleculePlacementV1,
    page: ferrum_document_projection::PaperPageV1,
) -> Result<MoleculePlacementV1, MoleculeCoordinateBuildError> {
    let placed = place_molecule_depiction_v1(generated_points, edges, placement)?;
    let (minimum_x, maximum_x, minimum_y, maximum_y) = bounds(&placed)?;
    let width = maximum_x - minimum_x;
    let height = maximum_y - minimum_y;
    let available_width = page.scene_right() - page.scene_left() - 2.0 * PAGE_EDGE_MARGIN;
    let available_height = page.scene_bottom() - page.scene_top() - 2.0 * PAGE_EDGE_MARGIN;
    let scale = fit_factor(width, height, available_width, available_height);
    // Placement anchors the centroid. For an asymmetric molecule, centering
    // that point on the page can still clip a tail after scaling to fit.
    let anchor = placement.anchor();
    let fit_axis = |center: f64, low: f64, high: f64, start: f64, end: f64| {
        let minimum = start + PAGE_EDGE_MARGIN + (center - low) * scale;
        let maximum = end - PAGE_EDGE_MARGIN - (high - center) * scale;
        center.max(minimum).min(maximum)
    };
    MoleculePlacementV1::new(
        placement.bond_length() * scale,
        Point2::new(
            fit_axis(
                anchor.x(),
                minimum_x,
                maximum_x,
                page.scene_left(),
                page.scene_right(),
            ),
            fit_axis(
                anchor.y(),
                minimum_y,
                maximum_y,
                page.scene_top(),
                page.scene_bottom(),
            ),
        )?,
    )
    .map_err(Into::into)
}

fn orient_generated_points_to_page(
    generated_points: &[Point2],
    edges: &[(usize, usize)],
    placement: MoleculePlacementV1,
    page: ferrum_document_projection::PaperPageV1,
) -> Result<Vec<Point2>, MoleculeCoordinateBuildError> {
    let quarter_turn = generated_points
        .iter()
        .map(|point| Point2::new(-point.y(), point.x()))
        .collect::<Result<Vec<_>, _>>()?;
    let available_width = page.scene_right() - page.scene_left() - 2.0 * PAGE_EDGE_MARGIN;
    let available_height = page.scene_bottom() - page.scene_top() - 2.0 * PAGE_EDGE_MARGIN;
    let original_fit = placement_fit_factor(
        generated_points,
        edges,
        placement,
        available_width,
        available_height,
    )?;
    let quarter_turn_fit = placement_fit_factor(
        &quarter_turn,
        edges,
        placement,
        available_width,
        available_height,
    )?;
    Ok(if quarter_turn_fit > original_fit {
        quarter_turn
    } else {
        generated_points.to_vec()
    })
}

fn placement_fit_factor(
    points: &[Point2],
    edges: &[(usize, usize)],
    placement: MoleculePlacementV1,
    available_width: f64,
    available_height: f64,
) -> Result<f64, MoleculeCoordinateBuildError> {
    let placed = place_molecule_depiction_v1(points, edges, placement)?;
    let (minimum_x, maximum_x, minimum_y, maximum_y) = bounds(&placed)?;
    Ok(fit_factor(
        maximum_x - minimum_x,
        maximum_y - minimum_y,
        available_width,
        available_height,
    ))
}

fn bounds(points: &[Point2]) -> Result<(f64, f64, f64, f64), GeometryError> {
    let first = *points.first().ok_or(GeometryError::EmptyCoordinateSet)?;
    Ok(points.iter().skip(1).fold(
        (first.x(), first.x(), first.y(), first.y()),
        |(minimum_x, maximum_x, minimum_y, maximum_y), point| {
            (
                minimum_x.min(point.x()),
                maximum_x.max(point.x()),
                minimum_y.min(point.y()),
                maximum_y.max(point.y()),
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
