//! Explicit temporary Mg--N coordination depictions through Ferrum documents.

use ferrum_chemistry::{ChemEngine, MolGraph};
use ferrum_document::{
    DocumentBondPresentationV1, DocumentMoleculePreparationErrorV2, DocumentSession,
    DocumentSessionError, MoleculeInsertionAtomV1, MoleculeInsertionBondV1, MoleculeInsertionV1,
    MoleculeInsertionV1Error, Point3V1, SessionOperation, SessionOperationTransitionRequestV1,
    SessionOperationV1, TransitionAuthorizationV1, prepare_complete_graph_for_document_v2,
    render_document_session_to_svg_v1,
};
use ferrum_geometry::{MoleculePlacementV1, Point2, drawing_standard::BOND_LENGTH_PT};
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
    let observation = session.observe(0)?;
    let placement = MoleculePlacementV1::new(
        BOND_LENGTH_PT,
        Point2::new(0.0, 0.0).expect("the coordinate origin is finite"),
    )
    .map_err(|error| CoordinationErrorV1::Transition(error.to_string()))?;
    let prepared = prepare_complete_graph_for_document_v2(engine, graph, placement)?;
    let (insertion, paper_growth) = temporary_insertion(&prepared, specification)?
        .centered_on_page(observation.projection().paper_layout())
        .map_err(|error| CoordinationErrorV1::Transition(error.to_string()))?;
    let revision = observation.snapshot().revision();
    let revision = if let Some(patch) = paper_growth {
        session
            .apply_document_operation_v1(
                revision,
                SessionOperation::V1(SessionOperationV1::SetPaperProperties { patch }),
            )?
            .observation()
            .snapshot()
            .revision()
    } else {
        revision
    };
    let request = ferrum_document::MoleculeInsertionRequestV1::with_stereo_reports(
        insertion,
        prepared.stereo_semantics().cloned(),
        prepared.stereo_depictions().cloned(),
    )
    .map_err(|error| CoordinationErrorV1::Transition(error.to_string()))?;
    let operation = SessionOperation::V1(SessionOperationV1::InsertMoleculeV1(request));
    let transition = SessionOperationTransitionRequestV1::new(
        revision,
        operation,
        TransitionAuthorizationV1::none(),
    );
    let mut staged = session.prepare_session_operation_transition_v1(transition)?;
    session
        .commit_session_operation_transition_v1(&mut staged)
        .map_err(|error| CoordinationErrorV1::Transition(format!("{error:?}")))?;
    let budget = SvgOutputBudgetV1::new(LOCAL_SVG_COMPLETED_BYTES_V1)?;
    let committed_revision = session.snapshot()?.revision();
    Ok(
        render_document_session_to_svg_v1(&session, committed_revision, budget)?
            .into_artifact()
            .into_string(),
    )
}

fn temporary_insertion(
    prepared: &ferrum_document::PreparedDocumentMoleculeV2,
    specification: &CoordinationSpecV1,
) -> Result<MoleculeInsertionV1, CoordinationErrorV1> {
    let source = prepared.molecule_insertion();
    let center = center(source.atoms(), &specification.donors);
    let atoms = source
        .atoms()
        .iter()
        .enumerate()
        .map(|(index, atom)| {
            if index != specification.metal.0 {
                return Ok(atom.clone());
            }
            MoleculeInsertionAtomV1::new(
                atom.element(),
                center,
                atom.formal_charge(),
                atom.isotope(),
                atom.explicit_hydrogens(),
            )
            .map(|moved| moved.with_radical_electrons(atom.radical_electrons()))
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
