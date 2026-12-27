//! Shared admission of one complete whole-document render plan.

use crate::DocumentSession;
use crate::{DocumentRenderObservationErrorV1, observe_document_render_v2};
use ferrum_render::{
    DocumentRenderContentV1, DocumentRenderOutcomeV1, DocumentRenderPlanV1, RenderIssueKind,
};
use ferrum_render::{DocumentRenderPlanCompositionError, compose_document_render_plan_v1};
use thiserror::Error;

/// Observe and compose one exact session revision only when every root can render.
///
/// Native artifact backends share this boundary so SVG, PDF, and PNG cannot drift
/// into different partial-document policies.
pub fn compose_complete_document_render_plan_v1(
    session: &DocumentSession,
    expected_revision: u64,
) -> Result<DocumentRenderPlanV1, CompleteDocumentRenderPlanErrorV1> {
    let observation = observe_document_render_v2(session, expected_revision)?;
    let plan = compose_document_render_plan_v1(observation.resolved())?;
    require_complete(&plan)?;
    Ok(plan)
}

/// Refuse a publication plan that would omit a document root or molecule member.
///
/// Observations retain these diagnostics for editor repair. This boundary applies
/// only when a caller intends to publish a complete artifact.
pub(super) fn require_complete(
    plan: &DocumentRenderPlanV1,
) -> Result<(), CompleteDocumentRenderPlanErrorV1> {
    for outcome in plan.outcomes() {
        let DocumentRenderOutcomeV1::Root(root) = outcome else {
            return Err(CompleteDocumentRenderPlanErrorV1::ExcludedRoots);
        };
        let DocumentRenderContentV1::Molecule(content) = root.content() else {
            continue;
        };
        if let Some(issue) = content.plan().issues().first() {
            let detail = match issue.kind() {
                RenderIssueKind::UnrenderableTarget { reason } => reason,
                RenderIssueKind::UnsupportedFeature { feature } => feature,
            };
            return Err(CompleteDocumentRenderPlanErrorV1::MoleculeIssue(format!(
                "{}: {detail}",
                issue.target().document_object_id().as_str()
            )));
        }
        if let Some(issue) = content.member_issues().first() {
            return Err(CompleteDocumentRenderPlanErrorV1::MoleculeIssue(format!(
                "{}: {}",
                issue.target().as_str(),
                issue.detail()
            )));
        }
    }
    Ok(())
}

/// Failure before any native artifact backend receives a document plan.
#[derive(Debug, Error)]
pub enum CompleteDocumentRenderPlanErrorV1 {
    /// The requested revision could not produce an authoritative observation.
    #[error(transparent)]
    Observation(#[from] DocumentRenderObservationErrorV1),
    /// The observation could not form one authenticated whole-page plan.
    #[error(transparent)]
    Composition(#[from] DocumentRenderPlanCompositionError),
    /// One or more source roots would be absent from a normal complete artifact.
    #[error("the render plan excluded one or more document roots")]
    ExcludedRoots,
    /// A molecule plan retained diagnostics for content that no complete artifact may omit.
    #[error("the render plan omitted molecular content: {0}")]
    MoleculeIssue(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_artifact_refuses_an_unrenderable_overlapping_bond() {
        let session = DocumentSession::load(
            r#"<cdml xmlns="urn:ferrum:cdml"><molecule id="m">
              <atom id="left" name="O"><point x="60" y="40"/></atom>
              <atom id="right" name="N"><point x="61" y="40"/></atom>
              <bond id="bond" start="left" end="right" type="n1"/>
            </molecule></cdml>"#,
        )
        .expect("overlapping-label document loads for editor diagnostics");

        let error = compose_complete_document_render_plan_v1(&session, 0)
            .expect_err("an artifact must not omit the overlapping bond");

        assert!(matches!(
            error,
            CompleteDocumentRenderPlanErrorV1::MoleculeIssue(_)
        ));
    }
}
