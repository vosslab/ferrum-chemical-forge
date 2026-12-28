use std::cell::RefCell;
use std::fmt::Write;

use crate::{
    DocumentSession, DocumentSessionError, SessionOperation, SessionOperationError,
    SessionOperationV1,
    page_growth_v1::{GENERATED_PAGE_MARGIN_PT, keep_placement_on_page},
};
use ferrum_chemistry::{
    AtomChirality, BondDirection, BondStereo, ChemEngine, ChemistryError, Coordinates,
    KekulizeOptions, MolGraph, Point2 as ChemistryPoint2, SmilesMolecule,
};
use ferrum_geometry::{Point2, drawing_standard::BOND_LENGTH_PT};

use super::{
    build_explicit_molecule_coordinate_update_v1, build_molecule_coordinate_update_v1,
    regenerated_stereo_depictions,
};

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
        "<atom id=\"a0\" name=\"C\" explicit_hydrogens=\"1\"><point x=\"-1\" y=\"-1\" z=\"3\"/></atom>",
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
fn incomplete_engine_coordinates_are_rejected_before_clearance_checks() {
    let session = DocumentSession::load(&source("N", "n1")).expect("source must load");
    let observation = session.observe(0).expect("source must project");
    let id = observation.projection().molecules()[0].document_object_id();
    let engine = engine(&[(0.0, 0.0)]);
    assert!(build_molecule_coordinate_update_v1(&engine, &observation, id).is_err());
}

#[test]
fn generated_coordinates_move_only_the_clipped_axis_and_preserve_scale_z_and_undo() {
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
        (30.0, GENERATED_PAGE_MARGIN_PT + 40.0)
    );
    assert_eq!(
        (atoms[1].position().x(), atoms[1].position().y()),
        (30.0, GENERATED_PAGE_MARGIN_PT)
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
fn coordinate_regeneration_retains_the_minimum_scale_and_centers_tiny_imports() {
    let tiny_engine = engine(&[(0.0, 0.0), (2.0, 0.0)]);
    let session = DocumentSession::load(tiny_source()).expect("source must load");
    let observation = session.observe(0).expect("source must project");
    let molecule_id = observation.projection().molecules()[0].document_object_id();
    let update = build_molecule_coordinate_update_v1(&tiny_engine, &observation, molecule_id)
        .expect("small imported molecule must place");
    let [first, second] = update.positions() else {
        panic!("two positions")
    };
    let distance = (second.x() - first.x()).hypot(second.y() - first.y());
    assert!((distance - BOND_LENGTH_PT).abs() < 1.0e-12);
    let center_x = (first.x() + second.x()) / 2.0;
    let center_y = (first.y() + second.y()) / 2.0;
    let page = observation.projection().paper_layout().page();
    assert!((center_x - page.scene_right() / 2.0).abs() < 1.0e-12);
    assert!((center_y - page.scene_bottom() / 2.0).abs() < 1.0e-12);

    // A zigzag at the cutoff can remeasure slightly below 18 after translation.
    let zigzag = engine(&[
        (-2.598, 0.0),
        (-1.299, 0.75),
        (0.0, 0.0),
        (1.299, 0.75),
        (2.598, 0.0),
    ]);
    let large_paper =
        r#"<paper type="custom" orientation="portrait" size_x="10000000" size_y="10000000"/>"#;
    for (x, y, paper, authored_length, expected_length, tolerance) in [
        (300.0, 300.0, "", 18.0, 18.0, 1.0e-10),
        (300.0, 300.0, "", 17.9, BOND_LENGTH_PT, 1.0e-10),
        (1.0e7, 1.0e7, large_paper, 18.0, 18.0, 1.0e-8),
        (300.0, 1.0e16, "", 17.9, BOND_LENGTH_PT, 1.0e-10),
        (300.0, 1.0e16, "", 40.0, 40.0, 1.0e-10),
    ] {
        let mut chain = format!(r#"<cdml xmlns="urn:ferrum:cdml">{paper}<molecule id="m">"#);
        for index in 0..5 {
            let x = x + f64::from(index) * authored_length;
            write!(
                chain,
                r#"<atom id="a{index}" name="C"><point x="{x}" y="{y}"/></atom>"#
            )
            .unwrap();
        }
        for index in 0..4 {
            let end = index + 1;
            write!(
                chain,
                r#"<bond id="b{index}" start="a{index}" end="a{end}" type="n1"/>"#
            )
            .unwrap();
        }
        chain.push_str("</molecule></cdml>");
        let mut session = DocumentSession::load(&chain).expect("pentane source must load");
        let mut observation = session.observe(0).expect("pentane source must project");
        for _ in 0..3 {
            let molecule_id = observation.projection().molecules()[0].document_object_id();
            let update = build_molecule_coordinate_update_v1(&zigzag, &observation, molecule_id)
                .expect("pentane coordinates must prepare");
            let result = session
                .apply_document_operation_v1(
                    observation.snapshot().revision(),
                    SessionOperation::V1(SessionOperationV1::SetMoleculeAtomPositions { update }),
                )
                .expect("pentane coordinates must commit");
            observation = result.observation().clone();
            let atoms = observation.projection().molecules()[0].atoms();
            let mean = atoms
                .windows(2)
                .map(|pair| {
                    let first = pair[0].position();
                    let second = pair[1].position();
                    (second.x() - first.x()).hypot(second.y() - first.y())
                })
                .sum::<f64>()
                / 4.0;
            assert!(
                (mean - expected_length).abs() < tolerance,
                "authored length {authored_length} at ({x}, {y}): expected {expected_length}, got {mean}"
            );
        }
    }
}

#[test]
fn generated_coordinates_grow_the_landscape_page_at_the_retained_scale() {
    let source = source("N", "n1")
        .replace(
            "<molecule",
            r#"<paper type="custom" orientation="landscape" size_x="30" size_y="60"/><molecule"#,
        )
        .replace(r#"x="10""#, r#"x="-200""#)
        .replace(r#"x="50""#, r#"x="300""#);
    let mut session = DocumentSession::load(&source).expect("landscape source loads");
    let observation = session.observe(0).expect("source projects");
    let page = observation.projection().paper_layout().page();
    let id = observation.projection().molecules()[0].document_object_id();
    let update =
        build_molecule_coordinate_update_v1(&engine(&[(0.0, 0.0), (0.0, 2.0)]), &observation, id)
            .expect("source scale can be retained by growing the page");
    let result = session
        .apply_document_operation_v1(
            0,
            SessionOperation::V1(SessionOperationV1::SetMoleculeAtomPositions { update }),
        )
        .expect("coordinates and paper commit together");
    assert_eq!(result.observation().snapshot().revision(), 1);
    assert_ne!(
        result.observation().snapshot().digest(),
        observation.snapshot().digest()
    );
    let projection = result.observation().projection();
    let paper = projection.paper_layout();
    assert_eq!(paper.paper_attributes().orientation(), Some("landscape"));
    assert_eq!(paper.paper_attributes().size_x(), Some("30"));
    assert_eq!(paper.page().scene_bottom(), page.scene_bottom());
    let atoms = projection.molecules()[0].atoms();
    let left = atoms[0].position();
    let right = atoms[1].position();
    assert_eq!((left.y(), right.y()), (20.0, 20.0));
    assert_eq!(left.x(), GENERATED_PAGE_MARGIN_PT);
    assert_eq!(right.x() - left.x(), 500.0);
    assert!(paper.page().scene_right() >= right.x() + GENERATED_PAGE_MARGIN_PT);

    let undone = session
        .undo(1)
        .expect("undo restores coordinates and paper");
    assert_eq!(
        undone.observation().snapshot().digest(),
        observation.snapshot().digest()
    );
    assert_eq!(
        undone.observation().projection().paper_layout().page(),
        page
    );
}

#[test]
fn coordinate_regeneration_turns_a_wide_depiction_to_preserve_label_clearance() {
    let session = DocumentSession::load(tiny_source()).expect("source must load");
    let observation = session.observe(0).expect("source must project");
    let paper = observation.projection().paper_layout();
    let page = paper.page();
    let anchor =
        Point2::new(page.scene_right() / 2.0, page.scene_bottom() / 2.0).expect("finite anchor");
    let points = (0..32)
        .map(|index| {
            Point2::new(
                anchor.x() + (f64::from(index) - 15.5) * BOND_LENGTH_PT,
                anchor.y(),
            )
            .expect("finite point")
        })
        .collect::<Vec<_>>();
    let (oriented, growth) =
        keep_placement_on_page(points, anchor, paper).expect("wide depiction needs an orientation");
    assert!(growth.is_none());
    assert_eq!(oriented[0].x(), oriented[31].x());
    assert_eq!(oriented[31].y() - oriented[0].y(), 31.0 * BOND_LENGTH_PT);
}

#[test]
fn native_layout_cannot_move_a_haworth_front_to_an_unrelated_face() {
    use ferrum_domain::haworth::RingForm;
    use ferrum_domain::sugar_projection::{AnomerV1, sugar_code_graph_v1};

    let xylose = sugar_code_graph_v1("ARLDM", RingForm::Pyranose, AnomerV1::Beta)
        .expect("beta-D-xylopyranose");
    let cdml =
        crate::sugar_projection_graph_cdml_v1(&xylose, crate::SugarProjectionStyleV1::Haworth)
            .expect("editable Haworth");
    let typed = crate::TypedDocument::parse(&cdml).expect("typed Haworth");
    let molecule = typed
        .root()
        .children_of(crate::TypedClass::Molecule)
        .next()
        .unwrap();
    for atom in molecule.children_of(crate::TypedClass::Atom) {
        let point = atom.children_of(crate::TypedClass::Point).next().unwrap();
        for axis in ["x", "y"] {
            let coordinate = point.attribute(axis).unwrap();
            assert!(coordinate.parse::<f64>().is_ok(), "{axis}: {coordinate}");
        }
    }
    let session = DocumentSession::load(&cdml).expect("Haworth document");
    let observation = session.observe(0).expect("Haworth drawing");
    let molecule = observation.projection().molecules()[0].document_object_id();
    let engine = engine(&[(0.0, 0.0)]);
    assert!(matches!(
        build_molecule_coordinate_update_v1(&engine, &observation, molecule),
        Err(super::MoleculeCoordinateBuildError::ProjectionLayout {
            projection: crate::SugarProjectionStyleV1::Haworth,
            ..
        })
    ));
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
fn double_bond_geometry_uses_semantics_and_reorients_carrier_marks() {
    let source = e_alkene_source();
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
    let depictions = result
        .observation()
        .molecule_stereo_depictions_v1(id)
        .expect("updated document must decode depictions")
        .expect("configured alkene keeps depictions");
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
fn coordinate_regeneration_flips_ez_carrier_marks_when_ligand_sides_reverse() {
    let source = e_alkene_source();
    let session = DocumentSession::load(source).expect("configured alkene must load");
    let observation = session.observe(0).expect("source must project");
    let id = observation.projection().molecules()[0]
        .document_object_id()
        .clone();
    let document = crate::TypedDocument::parse(observation.snapshot().cdml())
        .expect("configured alkene must parse");
    let points = |coordinates: &[(f64, f64)]| {
        coordinates
            .iter()
            .map(|&(x, y)| Point2::new(x, y).expect("finite point"))
            .collect::<Vec<_>>()
    };
    let source = points(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, -1.0)]);
    let placed = points(&[(0.0, 0.0), (2.0, 0.0), (-1.0, -1.5), (3.0, 1.5)]);
    let depictions = regenerated_stereo_depictions(
        document
            .molecule_stereo_semantics_v1(&id)
            .expect("semantics must decode")
            .as_ref(),
        document
            .molecule_stereo_depictions_v1(&id)
            .expect("depictions must decode")
            .as_ref(),
        &[(0, 1), (0, 2), (1, 3)],
        &source,
        &placed,
    )
    .expect("the placement must preserve stereo")
    .expect("stereo depictions must be rebuilt");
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
    let depictions = result
        .observation()
        .molecule_stereo_depictions_v1(&molecule_id)
        .expect("updated document must decode depictions")
        .expect("configured tetrahedron keeps its directed depiction");
    assert_eq!(
        depictions.directed_bonds()[0].presentation(),
        crate::DocumentBondPresentationV1::HashedWedge
    );
}

#[test]
fn coordinate_regeneration_flips_wedge_when_ligand_cycle_reverses() {
    let session = DocumentSession::load(tetrahedral_source()).expect("source must load");
    let observation = session.observe(0).expect("source must project");
    let id = observation.projection().molecules()[0]
        .document_object_id()
        .clone();
    let document =
        crate::TypedDocument::parse(observation.snapshot().cdml()).expect("source must parse");
    let source = [(-1.0, -1.0), (1.0, -1.0), (0.0, 1.0), (-2.0, 1.0)];
    let placed = [(-1.0, -1.0), (1.0, -1.0), (-2.0, 1.0), (0.0, 1.0)];
    let points = |coordinates: &[(f64, f64)]| {
        coordinates
            .iter()
            .map(|&(x, y)| Point2::new(x, y).expect("finite point"))
            .collect::<Vec<_>>()
    };
    let depictions = regenerated_stereo_depictions(
        document
            .molecule_stereo_semantics_v1(&id)
            .expect("semantics must decode")
            .as_ref(),
        document
            .molecule_stereo_depictions_v1(&id)
            .expect("depictions must decode")
            .as_ref(),
        &[(0, 1), (0, 2), (0, 3)],
        &points(&source),
        &points(&placed),
    )
    .expect("the placement must preserve stereo")
    .expect("stereo depictions must be rebuilt");
    assert_eq!(
        depictions.directed_bonds()[0].presentation(),
        crate::DocumentBondPresentationV1::HashedWedge
    );
}

#[test]
fn explicit_coordinates_refresh_directed_stereo_and_retain_depth() {
    let mut session = DocumentSession::load(tetrahedral_source()).expect("source must load");
    let observation = session.observe(0).expect("source must project");
    let id = observation.projection().molecules()[0]
        .document_object_id()
        .clone();
    let update = build_explicit_molecule_coordinate_update_v1(
        &observation,
        &id,
        &[(-1.0, -1.0), (1.0, -1.0), (-2.0, 1.0), (0.0, 1.0)],
    )
    .expect("mapped points must prepare one complete update");
    let result = session
        .apply_document_operation_v1(
            0,
            SessionOperation::V1(SessionOperationV1::SetMoleculeAtomPositions { update }),
        )
        .expect("mapped update must commit");
    let atoms = result.observation().projection().molecules()[0].atoms();
    assert_eq!(atoms[0].position().z(), 3.0);
    assert_eq!(
        (atoms[0].position().x(), atoms[0].position().y()),
        (-1.0, -1.0)
    );
    assert_eq!(
        result.observation().projection().paper_layout().page(),
        observation.projection().paper_layout().page()
    );
    let depictions = result
        .observation()
        .molecule_stereo_depictions_v1(&id)
        .expect("updated document must decode depictions")
        .expect("configured tetrahedron keeps its directed depiction");
    assert_eq!(
        depictions.directed_bonds()[0].presentation(),
        crate::DocumentBondPresentationV1::HashedWedge
    );
}

#[test]
fn explicit_coordinates_reject_incomplete_or_degenerate_stereo_geometry() {
    let session = DocumentSession::load(tetrahedral_source()).expect("source must load");
    let observation = session.observe(0).expect("source must project");
    let id = observation.projection().molecules()[0]
        .document_object_id()
        .clone();
    let incomplete =
        build_explicit_molecule_coordinate_update_v1(&observation, &id, &[(-1.0, -1.0)])
            .expect_err("mapped update must name every atom");
    assert!(matches!(
        incomplete,
        super::MoleculeCoordinateBuildError::ExplicitCoordinateCount { .. }
    ));
    let degenerate = build_explicit_molecule_coordinate_update_v1(
        &observation,
        &id,
        &[(-1.0, -1.0), (1.0, -1.0), (0.0, 1.0), (0.0, 1.0)],
    )
    .expect_err("mapped update must reject collinear stereobond face");
    assert!(matches!(
        degenerate,
        super::MoleculeCoordinateBuildError::DegenerateStereoGeometry
    ));
}

#[test]
fn explicit_coordinates_reject_ez_ligands_on_the_wrong_page_sides() {
    let session = DocumentSession::load(e_alkene_source()).expect("source must load");
    let observation = session.observe(0).expect("source must project");
    let id = observation.projection().molecules()[0]
        .document_object_id()
        .clone();
    let contradictory = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)];
    let error = build_explicit_molecule_coordinate_update_v1(&observation, &id, &contradictory)
        .expect_err("E descriptor cannot accept Z page geometry");
    assert!(matches!(
        error,
        super::MoleculeCoordinateBuildError::ConflictingDoubleBondGeometry
    ));
    // Semantic geometry remains required when no carrier marks were authored.
    let document =
        crate::TypedDocument::parse(observation.snapshot().cdml()).expect("typed source");
    let points = contradictory.map(|(x, y)| Point2::new(x, y).expect("finite point"));
    assert!(matches!(
        regenerated_stereo_depictions(
            document
                .molecule_stereo_semantics_v1(&id)
                .expect("configured E")
                .as_ref(),
            None,
            &[(0, 1), (0, 2), (1, 3)],
            &[],
            &points,
        ),
        Err(super::MoleculeCoordinateBuildError::ConflictingDoubleBondGeometry)
    ));
}

#[test]
fn explicit_coordinates_remain_bound_to_the_observed_revision() {
    let mut session = DocumentSession::load(tetrahedral_source()).expect("source must load");
    let observation = session.observe(0).expect("source must project");
    let id = observation.projection().molecules()[0]
        .document_object_id()
        .clone();
    let update = build_explicit_molecule_coordinate_update_v1(
        &observation,
        &id,
        &[(-1.0, -1.0), (1.0, -1.0), (-2.0, 1.0), (0.0, 1.0)],
    )
    .expect("mapped points must prepare one complete update");
    session
        .apply_document_operation_v1(
            0,
            SessionOperation::V1(SessionOperationV1::SetMoleculeAtomPositions {
                update: update.clone(),
            }),
        )
        .expect("current update must commit");
    assert!(
        session
            .apply_document_operation_v1(
                1,
                SessionOperation::V1(SessionOperationV1::SetMoleculeAtomPositions { update }),
            )
            .is_err()
    );
}
