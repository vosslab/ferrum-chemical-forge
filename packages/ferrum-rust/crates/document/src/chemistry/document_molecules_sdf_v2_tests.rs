use crate::DocumentSession;
use ferrum_chemistry::{AtomChirality, BondDirection, MolblockVersion};

use super::{
    DocumentMoleculesSdfErrorV2, DocumentMoleculesSdfRequestErrorV2, DocumentMoleculesSdfRequestV2,
    prepare_document_molecules_sdf_from_source_ids_v2, prepare_document_molecules_sdf_v2,
};

fn observation() -> crate::SessionDocumentObservationV1 {
    let source = concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\">",
        "<molecule id=\"first\" name=\"first display\"><atom id=\"a\" name=\"C\"><point x=\"0\" y=\"0\"/></atom></molecule>",
        "<molecule id=\"second\" name=\"second display\"><atom id=\"b\" name=\"O\"><point x=\"4\" y=\"2\"/></atom></molecule>",
        "</cdml>",
    );
    let session = DocumentSession::load(source).expect("fixture loads");
    session.observe(0).expect("fixture projects")
}

fn direct_root_ids(
    observation: &crate::SessionDocumentObservationV1,
) -> Vec<crate::DocumentObjectIdV1> {
    observation
        .projection()
        .molecules()
        .iter()
        .map(|molecule| molecule.document_object_id().clone())
        .collect()
}

#[test]
fn batch_request_rejects_a_duplicate_direct_root() {
    let observation = observation();
    let first = direct_root_ids(&observation).remove(0);

    assert_eq!(
        DocumentMoleculesSdfRequestV2::new(
            observation.snapshot().revision(),
            *observation.snapshot().digest(),
            vec![first.clone(), first],
            MolblockVersion::V2000,
        ),
        Err(DocumentMoleculesSdfRequestErrorV2::DuplicateMolecule)
    );
}

#[test]
fn batch_preparation_rejects_a_stale_observation() {
    let observation = observation();
    let request = DocumentMoleculesSdfRequestV2::new(
        observation.snapshot().revision() + 1,
        *observation.snapshot().digest(),
        direct_root_ids(&observation),
        MolblockVersion::V3000,
    )
    .expect("distinct roots form a request");

    assert!(matches!(
        prepare_document_molecules_sdf_v2(&observation, &request),
        Err(DocumentMoleculesSdfErrorV2::Observation(_))
    ));
}

#[test]
fn source_id_route_authenticates_before_source_lookup() {
    let observation = observation();

    assert!(matches!(
        prepare_document_molecules_sdf_from_source_ids_v2(
            &observation,
            observation.snapshot().revision() + 1,
            *observation.snapshot().digest(),
            &["missing".to_owned(), "first".to_owned()],
            MolblockVersion::V2000,
        ),
        Err(DocumentMoleculesSdfErrorV2::Observation(_))
    ));
}

#[test]
fn batch_preparation_restores_admitted_tetrahedral_stereo_for_every_record() {
    let source = concat!(
        "<cdml xmlns=\"urn:ferrum:cdml\">",
        "<molecule id=\"first\"><atom id=\"a0\" name=\"C\" explicit_hydrogens=\"1\"><point x=\"0\" y=\"0\"/></atom><atom id=\"a1\" name=\"C\"><point x=\"40\" y=\"0\"/></atom><atom id=\"a2\" name=\"O\"><point x=\"0\" y=\"40\"/></atom><atom id=\"a3\" name=\"F\"><point x=\"-40\" y=\"0\"/></atom><bond id=\"b0\" start=\"a0\" end=\"a1\" type=\"w1\"/><bond id=\"b1\" start=\"a0\" end=\"a2\" type=\"n1\"/><bond id=\"b2\" start=\"a0\" end=\"a3\" type=\"n1\"/><stereoSemantics><tetrahedral center=\"0\" ligands=\"1,2,3,H\" parity=\"clockwise\"/></stereoSemantics><stereoDepictions><tetrahedralDirectedBond bondIndex=\"0\" start=\"0\" end=\"1\" presentation=\"w1\"/></stereoDepictions></molecule>",
        "<molecule id=\"second\"><atom id=\"s0\" name=\"C\" explicit_hydrogens=\"1\"><point x=\"0\" y=\"0\"/></atom><atom id=\"s1\" name=\"C\"><point x=\"40\" y=\"0\"/></atom><atom id=\"s2\" name=\"O\"><point x=\"0\" y=\"40\"/></atom><atom id=\"s3\" name=\"F\"><point x=\"-40\" y=\"0\"/></atom><bond id=\"c0\" start=\"s0\" end=\"s1\" type=\"w1\"/><bond id=\"c1\" start=\"s0\" end=\"s2\" type=\"n1\"/><bond id=\"c2\" start=\"s0\" end=\"s3\" type=\"n1\"/><stereoSemantics><tetrahedral center=\"0\" ligands=\"1,2,3,H\" parity=\"clockwise\"/></stereoSemantics><stereoDepictions><tetrahedralDirectedBond bondIndex=\"0\" start=\"0\" end=\"1\" presentation=\"w1\"/></stereoDepictions></molecule>",
        "</cdml>",
    );
    let session = DocumentSession::load(source).expect("configured sources load");
    let observation = session.observe(0).expect("configured sources project");
    let request = DocumentMoleculesSdfRequestV2::new(
        observation.snapshot().revision(),
        *observation.snapshot().digest(),
        direct_root_ids(&observation),
        MolblockVersion::V2000,
    )
    .expect("two configured roots form a request");

    let prepared = prepare_document_molecules_sdf_v2(&observation, &request)
        .expect("batch preparation restores admitted stereo");
    for record in prepared.records {
        assert_eq!(
            record.record.molecule().atoms()[0].chirality(),
            AtomChirality::TetrahedralCw
        );
        assert_eq!(
            record.record.molecule().bonds()[0].direction(),
            BondDirection::BeginWedge
        );
    }
}
