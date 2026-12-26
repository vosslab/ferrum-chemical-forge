use super::*;

#[path = "render_interaction_tests_v1/directed_wedge_envelope.rs"]
mod directed_wedge_envelope;

const SOURCE: &str = "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"m1\"><atom id=\"a1\" name=\"C\"><point x=\"0\" y=\"0\"/></atom><atom id=\"a2\" name=\"O\"><point x=\"20\" y=\"0\"/></atom><bond id=\"b1\" start=\"a1\" end=\"a2\" type=\"n1\"/></molecule><molecule id=\"m2\"><atom id=\"a3\" name=\"N\"><point x=\"60\" y=\"0\"/></atom></molecule></cdml>";
const MIXED_SOURCE: &str = "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"molecule\"><atom id=\"atom\" name=\"C\"><point x=\"0\" y=\"0\"/></atom></molecule><plus id=\"plus\"><point x=\"40\" y=\"0\"/></plus></cdml>";
fn fence(session: &RenderInteractionSessionV1) -> DocumentFenceV1 {
    let snapshot = session.snapshot().expect("snapshot");
    DocumentFenceV1::new(snapshot.revision(), *snapshot.digest())
}

#[path = "render_interaction_tests_v1/mutation.rs"]
mod mutation;
#[path = "render_interaction_tests_v1/selection.rs"]
mod selection;
#[path = "render_interaction_tests_v1/translation.rs"]
mod translation;
