use std::cell::RefCell;

use crate::{
    DocumentSession, DocumentSessionError, SessionOperation, SessionOperationError,
    SessionOperationV1,
};
use ferrum_chemistry::{
    AtomChirality, BondDirection, BondStereo, ChemEngine, ChemistryError, Coordinates,
    KekulizeOptions, MolGraph, Point2 as ChemistryPoint2, SmilesMolecule,
};

use super::{build_molecule_coordinate_update_v1, fit_factor};

struct FixedCoordinateEngine {
    coordinates: Coordinates,
    received: RefCell<Option<MolGraph>>,
}

impl ChemEngine for FixedCoordinateEngine {
    fn smiles_to_molecule(&self, _smiles: &str) -> Result<SmilesMolecule, ChemistryError> {
        Err(ChemistryError::OperationUnavailable {
            operation: "smiles_to_molecule",
        })
    }

    fn generate_2d_coordinates(&self, molecule: &MolGraph) -> Result<Coordinates, ChemistryError> {
        self.received.replace(Some(molecule.clone()));
        Ok(self.coordinates.clone())
    }

    fn kekulize(
        &self,
        _molecule: &MolGraph,
        _options: KekulizeOptions,
    ) -> Result<MolGraph, ChemistryError> {
        Err(ChemistryError::OperationUnavailable {
            operation: "kekulize",
        })
    }
}

fn engine(points: &[(f64, f64)]) -> FixedCoordinateEngine {
    FixedCoordinateEngine {
        coordinates: Coordinates::new(
            points
                .iter()
                .map(|&(x, y)| ChemistryPoint2::new(x, y).expect("finite test coordinate"))
                .collect(),
        ),
        received: RefCell::new(None),
    }
}

fn source(second_element: &str, bond_type: &str) -> String {
    format!(
        concat!(
            "<cdml xmlns=\"urn:ferrum:cdml\" version=\"1.0\"><molecule id=\"m1\">",
            "<atom id=\"a1\" name=\"C\"><point x=\"10\" y=\"20\" z=\"3\"/></atom>",
            "<atom id=\"a2\" name=\"{}\"><point x=\"50\" y=\"20\"/></atom>",
            "<bond id=\"b1\" start=\"a1\" end=\"a2\" type=\"{}\"/>",
            "</molecule></cdml>"
        ),
        second_element, bond_type
    )
}

fn tiny_source() -> &'static str {
    concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\" version=\"1.0\"><molecule id=\"m1\">",
        "<atom id=\"a1\" name=\"C\"><point x=\"-1\" y=\"-1\"/></atom>",
        "<atom id=\"a2\" name=\"O\"><point x=\"1\" y=\"-1\"/></atom>",
        "<bond id=\"b1\" start=\"a1\" end=\"a2\" type=\"n1\"/>",
        "</molecule></cdml>"
    )
}

fn tetrahedral_source() -> &'static str {
    concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\" version=\"1.0\"><molecule id=\"m1\">",
        "<atom id=\"a0\" name=\"C\" explicit_hydrogens=\"1\"><point x=\"-1\" y=\"-1\"/></atom>",
        "<atom id=\"a1\" name=\"C\"><point x=\"1\" y=\"-1\"/></atom>",
        "<atom id=\"a2\" name=\"O\"><point x=\"0\" y=\"1\"/></atom>",
        "<atom id=\"a3\" name=\"F\"><point x=\"-2\" y=\"1\"/></atom>",
        "<bond id=\"b0\" start=\"a0\" end=\"a1\" type=\"w1\"/>",
        "<bond id=\"b1\" start=\"a0\" end=\"a2\" type=\"n1\"/>",
        "<bond id=\"b2\" start=\"a0\" end=\"a3\" type=\"n1\"/>",
        "<stereoSemantics><tetrahedral center=\"0\" ligands=\"1,2,3,H\" ",
        "parity=\"clockwise\"/></stereoSemantics><stereoDepictions>",
        "<tetrahedralDirectedBond bondIndex=\"0\" start=\"0\" end=\"1\" ",
        "presentation=\"w1\"/></stereoDepictions></molecule></cdml>"
    )
}

#[test]
fn incomplete_engine_coordinates_are_rejected_before_clearance_checks() {
    let session = DocumentSession::load(&source("N", "n1")).expect("source must load");
    let observation = session.observe(0).expect("source must project");
    let id = observation.projection().molecules()[0].document_object_id();
    let engine = engine(&[(0.0, 0.0)]);
    assert!(build_molecule_coordinate_update_v1(&engine, &observation, id).is_err());
}

#[test]
fn generated_coordinates_preserve_existing_centroid_scale_and_z_in_one_history_entry() {
    let engine = engine(&[(0.0, 0.0), (0.0, 2.0)]);
    let mut session = DocumentSession::load(&source("N", "n1")).expect("source must load");
    let observation = session.observe(0).expect("source must project");
    let molecule_id = observation.projection().molecules()[0]
        .document_object_id()
        .clone();
    let update = build_molecule_coordinate_update_v1(&engine, &observation, &molecule_id)
        .expect("ordinary molecule must prepare");
    let received = engine.received.borrow();
    let received = received.as_ref().expect("engine must receive one graph");
    assert!(received.coordinates().is_none());
    assert_eq!(received.atoms()[1].atomic_number().symbol(), "N");

    let result = session
        .apply_document_operation_v1(
            0,
            SessionOperation::V1(SessionOperationV1::SetMoleculeAtomPositions { update }),
        )
        .expect("current complete update must commit");
    let atoms = result.observation().projection().molecules()[0].atoms();
    assert_eq!(
        (atoms[0].position().x(), atoms[0].position().y()),
        (30.0, 40.0)
    );
    assert_eq!(
        (atoms[1].position().x(), atoms[1].position().y()),
        (30.0, 0.0)
    );
    assert_eq!(atoms[0].position().z(), 3.0);
    assert_eq!(atoms[1].position().z(), 0.0);
    assert_eq!(result.observation().snapshot().revision(), 1);

    let undone = session.undo(1).expect("one atomic history entry must undo");
    let atoms = undone.observation().projection().molecules()[0].atoms();
    assert_eq!(
        (atoms[0].position().x(), atoms[0].position().y()),
        (10.0, 20.0)
    );
    assert_eq!(
        (atoms[1].position().x(), atoms[1].position().y()),
        (50.0, 20.0)
    );
}

#[test]
fn prepared_coordinates_cannot_cross_same_revision_documents() {
    let engine = engine(&[(0.0, 0.0), (2.0, 0.0)]);
    let source_session = DocumentSession::load(&source("N", "n1")).expect("source must load");
    let observation = source_session.observe(0).expect("source must project");
    let molecule_id = observation.projection().molecules()[0]
        .document_object_id()
        .clone();
    let update = build_molecule_coordinate_update_v1(&engine, &observation, &molecule_id)
        .expect("source must prepare");
    let mut other = DocumentSession::load(&source("O", "n1")).expect("other source must load");
    let error = other
        .apply_document_operation_v1(
            0,
            SessionOperation::V1(SessionOperationV1::SetMoleculeAtomPositions { update }),
        )
        .expect_err("equal revision must not bypass digest provenance");
    assert!(matches!(
        error,
        DocumentSessionError::Operation(SessionOperationError::MoleculeCoordinateDigestMismatch)
    ));
    assert_eq!(other.snapshot().expect("snapshot").revision(), 0);
}

#[test]
fn tiny_out_of_page_imports_use_native_scale_and_page_center() {
    let engine = engine(&[(0.0, 0.0), (2.0, 0.0)]);
    let session = DocumentSession::load(tiny_source()).expect("source must load");
    let observation = session.observe(0).expect("source must project");
    let molecule_id = observation.projection().molecules()[0].document_object_id();
    let update = build_molecule_coordinate_update_v1(&engine, &observation, molecule_id)
        .expect("small imported molecule must place");
    let [first, second] = update.positions() else {
        panic!("two positions")
    };
    let distance = (second.x() - first.x()).hypot(second.y() - first.y());
    assert!((distance - 40.0).abs() < 1.0e-12);
    let center_x = (first.x() + second.x()) / 2.0;
    let center_y = (first.y() + second.y()) / 2.0;
    let page = observation.projection().paper_layout().page();
    assert!((center_x - page.scene_right() / 2.0).abs() < 1.0e-12);
    assert!((center_y - page.scene_bottom() / 2.0).abs() < 1.0e-12);
}

#[test]
fn page_fit_reduces_only_the_dimension_that_exceeds_available_space() {
    assert_eq!(fit_factor(400.0, 200.0, 500.0, 600.0), 1.0);
    assert_eq!(fit_factor(1_000.0, 200.0, 500.0, 600.0), 0.5);
    assert_eq!(fit_factor(200.0, 1_200.0, 500.0, 600.0), 0.5);
}

#[test]
fn coordinate_regeneration_retains_authored_wedge_depiction() {
    let engine = engine(&[(0.0, 0.0), (2.0, 0.0)]);
    let mut session = DocumentSession::load(&source("N", "w1")).expect("source must load");
    let observation = session.observe(0).expect("source must project");
    let molecule_id = observation.projection().molecules()[0]
        .document_object_id()
        .clone();
    let update = build_molecule_coordinate_update_v1(&engine, &observation, &molecule_id)
        .expect("wedge depiction must not prevent a position-only update");
    let result = session
        .apply_document_operation_v1(
            0,
            SessionOperation::V1(SessionOperationV1::SetMoleculeAtomPositions { update }),
        )
        .expect("update must commit");
    assert!(engine.received.borrow().is_some());
    assert!(
        result
            .observation()
            .snapshot()
            .cdml()
            .contains("type=\"w1\"")
    );
}

#[test]
fn double_bond_geometry_uses_semantics_and_preserves_authored_carrier_marks() {
    let source = concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"m\">",
        "<atom id=\"a0\" name=\"C\"><point x=\"0\" y=\"0\"/></atom>",
        "<atom id=\"a1\" name=\"C\"><point x=\"1\" y=\"0\"/></atom>",
        "<atom id=\"a2\" name=\"F\"><point x=\"0\" y=\"1\"/></atom>",
        "<atom id=\"a3\" name=\"Cl\"><point x=\"1\" y=\"-1\"/></atom>",
        "<bond id=\"b0\" type=\"n2\" start=\"a0\" end=\"a1\"/>",
        "<bond id=\"b1\" type=\"n1\" start=\"a0\" end=\"a2\"/>",
        "<bond id=\"b2\" type=\"n1\" start=\"a1\" end=\"a3\"/>",
        "<stereoSemantics><doubleBond bondIndex=\"0\" startLigand=\"2\" endLigand=\"3\" ",
        "configuration=\"E\"/></stereoSemantics><stereoDepictions>",
        "<doubleBondCarrierMark doubleBondIndex=\"0\" carrierBondIndex=\"1\" mark=\"up\"/>",
        "<doubleBondCarrierMark doubleBondIndex=\"0\" carrierBondIndex=\"2\" mark=\"down\"/>",
        "</stereoDepictions></molecule></cdml>"
    );
    let engine = engine(&[(0.0, 0.0), (2.0, 0.0), (-1.0, 1.5), (3.0, -1.5)]);
    let mut session = DocumentSession::load(source).expect("configured alkene");
    let observation = session.observe(0).expect("source must project");
    let id = observation.projection().molecules()[0].document_object_id();
    let update =
        build_molecule_coordinate_update_v1(&engine, &observation, id).expect("alkene layout");
    let received = engine.received.borrow();
    let bonds = received.as_ref().expect("native graph").bonds();
    assert_eq!(bonds[0].stereo(), BondStereo::E);
    assert_eq!(bonds[0].stereo_atoms(), Some((2, 3)));
    assert!(
        bonds
            .iter()
            .all(|bond| bond.direction() == BondDirection::None)
    );
    let result = session
        .apply_document_operation_v1(
            0,
            SessionOperation::V1(SessionOperationV1::SetMoleculeAtomPositions { update }),
        )
        .expect("apply alkene layout");
    let cdml = result.observation().snapshot().cdml();
    assert!(cdml.contains("configuration=\"E\""));
    assert!(cdml.contains("carrierBondIndex=\"1\" mark=\"up\""));
    assert!(cdml.contains("carrierBondIndex=\"2\" mark=\"down\""));
}

#[test]
fn coordinate_regeneration_retains_tetrahedral_semantics_and_directed_depiction() {
    let engine = engine(&[(0.0, 0.0), (2.0, 0.0), (1.0, 2.0), (-1.0, 2.0)]);
    let mut session = DocumentSession::load(tetrahedral_source())
        .expect("configured tetrahedral source must load");
    let observation = session.observe(0).expect("source must project");
    let molecule_id = observation.projection().molecules()[0]
        .document_object_id()
        .clone();
    let update = build_molecule_coordinate_update_v1(&engine, &observation, &molecule_id)
        .expect("coordinate regeneration must retain configured stereo");
    let received = engine.received.borrow();
    let received = received.as_ref().expect("engine must receive one graph");
    assert_eq!(
        received.atoms()[0].chirality(),
        AtomChirality::TetrahedralCw,
        "coordinate generation must receive semantic tetrahedral chirality"
    );
    assert_eq!(
        received.bonds()[0].direction(),
        BondDirection::None,
        "coordinate generation must retain CDML wedge ink rather than treating it as native input"
    );
    let result = session
        .apply_document_operation_v1(
            0,
            SessionOperation::V1(SessionOperationV1::SetMoleculeAtomPositions { update }),
        )
        .expect("configured coordinate update must commit");
    let cdml = result.observation().snapshot().cdml();
    assert!(cdml.contains("<tetrahedral center=\"0\" ligands=\"1,2,3,H\" parity=\"clockwise\"/>"));
    assert!(cdml.contains(
        "<tetrahedralDirectedBond bondIndex=\"0\" start=\"0\" end=\"1\" presentation=\"w1\"/>"
    ));
}
