use std::cell::{Cell, RefCell};

use crate::{
    CleanGeometryMoleculeV1, CleanGeometryUpdateV1, DocumentSession, SessionOperation,
    SessionOperationV1,
};
use ferrum_chemistry::{
    BondStereo, ChemEngine, ChemistryError, Coordinates, KekulizeOptions, MolGraph,
    Point2 as ChemistryPoint2, SmilesMolecule,
};
use ferrum_geometry::{CDML_POINTS_PER_CENTIMETRE_V1, Point2};

use super::{CleanGeometryBuildError, build_clean_geometry_update_v1};

const HALF_AUTHORED_UNIT_POINTS: f64 = (0.001 * CDML_POINTS_PER_CENTIMETRE_V1) / 2.0;

fn assert_authored_close(actual: f64, expected: f64) {
    let floating_point_slack = f64::EPSILON * actual.abs().max(expected.abs()).max(1.0);
    assert!(
        (actual - expected).abs() <= HALF_AUTHORED_UNIT_POINTS + floating_point_slack,
        "expected {expected} points within one half authored unit, got {actual}",
    );
}

struct FixedCleanEngine {
    calls: Cell<usize>,
    truncate_result: bool,
    points: Option<Vec<(f64, f64)>>,
    received: RefCell<Option<MolGraph>>,
}

impl ChemEngine for FixedCleanEngine {
    fn smiles_to_molecule(&self, _smiles: &str) -> Result<SmilesMolecule, ChemistryError> {
        Err(ChemistryError::OperationUnavailable {
            operation: "smiles_to_molecule",
        })
    }

    fn generate_2d_coordinates(&self, molecule: &MolGraph) -> Result<Coordinates, ChemistryError> {
        self.calls.set(self.calls.get() + 1);
        self.received.replace(Some(molecule.clone()));
        let points = self.points.clone().unwrap_or_else(|| {
            (0..molecule.atoms().len())
                .map(|index| (0.0, index as f64 * 2.0))
                .collect()
        });
        let mut points = points
            .into_iter()
            .map(|(x, y)| ChemistryPoint2::new(x, y).expect("finite generated test point"))
            .collect::<Vec<_>>();
        if self.truncate_result {
            points.pop();
        }
        Ok(Coordinates::new(points))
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

fn engine() -> FixedCleanEngine {
    FixedCleanEngine {
        calls: Cell::new(0),
        truncate_result: false,
        points: None,
        received: RefCell::new(None),
    }
}

fn e_alkene_source() -> &'static str {
    concat!(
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
    )
}

#[test]
fn clean_geometry_lowers_stereo_into_native_layout_and_commits_carrier_marks() {
    let engine = FixedCleanEngine {
        calls: Cell::new(0),
        truncate_result: false,
        points: Some(vec![(0.0, 0.0), (2.0, 0.0), (-1.0, -1.5), (3.0, 1.5)]),
        received: RefCell::new(None),
    };
    let mut session = DocumentSession::load(e_alkene_source()).expect("configured alkene loads");
    let observation = session.observe(0).expect("configured alkene projects");
    let molecule_id = observation.projection().molecules()[0]
        .document_object_id()
        .clone();
    let update = build_clean_geometry_update_v1(
        &engine,
        &observation,
        std::slice::from_ref(&molecule_id),
        40.0,
    )
    .expect("configured alkene prepares");
    let graph = engine.received.borrow();
    assert_eq!(
        graph.as_ref().expect("native graph").bonds()[0].stereo(),
        BondStereo::E
    );
    let result = session
        .apply_document_operation_v1(
            0,
            SessionOperation::V1(SessionOperationV1::SetCleanGeometry { update }),
        )
        .expect("configured geometry commits");
    let depictions = result
        .observation()
        .molecule_stereo_depictions_v1(&molecule_id)
        .expect("depictions decode")
        .expect("configured alkene retains carrier marks");
    assert_eq!(
        depictions.double_bond_carrier_marks()[0].mark(),
        crate::DocumentDoubleBondCarrierMarkV1::Up
    );
    assert_eq!(
        depictions.double_bond_carrier_marks()[1].mark(),
        crate::DocumentDoubleBondCarrierMarkV1::Down
    );
}

#[test]
fn direct_clean_geometry_refreshes_carrier_marks_from_final_positions() {
    let mut session = DocumentSession::load(e_alkene_source()).expect("configured alkene loads");
    let observation = session.observe(0).expect("configured alkene projects");
    let molecule_id = observation.projection().molecules()[0]
        .document_object_id()
        .clone();
    let positions = [(0.0, 0.0), (2.0, 0.0), (-1.0, -1.5), (3.0, 1.5)]
        .into_iter()
        .map(|(x, y)| Point2::new(x, y).expect("finite final position"))
        .collect();
    let update = CleanGeometryUpdateV1::new(
        observation.snapshot().revision(),
        *observation.snapshot().digest(),
        vec![
            CleanGeometryMoleculeV1::new(molecule_id.clone(), positions)
                .expect("complete direct clean geometry"),
        ],
    )
    .expect("valid direct clean update");
    let result = session
        .apply_document_operation_v1(
            0,
            SessionOperation::V1(SessionOperationV1::SetCleanGeometry { update }),
        )
        .expect("final stereo geometry remains valid");
    let depictions = result
        .observation()
        .molecule_stereo_depictions_v1(&molecule_id)
        .expect("depictions decode")
        .expect("configured alkene retains carrier marks");
    assert_eq!(
        depictions.double_bond_carrier_marks()[0].mark(),
        crate::DocumentDoubleBondCarrierMarkV1::Down
    );
    assert_eq!(
        depictions.double_bond_carrier_marks()[1].mark(),
        crate::DocumentDoubleBondCarrierMarkV1::Up
    );
}

#[test]
fn clean_geometry_commits_multiple_centroid_preserving_layouts_atomically() {
    let source = concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\" xmlns:v=\"urn:vendor\">",
        "<molecule id=\"first\" retained=\"yes\">",
        "<atom id=\"a\" name=\"C\"><point x=\"0\" y=\"0\" z=\"7\"/>",
        "<v:note>keep</v:note></atom>",
        "<atom id=\"b\" name=\"N\"><point x=\"60\" y=\"0\"/></atom>",
        "<bond id=\"ab\" start=\"a\" end=\"b\" type=\"n1\"/></molecule>",
        "<molecule id=\"second\"><atom id=\"c\" name=\"C\">",
        "<point x=\"100\" y=\"20\"/></atom><atom id=\"d\" name=\"O\">",
        "<point x=\"100\" y=\"80\"/></atom>",
        "<bond id=\"cd\" start=\"c\" end=\"d\" type=\"n1\"/></molecule></cdml>",
    );
    let engine = engine();
    let mut session = DocumentSession::load(source).expect("fixture loads");
    let observation = session.observe(0).expect("fixture projects");
    let molecule_ids = observation
        .projection()
        .molecules()
        .iter()
        .map(|molecule| molecule.document_object_id().clone())
        .collect::<Vec<_>>();
    let update = build_clean_geometry_update_v1(&engine, &observation, &molecule_ids, 60.0)
        .expect("both layouts prepare");
    assert_eq!(engine.calls.get(), 2);
    let repaired = session
        .apply_document_operation_v1(
            0,
            SessionOperation::V1(SessionOperationV1::SetCleanGeometry { update }),
        )
        .expect("one batch commits");
    let molecules = repaired.observation().projection().molecules();
    let first = molecules[0].atoms();
    let second = molecules[1].atoms();
    assert_authored_close(first[0].position().x(), 30.0);
    assert_authored_close(first[0].position().y(), 30.0);
    assert_authored_close(first[1].position().x(), 30.0);
    assert_authored_close(first[1].position().y(), -30.0);
    assert_eq!(first[0].position().z(), 7.0);
    assert_authored_close(second[0].position().x(), 100.0);
    assert_authored_close(second[0].position().y(), 80.0);
    assert_authored_close(second[1].position().x(), 100.0);
    assert_authored_close(second[1].position().y(), 20.0);
    assert_eq!(repaired.observation().snapshot().revision(), 1);
    let cdml = repaired.observation().snapshot().cdml();
    assert!(cdml.contains("<v:note>keep</v:note>"));
    assert!(cdml.contains("retained=\"yes\""));
    assert_eq!(
        session
            .undo(1)
            .expect("one history entry restores both molecules")
            .observation()
            .snapshot()
            .revision(),
        2
    );
}

#[test]
fn clean_geometry_validates_every_target_before_native_generation() {
    let source = concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"good\"><atom id=\"a\" name=\"C\">",
        "<point x=\"0\" y=\"0\"/></atom><atom id=\"b\" name=\"O\">",
        "<point x=\"60\" y=\"0\"/></atom>",
        "<bond id=\"ab\" start=\"a\" end=\"b\" type=\"n1\"/></molecule>",
        "<molecule id=\"bad\"><atom id=\"c\" name=\"C\">",
        "<point x=\"20\" y=\"0\"/></atom><atom id=\"d\" name=\"O\">",
        "<point x=\"30\" y=\"0\"/></atom>",
        "</molecule></cdml>",
    );
    let engine = engine();
    let session = DocumentSession::load(source).expect("fixture loads");
    let observation = session.observe(0).expect("fixture projects");
    let molecule_ids = observation
        .projection()
        .molecules()
        .iter()
        .map(|molecule| molecule.document_object_id().clone())
        .collect::<Vec<_>>();
    assert!(matches!(
        build_clean_geometry_update_v1(&engine, &observation, &molecule_ids, 10.0),
        Err(CleanGeometryBuildError::UnbondedMolecule { .. })
    ));
    assert_eq!(engine.calls.get(), 0);
}

#[test]
fn clean_geometry_rejects_invalid_envelopes_before_native_generation() {
    let source = concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"m\"><atom id=\"a\" name=\"C\">",
        "<point x=\"0\" y=\"0\"/></atom></molecule></cdml>",
    );
    let engine = engine();
    let session = DocumentSession::load(source).expect("fixture loads");
    let observation = session.observe(0).expect("fixture projects");
    let molecule_id = observation.projection().molecules()[0]
        .document_object_id()
        .clone();
    assert!(matches!(
        build_clean_geometry_update_v1(&engine, &observation, &[], 10.0),
        Err(CleanGeometryBuildError::EmptyMolecules)
    ));
    assert!(matches!(
        build_clean_geometry_update_v1(
            &engine,
            &observation,
            &[molecule_id.clone(), molecule_id.clone()],
            10.0,
        ),
        Err(CleanGeometryBuildError::DuplicateMolecule)
    ));
    assert!(matches!(
        build_clean_geometry_update_v1(&engine, &observation, &[molecule_id], 0.0),
        Err(CleanGeometryBuildError::InvalidTargetSpacing)
    ));
    assert_eq!(engine.calls.get(), 0);
}

#[test]
fn clean_geometry_rejects_a_malformed_native_coordinate_count() {
    let source = concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"m\"><atom id=\"a\" name=\"C\">",
        "<point x=\"0\" y=\"0\"/></atom><atom id=\"b\" name=\"O\">",
        "<point x=\"10\" y=\"0\"/></atom>",
        "<bond id=\"ab\" start=\"a\" end=\"b\" type=\"n1\"/></molecule></cdml>",
    );
    let engine = FixedCleanEngine {
        calls: Cell::new(0),
        truncate_result: true,
        points: None,
        received: RefCell::new(None),
    };
    let session = DocumentSession::load(source).expect("fixture loads");
    let observation = session.observe(0).expect("fixture projects");
    let molecule_id = observation.projection().molecules()[0]
        .document_object_id()
        .clone();

    assert!(matches!(
        build_clean_geometry_update_v1(&engine, &observation, &[molecule_id], 10.0),
        Err(CleanGeometryBuildError::GeneratedAtomCountMismatch {
            expected: 2,
            actual: 1,
            ..
        })
    ));
    assert_eq!(engine.calls.get(), 1);
}

#[test]
fn clean_geometry_rejects_stale_preparation_without_mutation() {
    let source = concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"m\"><atom id=\"a\" name=\"C\">",
        "<point x=\"0\" y=\"0\"/></atom><atom id=\"b\" name=\"O\">",
        "<point x=\"60\" y=\"0\"/></atom>",
        "<bond id=\"ab\" start=\"a\" end=\"b\" type=\"n1\"/></molecule></cdml>",
    );
    let engine = engine();
    let mut session = DocumentSession::load(source).expect("fixture loads");
    let observation = session.observe(0).expect("fixture projects");
    let molecule_id = observation.projection().molecules()[0]
        .document_object_id()
        .clone();
    let update = build_clean_geometry_update_v1(&engine, &observation, &[molecule_id], 60.0)
        .expect("clean geometry prepares");
    let changed = session
        .apply_document_operation_v1(
            0,
            SessionOperation::V1(SessionOperationV1::SetAtomElement {
                atom_id: "a".to_owned(),
                element: "N".to_owned(),
            }),
        )
        .expect("intervening mutation commits")
        .observation()
        .snapshot()
        .clone();

    assert!(
        session
            .apply_document_operation_v1(
                changed.revision(),
                SessionOperation::V1(SessionOperationV1::SetCleanGeometry { update }),
            )
            .is_err()
    );
    let retained = session
        .observe(changed.revision())
        .expect("stale rejection retains current revision");
    assert_eq!(retained.snapshot().digest(), changed.digest());
    assert_eq!(retained.snapshot().cdml(), changed.cdml());
}

#[test]
fn clean_geometry_equal_authored_coordinates_do_not_create_history() {
    let source = concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"m\"><atom id=\"a\" name=\"C\">",
        "<point x=\"1.000cm\" y=\"2.000cm\"/></atom>",
        "<atom id=\"b\" name=\"N\"><point x=\"2.000cm\" y=\"2.000cm\"/></atom>",
        "<bond id=\"ab\" start=\"a\" end=\"b\" type=\"n1\"/></molecule></cdml>",
    );
    let mut session = DocumentSession::load(source).expect("fixture loads");
    let observation = session.observe(0).expect("fixture projects");
    let admitted_cdml = observation.snapshot().cdml().to_owned();
    let molecule = &observation.projection().molecules()[0];
    let molecule_id = molecule.document_object_id().clone();
    let positions = molecule
        .atoms()
        .iter()
        .map(|atom| Point2::new(atom.position().x(), atom.position().y()).expect("finite point"))
        .collect();
    let update = CleanGeometryUpdateV1::new(
        observation.snapshot().revision(),
        *observation.snapshot().digest(),
        vec![CleanGeometryMoleculeV1::new(molecule_id, positions).expect("valid target")],
    )
    .expect("valid batch");

    let unchanged = session
        .apply_document_operation_v1(
            0,
            SessionOperation::V1(SessionOperationV1::SetCleanGeometry { update }),
        )
        .expect("equal authored coordinates are a no-op");
    assert_eq!(unchanged.observation().snapshot().revision(), 0);
    assert_eq!(unchanged.observation().snapshot().cdml(), admitted_cdml);
}

#[test]
fn clean_geometry_rejects_a_later_count_mismatch_without_partial_mutation() {
    let source = concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"first\"><atom id=\"a\" name=\"C\">",
        "<point x=\"0\" y=\"0\"/></atom><atom id=\"b\" name=\"N\">",
        "<point x=\"10\" y=\"0\"/></atom>",
        "<bond id=\"ab\" start=\"a\" end=\"b\" type=\"n1\"/></molecule>",
        "<molecule id=\"second\"><atom id=\"c\" name=\"C\">",
        "<point x=\"20\" y=\"0\"/></atom><atom id=\"d\" name=\"O\">",
        "<point x=\"30\" y=\"0\"/></atom>",
        "<bond id=\"cd\" start=\"c\" end=\"d\" type=\"n1\"/></molecule></cdml>",
    );
    let mut session = DocumentSession::load(source).expect("fixture loads");
    let observation = session.observe(0).expect("fixture projects");
    let admitted_cdml = observation.snapshot().cdml().to_owned();
    let ids = observation
        .projection()
        .molecules()
        .iter()
        .map(|molecule| molecule.document_object_id().clone())
        .collect::<Vec<_>>();
    let update = CleanGeometryUpdateV1::new(
        0,
        *observation.snapshot().digest(),
        vec![
            CleanGeometryMoleculeV1::new(
                ids[0].clone(),
                vec![
                    Point2::new(1.0, 1.0).expect("finite point"),
                    Point2::new(2.0, 2.0).expect("finite point"),
                ],
            )
            .expect("valid first target"),
            CleanGeometryMoleculeV1::new(
                ids[1].clone(),
                vec![Point2::new(3.0, 3.0).expect("finite point")],
            )
            .expect("shape validation belongs to the document"),
        ],
    )
    .expect("valid provenance envelope");

    assert!(
        session
            .apply_document_operation_v1(
                0,
                SessionOperation::V1(SessionOperationV1::SetCleanGeometry { update }),
            )
            .is_err()
    );
    let retained = session
        .observe(0)
        .expect("failed batch leaves revision zero");
    assert_eq!(retained.snapshot().revision(), 0);
    assert_eq!(retained.snapshot().cdml(), admitted_cdml);
}
