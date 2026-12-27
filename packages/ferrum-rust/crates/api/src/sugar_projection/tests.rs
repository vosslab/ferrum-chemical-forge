use ferrum_chemistry::{AtomicNumber, BondOrder, MolAtom, MolBond, MolGraph};
use ferrum_document_projection::DocumentObjectIdV1;
use ferrum_render::{
    DocumentMoleculeRenderContentV1, DocumentRenderContentV1, DocumentRenderOutcomeV1,
    DocumentRenderPlanV1, DocumentRenderRootV1, MoleculeRenderPlanV4, RenderIssue, RenderIssueKind,
    RenderProvenance, RenderRevision, RenderTarget, RenderViewportV1,
};

use super::{Layout, SugarProjectionErrorV1, projection_cdml_v1, require_complete_projection_plan};

#[test]
fn bridge_keeps_hydroxyl_and_near_bond() {
    let carbon = MolAtom::new(
        AtomicNumber::try_from(6).expect("carbon is supported"),
        None,
        None,
        None,
        false,
    )
    .expect("carbon is valid");
    let oxygen = MolAtom::new(
        AtomicNumber::try_from(8).expect("oxygen is supported"),
        None,
        None,
        None,
        false,
    )
    .expect("oxygen is valid");
    let graph = MolGraph::new(
        vec![carbon, oxygen],
        vec![MolBond::new(0, 1, BondOrder::Single, false)],
        None,
    )
    .expect("graph is valid");
    let source = projection_cdml_v1(
        &graph,
        &Layout {
            points: vec![[0.0, 0.0], [40.0, 0.0]],
            front: vec![(0, 1)],
            hydrogens: vec![],
        },
    )
    .expect("layout lowers");
    assert!(source.contains("hydrogens=\"on\""));
    assert!(source.contains("type=\"q1\" haworth_position=\"front\""));
}

#[test]
fn projection_refuses_a_plan_with_an_unpainted_bond() {
    let provenance = RenderProvenance::new(
        RenderRevision::new(1).expect("nonzero revision"),
        [0x51; 32],
    );
    let target = RenderTarget::document_object(DocumentObjectIdV1::from_entropy_bytes([0x52; 16]));
    let molecule = MoleculeRenderPlanV4::new(
        provenance,
        vec![],
        vec![
            RenderIssue::new(
                target.clone(),
                2,
                RenderIssueKind::UnrenderableTarget {
                    reason: "bond final ink intersects a non-endpoint atom label".to_owned(),
                },
            )
            .expect("render issue"),
        ],
    )
    .expect("molecule plan");
    let plan = DocumentRenderPlanV1::new(
        provenance,
        RenderViewportV1::new(0.0, 0.0, 20.0, 20.0).expect("page"),
        vec![DocumentRenderOutcomeV1::Root(DocumentRenderRootV1::new(
            target,
            1,
            DocumentRenderContentV1::Molecule(DocumentMoleculeRenderContentV1::new(
                molecule,
                Vec::new(),
            )),
        ))],
    )
    .expect("document plan");

    let error = require_complete_projection_plan(&plan).expect_err("partial SVG is refused");
    assert!(matches!(error, SugarProjectionErrorV1::IncompleteRender(_)));
    assert!(error.to_string().contains("UnrenderableTarget"));
}
