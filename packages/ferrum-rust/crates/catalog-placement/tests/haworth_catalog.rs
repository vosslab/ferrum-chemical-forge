//! Closed Haworth catalog entries lower into generic document operations.

use ferrum_catalog_placement::resolve_catalog_molecule_placement_v1;
use ferrum_document::{
    DocumentSession, PresentationGesturePoint2V1, SessionOperation, SessionOperationOutcome,
    SessionOperationTransitionRequest, TransitionAuthorization,
};

const KEYS: [&str; 4] = [
    "biomolecules/carbohydrates/d-glucose/alpha-d-glucopyranose",
    "biomolecules/carbohydrates/d-glucose/beta-d-glucopyranose",
    "biomolecules/carbohydrates/d-glucose/alpha-d-glucofuranose",
    "biomolecules/carbohydrates/d-glucose/beta-d-glucofuranose",
];

#[test]
fn haworth_catalog_operations_preserve_key_anchor_and_directed_stereo() {
    let anchor = PresentationGesturePoint2V1::new(100.0, -25.0).expect("anchor");
    for key in KEYS {
        let mut session =
            DocumentSession::load("<cdml xmlns=\"urn:ferrum:cdml\"/>").expect("empty CDML");
        let request =
            resolve_catalog_molecule_placement_v1(key, anchor).expect("closed catalog key");
        let mut prepared = session
            .prepare_session_operation_transition(SessionOperationTransitionRequest::new(
                0,
                SessionOperation::PlaceCatalogMolecule(request),
                TransitionAuthorization::None,
            ))
            .expect("generic transition");
        let result = session
            .commit_session_operation_transition(&mut prepared)
            .expect("generic commit");
        let SessionOperationOutcome::CatalogMoleculePlacement(outcome) = result.outcome() else {
            panic!("catalog outcome");
        };
        assert_eq!(outcome.catalog_key().as_str(), key);
        assert_eq!(outcome.anchor(), anchor);
        assert!(
            outcome
                .root_identifier()
                .as_str()
                .starts_with("ferrum-molecule-v1-")
        );
        assert!(
            result
                .observation()
                .snapshot()
                .cdml()
                .contains("type=\"q1\"")
        );
    }
}
